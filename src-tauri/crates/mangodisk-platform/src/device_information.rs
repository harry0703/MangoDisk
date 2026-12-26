//! Static facts about this computer for the overview page. Every field is
//! optional: one unavailable fact must never hide the others.

use serde::Serialize;
use sysinfo::System;

use crate::system_resources::cpu::details::cpu_identity;

const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInformation {
    pub schema_version: u32,
    pub computer_name: Option<String>,
    /// Marketing name when the platform provides one, otherwise `None`.
    pub model: Option<String>,
    /// Hardware identifier such as `Mac15,12`; shown when `model` is unavailable.
    pub model_identifier: Option<String>,
    pub cpu_model: Option<String>,
    pub cpu_physical_cores: Option<u32>,
    pub cpu_logical_cores: Option<u32>,
    pub memory_total_bytes: Option<u64>,
    pub operating_system: String,
    pub operating_system_version: Option<String>,
    pub architecture: String,
    pub uptime_seconds: Option<u64>,
}

pub fn read() -> DeviceInformation {
    let identity = crate::system_identity::current();
    let mut system = System::new();
    system.refresh_memory();
    let memory = system.total_memory();
    let uptime = System::uptime();
    let hardware = hardware::read();
    DeviceInformation {
        schema_version: SCHEMA_VERSION,
        computer_name: hardware.computer_name.or_else(System::host_name),
        model: hardware.model,
        model_identifier: hardware.model_identifier,
        cpu_model: cpu_identity().model,
        cpu_physical_cores: System::physical_core_count()
            .and_then(|value| u32::try_from(value).ok()),
        cpu_logical_cores: std::thread::available_parallelism()
            .ok()
            .and_then(|value| u32::try_from(value.get()).ok()),
        memory_total_bytes: (memory > 0).then_some(memory),
        operating_system: identity.operating_system.to_owned(),
        operating_system_version: identity.version,
        architecture: identity.architecture,
        // A zero uptime means the platform reported nothing.
        uptime_seconds: (uptime > 0).then_some(uptime),
    }
}

#[derive(Default)]
struct Hardware {
    computer_name: Option<String>,
    model: Option<String>,
    model_identifier: Option<String>,
}

fn non_empty(value: impl AsRef<str>) -> Option<String> {
    let value = value.as_ref().trim();
    (!value.is_empty()).then(|| value.to_owned())
}

/// Turns Apple's "MacBook Air (15-inch, M2, 2023)" into "MacBook Air · 15-inch · 2023".
/// Chip names are dropped because the CPU row already states them.
#[cfg(any(target_os = "macos", test))]
fn compact_marketing_name(name: &str) -> String {
    let Some((family, rest)) = name.split_once('(') else {
        return name.trim().to_owned();
    };
    let details = rest
        .trim_end_matches(')')
        .split(',')
        .map(str::trim)
        .filter(|part| {
            let chip = part.starts_with('M') && part[1..].starts_with(|c: char| c.is_ascii_digit());
            !(part.is_empty()
                || chip
                || ["Apple", "Intel", "Core", "Xeon", "GHz"]
                    .iter()
                    .any(|marker| part.contains(marker)))
        });
    std::iter::once(family.trim())
        .chain(details)
        .collect::<Vec<_>>()
        .join(" · ")
}

/// Apple stores the serial-derived marketing names with keys such as `Q6L5-en-US_US`.
#[cfg(any(target_os = "macos", test))]
fn marketing_name_for_serial<'a>(
    mut names: impl Iterator<Item = (&'a str, &'a str)>,
    serial: &str,
) -> Option<String> {
    let serial = serial.trim();
    // Randomized 12-character serials end with a 4-character model code; older
    // 11-character serials use 3.
    let suffixes = [serial.len().checked_sub(4), serial.len().checked_sub(3)]
        .into_iter()
        .flatten()
        .filter_map(|start| serial.get(start..));
    for suffix in suffixes {
        let prefix = format!("{suffix}-");
        if let Some((_, name)) = names.find(|(key, _)| key.starts_with(&prefix)) {
            return non_empty(compact_marketing_name(name));
        }
    }
    None
}

#[cfg(target_os = "macos")]
mod hardware {
    use std::{path::Path, sync::OnceLock, time::Duration};

    use super::{marketing_name_for_serial, non_empty, Hardware};
    use crate::{
        run_controlled_command, ControlledCommandLimits, ControlledEnvironmentPolicy,
        ControlledExecutable,
    };

    pub(super) fn read() -> Hardware {
        // The model never changes while the process runs; the computer name can.
        static MODEL: OnceLock<(Option<String>, Option<String>)> = OnceLock::new();
        let (model, model_identifier) =
            MODEL.get_or_init(|| (marketing_model(), model_identifier()));
        Hardware {
            computer_name: command_text("/usr/sbin/scutil", &["--get", "ComputerName"])
                .and_then(non_empty),
            model: model.clone(),
            model_identifier: model_identifier.clone(),
        }
    }

    fn command_text(program: &str, args: &[&str]) -> Option<String> {
        let executable = ControlledExecutable::capture(Path::new(program)).ok()?;
        let output = run_controlled_command(
            "macos-device-information",
            &executable,
            args,
            ControlledEnvironmentPolicy::Inherit,
            ControlledCommandLimits {
                timeout: Duration::from_secs(3),
                stdout_bytes: 64 * 1024,
                stderr_bytes: 4 * 1024,
            },
            &|| false,
        )
        .ok()?;
        output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
    }

