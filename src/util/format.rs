/// Format bytes as IEC units (KiB, MiB, GiB, TiB).
pub fn format_bytes_iec(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    const TIB: f64 = GIB * 1024.0;

    let b = bytes as f64;
    if b >= TIB {
        format!("{:.1} TiB", b / TIB)
    } else if b >= GIB {
        format!("{:.1} GiB", b / GIB)
    } else if b >= MIB {
        format!("{:.1} MiB", b / MIB)
    } else if b >= KIB {
        format!("{:.1} KiB", b / KIB)
    } else {
        format!("{} B", bytes)
    }
}

/// Format bytes per second with IEC units.
pub fn format_bytes_rate(bytes_per_sec: f64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;

    let b = bytes_per_sec.abs();
    if b >= GIB {
        format!("{:.1} GiB/s", bytes_per_sec / GIB)
    } else if b >= MIB {
        format!("{:.1} MiB/s", bytes_per_sec / MIB)
    } else if b >= KIB {
        format!("{:.1} KiB/s", bytes_per_sec / KIB)
    } else {
        format!("{:.0} B/s", bytes_per_sec)
    }
}

/// Format bits per second with SI units.
pub fn format_bits_rate(bits_per_sec: f64) -> String {
    const K: f64 = 1000.0;
    const M: f64 = K * 1000.0;
    const G: f64 = M * 1000.0;

    let b = bits_per_sec.abs();
    if b >= G {
        format!("{:.1} Gbps", bits_per_sec / G)
    } else if b >= M {
        format!("{:.1} Mbps", bits_per_sec / M)
    } else if b >= K {
        format!("{:.1} kbps", bits_per_sec / K)
    } else {
        format!("{:.0} bps", bits_per_sec)
    }
}

/// Format a duration in seconds to "Xd Xh Xm Xs".
pub fn format_duration(total_secs: u64) -> String {
    let days = total_secs / 86400;
    let hours = (total_secs % 86400) / 3600;
    let minutes = (total_secs % 3600) / 60;
    let secs = total_secs % 60;

    if days > 0 {
        format!("{}d {}h {}m", days, hours, minutes)
    } else if hours > 0 {
        format!("{}h {}m {}s", hours, minutes, secs)
    } else if minutes > 0 {
        format!("{}m {}s", minutes, secs)
    } else {
        format!("{}s", secs)
    }
}

/// Format CPU time (in clock ticks) to human readable.
pub fn format_cpu_time(ticks: u64) -> String {
    let clk_tck = procfs::ticks_per_second();
    let total_secs = ticks / clk_tck;
    let centisecs = (ticks % clk_tck) * 100 / clk_tck;
    let minutes = total_secs / 60;
    let secs = total_secs % 60;
    format!("{}:{:02}.{:02}", minutes, secs, centisecs)
}

/// Format a percentage with one decimal.
pub fn format_percent(val: f64) -> String {
    format!("{:.1}%", val)
}

/// Format a nice value.
pub fn format_nice(nice: i64) -> String {
    format!("{}", nice)
}

/// Format process status from kernel state and CPU activity into a
/// user-friendly string.  On Linux almost every process is technically
/// in state 'S' (interruptible sleep) at any given instant, even when
/// actively doing work between sleeps.  Showing "Sleeping" for all of
/// them is misleading, so we derive a friendlier status:
///   - Kernel 'R'                        → "Running"
///   - Kernel 'S' or 'I' with cpu% > 0   → "Running"
///   - Kernel 'S' with cpu% == 0          → "Sleeping"
///   - Kernel 'I' with cpu% == 0          → "Idle"
///   - Other states are reported as-is (Stopped, Zombie, …)
pub fn format_status_with_cpu(status: char, cpu_percent: f64) -> &'static str {
    match status {
        'R' => "Running",
        'S' => {
            if cpu_percent > 0.0 {
                "Running"
            } else {
                "Sleeping"
            }
        }
        'D' => "Disk Sleep",
        'Z' => "Zombie",
        'T' => "Stopped",
        't' => "Tracing Stop",
        'X' | 'x' => "Dead",
        'K' => "Wakekill",
        'W' => "Waking",
        'P' => "Parked",
        'I' => {
            if cpu_percent > 0.0 {
                "Running"
            } else {
                "Idle"
            }
        }
        _ => "Unknown",
    }
}

/// Format raw kernel process status character (without CPU heuristic).
pub fn format_status(status: char) -> &'static str {
    match status {
        'R' => "Running",
        'S' => "Sleeping",
        'D' => "Disk Sleep",
        'Z' => "Zombie",
        'T' => "Stopped",
        't' => "Tracing Stop",
        'X' | 'x' => "Dead",
        'K' => "Wakekill",
        'W' => "Waking",
        'P' => "Parked",
        'I' => "Idle",
        _ => "Unknown",
    }
}
