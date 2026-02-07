use std::fs;

#[derive(Clone, Debug, Default)]
pub struct NetworkInterface {
    pub name: String,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub rx_packets: u64,
    pub tx_packets: u64,
}

#[derive(Clone, Debug, Default)]
pub struct NetworkSnapshot {
    pub interfaces: Vec<NetworkInterface>,
    pub total_rx_bytes: u64,
    pub total_tx_bytes: u64,
}

#[derive(Clone, Debug, Default)]
pub struct NetworkRate {
    pub rx_bytes_per_sec: f64,
    pub tx_bytes_per_sec: f64,
    pub total_rx: u64,
    pub total_tx: u64,
}

/// Read network interface stats from /proc/net/dev.
pub fn read_network_stats() -> NetworkSnapshot {
    let content = fs::read_to_string("/proc/net/dev").unwrap_or_default();
    let mut interfaces = Vec::new();
    let mut total_rx = 0u64;
    let mut total_tx = 0u64;

    for line in content.lines().skip(2) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 10 {
            continue;
        }
        let name = parts[0].trim_end_matches(':').to_string();
        if name == "lo" {
            continue;
        }

        let rx_bytes: u64 = parts[1].parse().unwrap_or(0);
        let rx_packets: u64 = parts[2].parse().unwrap_or(0);
        let tx_bytes: u64 = parts[9].parse().unwrap_or(0);
        let tx_packets: u64 = parts[10].parse().unwrap_or(0);

        total_rx += rx_bytes;
        total_tx += tx_bytes;

        interfaces.push(NetworkInterface {
            name,
            rx_bytes,
            tx_bytes,
            rx_packets,
            tx_packets,
        });
    }

    NetworkSnapshot {
        interfaces,
        total_rx_bytes: total_rx,
        total_tx_bytes: total_tx,
    }
}

/// Calculate network rates between two snapshots.
pub fn calculate_rate(
    prev: &NetworkSnapshot,
    curr: &NetworkSnapshot,
    interval_secs: f64,
) -> NetworkRate {
    if interval_secs <= 0.0 {
        return NetworkRate::default();
    }

    let rx_diff = curr.total_rx_bytes.saturating_sub(prev.total_rx_bytes);
    let tx_diff = curr.total_tx_bytes.saturating_sub(prev.total_tx_bytes);

    NetworkRate {
        rx_bytes_per_sec: rx_diff as f64 / interval_secs,
        tx_bytes_per_sec: tx_diff as f64 / interval_secs,
        total_rx: curr.total_rx_bytes,
        total_tx: curr.total_tx_bytes,
    }
}
