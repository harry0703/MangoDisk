//! Read-only IP subinterface byte counter fallback for virtual Windows adapters
//! whose NDIS miniport driver omits one direction in `GetIfTable2` (for example,
//! TAP-Windows Adapter V9 reporting `InOctets == 0` while receiving traffic).

use std::{
    collections::{HashMap, HashSet},
    io::Write,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const MAX_FALLBACK_INTERFACES: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SubinterfaceTotals {
    pub received: u64,
    pub transmitted: u64,
    families: u8,
}

#[derive(Default)]
pub(super) struct FallbackState {
    /// Interfaces that previously relied on IP subinterface counters, keyed by
    /// `InterfaceIndex` with the IP-family bitmask (`1` = IPv4, `2` = IPv6)
    /// observed on the previous tick. A transient read failure or family-set
    /// change suppresses counters for that tick so `NetworkDelta` resets its
    /// baseline instead of emitting a synthetic rate spike.
    active: HashMap<u32, u8>,
    failed: bool,
}

impl FallbackState {
    pub(super) fn retain_candidates(&mut self, candidates: &HashSet<u32>) {
        self.active.retain(|index, _| candidates.contains(index));
    }

    pub(super) fn resolve(
        &mut self,
        interface_index: u32,
        in_octets: u64,
        out_octets: u64,
    ) -> Option<(u64, u64)> {
        let totals = query_subinterface_totals(interface_index);
        self.apply(interface_index, in_octets, out_octets, totals)
    }

    fn apply(
        &mut self,
        interface_index: u32,
        in_octets: u64,
        out_octets: u64,
        totals: Option<SubinterfaceTotals>,
    ) -> Option<(u64, u64)> {
        let Some(totals) = totals else {
            if !self.failed {
                log::warn!(
                    "network_ip_subinterface_counters_unavailable interface_index={interface_index}"
                );
                self.failed = true;
            }
            if self.active.contains_key(&interface_index) {
                return None;
            }
            return Some((in_octets, out_octets));
        };
        if self.failed {
            log::info!(
                "network_ip_subinterface_counters_recovered interface_index={interface_index}"
            );
            self.failed = false;
        }
        let received = if in_octets == 0 && totals.received > 0 {
            totals.received
        } else {
            in_octets
        };
        let transmitted = if out_octets == 0 && totals.transmitted > 0 {
            totals.transmitted
        } else {
            out_octets
        };
        let used_fallback = received != in_octets || transmitted != out_octets;
        if !used_fallback {
            if self.active.remove(&interface_index).is_some() {
                return None;
            }
            return Some((in_octets, out_octets));
        }
        let previous = self.active.insert(interface_index, totals.families);
        if previous.is_some_and(|before| before != totals.families) {
            return None;
        }
        Some((received, transmitted))
    }
}

pub(super) fn needs_fallback(
    connected: bool,
    physical: bool,
    routed: bool,
    in_octets: u64,
    out_octets: u64,
) -> bool {
    connected
        && !physical
        && routed
        && ((in_octets == 0 && out_octets > 0) || (out_octets == 0 && in_octets > 0))
}

pub(super) fn cap_candidates(candidates: &mut Vec<(u32, u32)>) {
    candidates.sort_by_key(|(metric, index)| (*metric, *index));
    candidates.truncate(MAX_FALLBACK_INTERFACES);
}

fn netsh_path() -> PathBuf {
    std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
        .join("System32")
        .join("netsh.exe")
}

fn query_subinterface_totals(interface_index: u32) -> Option<SubinterfaceTotals> {
    let mut child = Command::new(netsh_path())
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    if let Some(mut stdin) = child.stdin.take() {
        let script = format!(
            "interface ipv4 show subinterfaces interface={interface_index}\r\ninterface ipv6 show subinterfaces interface={interface_index}\r\n"
        );
        let _ = stdin.write_all(script.as_bytes());
    }
    let output = child.wait_with_output().ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_subinterface_output(&stdout)
}

/// Parse one or two `netsh interface ipv4/ipv6 show subinterfaces interface=<idx>`
/// tables in a locale-independent manner. Every Windows locale emits a dashed
/// column separator followed by `<MTU> <MediaSenseState> <BytesIn> <BytesOut> <Interface>`.
fn parse_subinterface_output(output: &str) -> Option<SubinterfaceTotals> {
    let mut received: u64 = 0;
    let mut transmitted: u64 = 0;
    let mut families: u8 = 0;
    let mut prompt_section: u8 = 0;
    let mut fallback_section: u8 = 0;
    let mut expect_row = false;
    for raw_line in output.lines() {
        let line = raw_line.trim();
        if line.starts_with("netsh>") {
            prompt_section = prompt_section.saturating_add(1);
            expect_row = false;
            continue;
        }
        if is_separator_line(line) {
            expect_row = true;
            continue;
        }
        if !expect_row {
            continue;
        }
        if line.is_empty() {
            expect_row = false;
            continue;
        }
        expect_row = false;
        if let Some((row_in, row_out)) = parse_data_row(line) {
            received = received.saturating_add(row_in);
            transmitted = transmitted.saturating_add(row_out);
            let bit = if prompt_section > 0 {
                prompt_section.saturating_sub(1)
            } else {
                let current = fallback_section;
                fallback_section = fallback_section.saturating_add(1);
                current
            };
            if bit < 8 {
                families |= 1u8 << bit;
            }
        }
    }
    (families != 0).then_some(SubinterfaceTotals {
        received,
        transmitted,
        families,
    })
}

fn is_separator_line(line: &str) -> bool {
    let mut columns = 0usize;
    for token in line.split_whitespace() {
        if token.len() < 3 || !token.bytes().all(|byte| byte == b'-') {
            return false;
        }
        columns += 1;
    }
    columns >= 4
}

fn parse_data_row(line: &str) -> Option<(u64, u64)> {
    let mut fields = line.split_whitespace();
    let _mtu = fields.next()?.parse::<u64>().ok()?;
    let _media_sense = fields.next()?.parse::<u64>().ok()?;
    let bytes_in = fields.next()?.parse::<u64>().ok()?;
    let bytes_out = fields.next()?.parse::<u64>().ok()?;
    let _interface_name = fields.next()?;
    Some((bytes_in, bytes_out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_english_and_localized_ipv4_and_ipv6_subinterface_tables() {
        let sample = "\
netsh>\r\n\
   MTU  MediaSenseState   \u{4F20}\u{5165}\u{5B57}\u{8282}  \u{4F20}\u{51FA}\u{5B57}\u{8282}      \u{63A5}\u{53E3}\r\n\
------  ---------------  ---------  ---------  -------------\r\n\
  1430                1  656486259  429043834  nekodrop\r\n\
\r\n\
netsh>\r\n\
   MTU  MediaSenseState   Bytes In  Bytes Out  Interface\r\n\
------  ---------------  ---------  ---------  -------------\r\n\
  1500                1   57501538    5416143  nekodrop\r\n\
\r\n\
netsh>";
        let parsed = parse_subinterface_output(sample).expect("both tables must parse");
        assert_eq!(parsed.received, 656_486_259 + 57_501_538);
        assert_eq!(parsed.transmitted, 429_043_834 + 5_416_143);
        assert_eq!(parsed.families, 0b11);
    }

    #[test]
    fn parses_ipv4_only_when_ipv6_is_absent_and_rejects_empty_output() {
        let ipv4_only = "\
netsh>\r\n\
   MTU  MediaSenseState   Bytes In  Bytes Out  Interface\r\n\
------  ---------------  ---------  ---------  -------------\r\n\
  1430                1     123456      78900  nekodrop\r\n\
\r\n\
netsh>Element not found.\r\n\
netsh>";
        let parsed = parse_subinterface_output(ipv4_only).expect("ipv4 table must parse");
        assert_eq!(parsed.received, 123_456);
        assert_eq!(parsed.transmitted, 78_900);
        assert_eq!(parsed.families, 0b01);
        let ipv6_only = "\
netsh>Element not found.\r\n\
netsh>\r\n\
   MTU  MediaSenseState   Bytes In  Bytes Out  Interface\r\n\
------  ---------------  ---------  ---------  -------------\r\n\
  1500                1     222222      33333  nekodrop\r\n\
\r\n\
netsh>";
        let parsed_v6 = parse_subinterface_output(ipv6_only).expect("ipv6 table must parse");
        assert_eq!(parsed_v6.received, 222_222);
        assert_eq!(parsed_v6.transmitted, 33_333);
        assert_eq!(parsed_v6.families, 0b10);
        assert_ne!(parsed.families, parsed_v6.families);
        assert!(parse_subinterface_output("netsh>Element not found.\r\n").is_none());
    }

    #[test]
    fn fallback_state_suppresses_spikes_on_transient_failure_and_family_change() {
        let mut state = FallbackState::default();
        let initial = SubinterfaceTotals {
            received: 500_000,
            transmitted: 400_000,
            families: 0b11,
        };
        // Backfills missing receive counter while preserving GetIfTable2 OutOctets.
        assert_eq!(
            state.apply(40, 0, 410_000, Some(initial)),
            Some((500_000, 410_000))
        );
        // A transient netsh failure suppresses counters instead of dropping to 0.
        assert_eq!(state.apply(40, 0, 412_000, None), None);
        // Recovery with the same family set succeeds cleanly.
        let next = SubinterfaceTotals {
            received: 505_000,
            transmitted: 405_000,
            families: 0b11,
        };
        assert_eq!(
            state.apply(40, 0, 415_000, Some(next)),
            Some((505_000, 415_000))
        );
        // A family-set transition resets baseline by suppressing that single tick.
        let ipv4_only = SubinterfaceTotals {
            received: 450_000,
            transmitted: 400_000,
            families: 0b01,
        };
        assert_eq!(state.apply(40, 0, 416_000, Some(ipv4_only)), None);
        assert_eq!(
            state.apply(40, 0, 417_000, Some(ipv4_only)),
            Some((450_000, 417_000))
        );
    }

    #[test]
    fn fallback_predicate_targets_only_connected_routed_virtual_asymmetric_counters() {
        assert!(needs_fallback(true, false, true, 0, 100));
        assert!(needs_fallback(true, false, true, 100, 0));
        assert!(!needs_fallback(true, false, true, 100, 200));
        assert!(!needs_fallback(true, false, true, 0, 0));
        assert!(!needs_fallback(true, true, true, 0, 100));
        assert!(!needs_fallback(true, false, false, 0, 100));
        assert!(!needs_fallback(false, false, true, 0, 100));
    }
}
