use std::fs;

#[derive(Clone, Debug, Default)]
pub struct DiskStats {
    pub read_bytes: u64,
    pub write_bytes: u64,
}

#[derive(Clone, Debug, Default)]
pub struct DiskRate {
    pub read_bytes_per_sec: f64,
    pub write_bytes_per_sec: f64,
}

/// Read disk I/O stats from /proc/diskstats.
pub fn read_disk_stats() -> DiskStats {
    let content = fs::read_to_string("/proc/diskstats").unwrap_or_default();
    let mut total_read = 0u64;
    let mut total_write = 0u64;

    for line in content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 14 {
            continue;
        }
        let name = parts[2];
        // Only count whole disks (sd*, nvme*n*, vd*), not partitions
        let is_disk = (name.starts_with("sd") && name.len() == 3)
            || (name.starts_with("nvme") && name.contains('n') && !name.contains('p'))
            || (name.starts_with("vd") && name.len() == 3);

        if is_disk {
            // Field 6 = sectors read, field 10 = sectors written (512 bytes each)
            let sectors_read: u64 = parts[5].parse().unwrap_or(0);
            let sectors_written: u64 = parts[9].parse().unwrap_or(0);
            total_read += sectors_read * 512;
            total_write += sectors_written * 512;
        }
    }

    DiskStats {
        read_bytes: total_read,
        write_bytes: total_write,
    }
}

/// Calculate disk I/O rates between two snapshots.
pub fn calculate_rate(prev: &DiskStats, curr: &DiskStats, interval_secs: f64) -> DiskRate {
    if interval_secs <= 0.0 {
        return DiskRate::default();
    }

    DiskRate {
        read_bytes_per_sec: curr.read_bytes.saturating_sub(prev.read_bytes) as f64 / interval_secs,
        write_bytes_per_sec: curr.write_bytes.saturating_sub(prev.write_bytes) as f64
            / interval_secs,
    }
}
