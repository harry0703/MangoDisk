use std::{ffi::OsString, os::unix::ffi::OsStringExt, path::PathBuf};

use super::process_control::{
    is_live_instance, signal_verified, ProcessStartTime, VerifiedSignalOutcome,
};
use crate::{
    process_tree::{ProcessRecord, ProcessRef, ProcessSignal, SignalOutcome},
    system_resources::process_cpu_macos::{cpu_time_ms, read_usage},
    PlatformError, PlatformResult,
};

const MAX_PROCESSES: usize = 65_536;
const PID_MARGIN: usize = 256;
/// Upper bound for one argument vector, matching the kernel limit order of magnitude.
const MAX_ARGS_BYTES: usize = 1024 * 1024;

pub(crate) fn snapshot() -> PlatformResult<Vec<ProcessRecord>> {
    let pids = list_pids()?;
    let current_uid = unsafe { libc::geteuid() };
    let mut args_buffer = vec![0u8; args_capacity()];
    let mut records = Vec::with_capacity(pids.len());
    for pid in pids {
        let Some(info) = bsd_info(pid) else { continue };
        const ZOMBIE: u32 = 5;
        if info.pbi_status == ZOMBIE {
            continue;
        }
        let owned = info.pbi_uid == current_uid;
        let executable = process_path(pid);
        let name = executable
            .as_deref()
            .and_then(std::path::Path::file_name)
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| {
                c_text(&info.pbi_name).unwrap_or_else(|| c_text(&info.pbi_comm).unwrap_or_default())
            });
        let usage = owned.then(|| read_usage(pid as u32)).flatten();
        records.push(ProcessRecord {
            pid: pid as u32,
            ppid: info.pbi_ppid,
            started_at_micros: ProcessStartTime::from_parts(
                info.pbi_start_tvsec,
                info.pbi_start_tvusec,
            )
            .as_micros(),
            owned_by_current_user: owned,
            executable,
            name,
            args: if owned {
                read_args(pid, &mut args_buffer).unwrap_or_default()
            } else {
                Vec::new()
            },
            cpu_time_ms: usage.as_ref().and_then(cpu_time_ms),
            resident_bytes: usage.as_ref().map_or(0, |usage| usage.ri_resident_size),
        });
    }
    Ok(records)
}

pub(crate) fn is_running(target: ProcessRef) -> bool {
    is_live_instance(
        target.pid as i32,
        ProcessStartTime::from_micros(target.started_at_micros),
    )
}

pub(crate) fn signal(target: ProcessRef, signal: ProcessSignal) -> SignalOutcome {
    let number = match signal {
        ProcessSignal::Terminate => libc::SIGTERM,
        ProcessSignal::Kill => libc::SIGKILL,
    };
    match signal_verified(
        target.pid as i32,
        ProcessStartTime::from_micros(target.started_at_micros),
        number,
    ) {
        VerifiedSignalOutcome::Delivered => SignalOutcome::Delivered,
        VerifiedSignalOutcome::NotRunning => SignalOutcome::NotRunning,
        VerifiedSignalOutcome::IdentityChanged => SignalOutcome::IdentityChanged,
        VerifiedSignalOutcome::Refused => SignalOutcome::Refused,
        VerifiedSignalOutcome::Failed => SignalOutcome::Failed,
    }
}

fn list_pids() -> PlatformResult<Vec<libc::pid_t>> {
    let hint = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
    if hint <= 0 {
        return Err(enumeration_error());
    }
    let mut capacity = hint as usize + PID_MARGIN;
    loop {
        if capacity > MAX_PROCESSES {
            return Err(PlatformError::operation_failed(
                "macOS process enumeration exceeded capacity limit",
            ));
        }
        let mut pids = vec![0 as libc::pid_t; capacity];
        let count = unsafe {
            libc::proc_listallpids(
                pids.as_mut_ptr().cast(),
                (capacity * std::mem::size_of::<libc::pid_t>()) as i32,
            )
        };
        if count <= 0 {
            return Err(enumeration_error());
        }
        if (count as usize) < capacity {
            pids.truncate(count as usize);
            pids.retain(|pid| *pid > 0);
            return Ok(pids);
        }
        capacity *= 2;
    }
}

fn enumeration_error() -> PlatformError {
    PlatformError::operation_failed(format!(
        "macOS process enumeration failed: {}",
        std::io::Error::last_os_error()
    ))
}

fn bsd_info(pid: libc::pid_t) -> Option<libc::proc_bsdinfo> {
    // SAFETY: `proc_bsdinfo` is plain data, so the zeroed value is valid, and
    // the kernel writes at most `size` bytes into it.
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as libc::c_int;
    let written = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTBSDINFO,
            0,
            (&mut info as *mut libc::proc_bsdinfo).cast(),
            size,
        )
    };
    (written == size).then_some(info)
}