    fn model_identifier() -> Option<String> {
        let mut bytes = [0u8; 128];
        let mut size = bytes.len();
        // SAFETY: the buffer and its length describe valid writable memory.
        let status = unsafe {
            libc::sysctlbyname(
                c"hw.model".as_ptr(),
                bytes.as_mut_ptr().cast(),
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        if status != 0 {
            return None;
        }
        let text = std::ffi::CStr::from_bytes_with_nul(bytes.get(..size)?).ok()?;
        non_empty(text.to_str().ok()?)
    }

    fn marketing_model() -> Option<String> {
        platform_product_name().or_else(cached_marketing_model)
    }

    /// Apple silicon publishes the marketing name, e.g. "MacBook Air (15-inch, M2, 2023)",
    /// in the device tree. Intel Macs do not, so they fall back to System Profiler's cache.
    fn platform_product_name() -> Option<String> {
        let output = command_text(
            "/usr/sbin/ioreg",
            &["-rd1", "-c", "IOPlatformDevice", "-k", "product-name"],
        )?;
        let line = output
            .lines()
            .find(|line| line.contains("\"product-name\""))?;
        let name = line.split_once("<\"")?.1.split('"').next()?;
        non_empty(super::compact_marketing_name(name))
    }

    fn cached_marketing_model() -> Option<String> {
        let serial = serial_number()?;
        let path = dirs::home_dir()?.join("Library/Preferences/com.apple.SystemProfiler.plist");
        let value = plist::Value::from_file(path).ok()?;
        let names = value.as_dictionary()?.get("CPU Names")?.as_dictionary()?;
        marketing_name_for_serial(
            names
                .iter()
                .filter_map(|(key, name)| Some((key.as_str(), name.as_string()?))),
            &serial,
        )
    }

    /// The serial number only selects a locally cached marketing name. It is
    /// never returned, stored or logged.
    fn serial_number() -> Option<String> {
        let output = command_text(
            "/usr/sbin/ioreg",
            &[
                "-rd1",
                "-c",
                "IOPlatformExpertDevice",
                "-k",
                "IOPlatformSerialNumber",
            ],
        )?;
        output
            .lines()
            .find(|line| line.contains("\"IOPlatformSerialNumber\""))?
            .rsplit('"')
            .nth(1)
            .map(str::to_owned)
    }
}

#[cfg(windows)]
mod hardware {
    use super::{non_empty, Hardware};
    use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};

    pub(super) fn read() -> Hardware {
        let bios = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey("HARDWARE\\DESCRIPTION\\System\\BIOS")
            .ok();
        let value = |name: &str| {
            bios.as_ref()
                .and_then(|key| key.get_value::<String, _>(name).ok())
                .and_then(non_empty)
        };
        let manufacturer = value("SystemManufacturer");
        let product = value("SystemProductName");
        let model = match (manufacturer, product) {
            (Some(manufacturer), Some(product)) if !product.starts_with(&manufacturer) => {
                Some(format!("{manufacturer} {product}"))
            }
            (_, Some(product)) => Some(product),
            (manufacturer, None) => manufacturer,
        };
        Hardware {
            model,
            ..Hardware::default()
        }
    }
}

#[cfg(target_os = "linux")]
mod hardware {
    use super::{non_empty, Hardware};

    pub(super) fn read() -> Hardware {
        let dmi = |name: &str| {
            std::fs::read_to_string(format!("/sys/class/dmi/id/{name}"))
                .ok()
                .and_then(non_empty)
        };
        // Some vendors only fill `product_version` with the readable name.
        let product = dmi("product_name").or_else(|| dmi("product_version"));
        let model = match (dmi("sys_vendor"), product) {
            (Some(vendor), Some(product)) if !product.starts_with(&vendor) => {
                Some(format!("{vendor} {product}"))
            }
            (_, Some(product)) => Some(product),
            (vendor, None) => vendor,
        };
        Hardware {
            model,
            ..Hardware::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marketing_names_drop_chip_tokens() {
        assert_eq!(
            compact_marketing_name("MacBook Air (15-inch, M2, 2023)"),
            "MacBook Air · 15-inch · 2023"
        );
        assert_eq!(
            compact_marketing_name("MacBook Pro (16-inch, Nov 2023)"),
            "MacBook Pro · 16-inch · Nov 2023"
        );
        assert_eq!(
            compact_marketing_name("Mac mini (M2 Pro, 2023)"),
            "Mac mini · 2023"
        );
        assert_eq!(compact_marketing_name("Mac Studio"), "Mac Studio");
    }

    #[test]
    fn serial_suffix_selects_the_matching_name() {
        let names = [
            ("ABCD-en-US_US", "iMac (24-inch, M1, 2021)"),
            ("WXYZ-en-US_US", "MacBook Air (13-inch, M3, 2024)"),
        ];
        let lookup = |serial| marketing_name_for_serial(names.iter().copied(), serial);
        assert_eq!(
            lookup("C02AAAWXYZ").as_deref(),
            Some("MacBook Air · 13-inch · 2024")
        );
        assert_eq!(lookup("C02AAAQQQQ"), None);
        assert_eq!(lookup(""), None);
    }

    #[test]
    fn read_reports_core_facts_without_failing() {
        let device = read();
        assert_eq!(device.schema_version, SCHEMA_VERSION);
        assert!(!device.operating_system.is_empty());
        assert!(device.memory_total_bytes.is_some());
    }
}
