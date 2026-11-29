use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::time::Instant;

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkSnapshot {
    pub id: String,
    pub name: String,
    pub rx_link_speed_bps: u64,
    pub tx_link_speed_bps: u64,
    pub rx_mbps: f64,
    pub tx_mbps: f64,
    pub is_up: bool,
    pub is_physical: bool,
}

#[derive(Clone, Debug)]
struct RawInterface {
    id: String,
    name: String,
    rx_link_speed_bps: u64,
    tx_link_speed_bps: u64,
    rx_bytes: u64,
    tx_bytes: u64,
    is_up: bool,
    is_physical: bool,
}

#[derive(Clone, Copy)]
struct Previous {
    at: Instant,
    rx_bytes: u64,
    tx_bytes: u64,
}

#[derive(Default)]
pub struct NetworkSampler {
    previous: HashMap<String, Previous>,
}

impl NetworkSampler {
    pub fn sample(&mut self) -> Vec<NetworkSnapshot> {
        let now = Instant::now();
        let rows = enumerate_interfaces();
        let mut present = HashSet::new();
        let mut output = Vec::with_capacity(rows.len());
        for row in rows {
            present.insert(row.id.clone());
            let previous = self.previous.insert(row.id.clone(), Previous {
                at: now,
                rx_bytes: row.rx_bytes,
                tx_bytes: row.tx_bytes,
            });
            let (rx_mbps, tx_mbps) = match previous {
                Some(prev) if row.is_up && now.duration_since(prev.at).as_secs_f64() <= 5.0 => {
                    let elapsed = now.duration_since(prev.at).as_secs_f64();
                    (
                        throughput_mbps(prev.rx_bytes, row.rx_bytes, elapsed).unwrap_or(0.0),
                        throughput_mbps(prev.tx_bytes, row.tx_bytes, elapsed).unwrap_or(0.0),
                    )
                }
                _ => (0.0, 0.0),
            };
            output.push(NetworkSnapshot {
                id: row.id,
                name: row.name,
                rx_link_speed_bps: row.rx_link_speed_bps,
                tx_link_speed_bps: row.tx_link_speed_bps,
                rx_mbps: if row.is_up { rx_mbps } else { 0.0 },
                tx_mbps: if row.is_up { tx_mbps } else { 0.0 },
                is_up: row.is_up,
                is_physical: row.is_physical,
            });
        }
        self.previous.retain(|id, _| present.contains(id));
        output.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        output
    }
}

/// Calculates decimal Mbps from cumulative octets and monotonic elapsed time.
/// Counter reset/wrap and invalid elapsed intervals are treated as a fresh baseline.
pub fn throughput_mbps(previous: u64, current: u64, elapsed_seconds: f64) -> Option<f64> {
    if current < previous || !elapsed_seconds.is_finite() || elapsed_seconds <= 0.0 || elapsed_seconds > 5.0 {
        return None;
    }
    Some((current - previous) as f64 * 8.0 / elapsed_seconds / 1_000_000.0)
}

#[cfg(windows)]
fn enumerate_interfaces() -> Vec<RawInterface> {
    use std::ffi::c_void;
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        FreeMibTable, GetIfTable2, MIB_IF_TABLE2,
    };

    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    let status = unsafe { GetIfTable2(&mut table) };
    if status != 0 || table.is_null() {
        return Vec::new();
    }

    let rows = unsafe {
        let count = (*table).NumEntries as usize;
        std::slice::from_raw_parts((*table).Table.as_ptr(), count)
    };
    let output = rows.iter().filter_map(|row| {
        // IF_TYPE_SOFTWARE_LOOPBACK is 24. Do not offer loopback as a selectable NIC.
        if row.Type == 24 {
            return None;
        }
        let end = row.Alias.iter().position(|value| *value == 0).unwrap_or(row.Alias.len());
        let name = String::from_utf16_lossy(&row.Alias[..end]);
        let guid = row.InterfaceGuid;
        let id = format!(
            "{{{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}}}",
            guid.data1, guid.data2, guid.data3,
            guid.data4[0], guid.data4[1], guid.data4[2], guid.data4[3],
            guid.data4[4], guid.data4[5], guid.data4[6], guid.data4[7]
        );
        Some(RawInterface {
            id,
            name: if name.is_empty() { "Network Interface".into() } else { name },
            rx_link_speed_bps: row.ReceiveLinkSpeed,
            tx_link_speed_bps: row.TransmitLinkSpeed,
            rx_bytes: row.InOctets,
            tx_bytes: row.OutOctets,
            is_up: row.OperStatus == 1,
            // HardwareInterface is bit 0; FilterInterface is bit 1.
            is_physical: row.InterfaceAndOperStatusFlags._bitfield & 0x03 == 0x01,
        })
    }).collect();
    unsafe { FreeMibTable(table as *const c_void); }
    output
}

#[cfg(not(windows))]
fn enumerate_interfaces() -> Vec<RawInterface> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn throughput_uses_elapsed_time_and_decimal_mbps() {
        assert!((throughput_mbps(1_000, 1_001_000, 1.0).unwrap() - 8.0).abs() < 0.0001);
        assert!((throughput_mbps(0, 62_500_000, 0.5).unwrap() - 1000.0).abs() < 0.0001);
    }

    #[test]
    fn counter_reset_and_invalid_elapsed_are_rejected() {
        assert_eq!(throughput_mbps(100, 99, 1.0), None);
        assert_eq!(throughput_mbps(100, 200, 0.0), None);
        assert_eq!(throughput_mbps(100, 200, 6.0), None);
    }

    #[test]
    fn stable_counters_report_zero_throughput() {
        assert_eq!(throughput_mbps(42, 42, 0.5), Some(0.0));
    }
}

/// Shared selection policy for automatic cycling and fixed adapter selection.
pub fn eligible_interfaces(samples: &[NetworkSnapshot], include_virtual: bool) -> Vec<&NetworkSnapshot> {
    samples.iter().filter(|sample| include_virtual || sample.is_physical).collect()
}

#[cfg(test)]
mod selection_tests {
    use super::*;
    #[test]
    fn physical_only_by_default_and_virtual_opt_in() {
        let sample = |name: &str, is_physical: bool| NetworkSnapshot {
            id: name.into(), name: name.into(), rx_link_speed_bps: 0,
            tx_link_speed_bps: 0, rx_mbps: 0.0, tx_mbps: 0.0, is_up: true, is_physical,
        };
        let rows = [sample("Ethernet", true), sample("Tailscale", false)];
        assert_eq!(eligible_interfaces(&rows, false).len(), 1);
        assert_eq!(eligible_interfaces(&rows, false)[0].name, "Ethernet");
        assert_eq!(eligible_interfaces(&rows, true).len(), 2);
        assert!(eligible_interfaces(&rows[1..], false).is_empty());
    }
}