fn process_path(pid: libc::pid_t) -> Option<PathBuf> {
    let mut buffer = [0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    let bytes = unsafe { libc::proc_pidpath(pid, buffer.as_mut_ptr().cast(), buffer.len() as u32) };
    if bytes <= 0 {
        return None;
    }
    let length = buffer
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(buffer.len());
    Some(PathBuf::from(OsString::from_vec(buffer[..length].to_vec())))
        .filter(|path| path.is_absolute())
}

fn c_text(raw: &[libc::c_char]) -> Option<String> {
    let bytes = raw
        .iter()
        .take_while(|&&byte| byte != 0)
        .map(|&byte| byte as u8)
        .collect::<Vec<_>>();
    (!bytes.is_empty()).then(|| String::from_utf8_lossy(&bytes).into_owned())
}

fn args_capacity() -> usize {
    let mut mib = [libc::CTL_KERN, libc::KERN_ARGMAX];
    let mut value: libc::c_int = 0;
    let mut size = std::mem::size_of::<libc::c_int>();
    let result = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            2,
            (&mut value as *mut libc::c_int).cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if result == 0 && value > 0 {
        (value as usize).min(MAX_ARGS_BYTES)
    } else {
        256 * 1024
    }
}

/// Reads `KERN_PROCARGS2` for one process of the current user.
fn read_args(pid: libc::pid_t, buffer: &mut [u8]) -> Option<Vec<String>> {
    let mut mib = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];
    let mut size = buffer.len();
    let result = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            3,
            buffer.as_mut_ptr().cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    (result == 0).then(|| parse_procargs2(&buffer[..size.min(buffer.len())]))?
}

/// Layout: `argc` (native `i32`), the executable path, NUL padding, then `argc` NUL-terminated arguments.
fn parse_procargs2(buffer: &[u8]) -> Option<Vec<String>> {
    let argc = usize::try_from(i32::from_ne_bytes(buffer.get(..4)?.try_into().ok()?)).ok()?;
    let rest = &buffer[4..];
    let mut rest = &rest[rest.iter().position(|&byte| byte == 0)?..];
    while let Some((0, tail)) = rest.split_first().map(|(byte, tail)| (*byte, tail)) {
        rest = tail;
    }
    Some(
        rest.split(|&byte| byte == 0)
            .take(argc)
            .map(|part| String::from_utf8_lossy(part).into_owned())
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};

    #[test]
    fn procargs2_skips_path_and_padding_and_stops_at_argc() {
        let mut buffer = 3i32.to_ne_bytes().to_vec();
        buffer.extend_from_slice(
            b"/usr/bin/node\0\0\0claude\0--remote-control\0second arg\0HOME=/x\0",
        );
        assert_eq!(
            parse_procargs2(&buffer).unwrap(),
            ["claude", "--remote-control", "second arg"]
        );
        assert!(parse_procargs2(&[1, 0]).is_none());
    }

    #[test]
    fn snapshot_reports_this_process_with_arguments_and_counters() {
        let records = snapshot().unwrap();
        let own = records
            .iter()
            .find(|record| record.pid == std::process::id())
            .expect("this process is listed");
        assert!(own.owned_by_current_user);
        assert!(!own.args.is_empty());
        assert!(own.cpu_time_ms.is_some());
        assert!(own.resident_bytes > 0);
        assert!(own.started_at_micros > 0);
        assert!(records.len() > 10);
    }

    #[test]
    fn signalling_requires_the_recorded_start_time() {
        let mut child = Command::new("/bin/sleep")
            .arg("30")
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let pid = child.id();
        let started = snapshot()
            .unwrap()
            .into_iter()
            .find(|record| record.pid == pid)
            .unwrap()
            .started_at_micros;
        let genuine = ProcessRef {
            pid,
            started_at_micros: started,
        };
        let reused = ProcessRef {
            started_at_micros: started + 1_000_000,
            ..genuine
        };

        assert_eq!(
            signal(reused, ProcessSignal::Kill),
            SignalOutcome::IdentityChanged
        );
        assert!(is_running(genuine), "a mismatched identity must not signal");
        assert!(!is_running(reused));

        assert_eq!(
            signal(genuine, ProcessSignal::Terminate),
            SignalOutcome::Delivered
        );
        // Reaping clears the zombie so the instance is observed as gone.
        child.wait().unwrap();
        assert!(!is_running(genuine));
        assert_eq!(
            signal(genuine, ProcessSignal::Kill),
            SignalOutcome::NotRunning
        );
    }
}
