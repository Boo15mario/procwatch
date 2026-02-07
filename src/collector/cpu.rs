use std::fs;

/// Raw CPU times from /proc/stat for a single core (or total).
#[derive(Clone, Debug, Default)]
pub struct CpuTimes {
    pub user: u64,
    pub nice: u64,
    pub system: u64,
    pub idle: u64,
    pub iowait: u64,
    pub irq: u64,
    pub softirq: u64,
    pub steal: u64,
}

impl CpuTimes {
    pub fn total(&self) -> u64 {
        self.user + self.nice + self.system + self.idle + self.iowait + self.irq + self.softirq + self.steal
    }

    pub fn active(&self) -> u64 {
        self.total() - self.idle - self.iowait
    }
}

/// Snapshot of all CPU times.
#[derive(Clone, Debug)]
pub struct CpuSnapshot {
    pub total: CpuTimes,
    pub per_core: Vec<CpuTimes>,
}

/// Read current CPU times from /proc/stat.
pub fn read_cpu_times() -> CpuSnapshot {
    let content = fs::read_to_string("/proc/stat").unwrap_or_default();
    let mut total = CpuTimes::default();
    let mut per_core = Vec::new();

    for line in content.lines() {
        if line.starts_with("cpu ") {
            total = parse_cpu_line(line);
        } else if line.starts_with("cpu") {
            per_core.push(parse_cpu_line(line));
        }
    }

    CpuSnapshot { total, per_core }
}

fn parse_cpu_line(line: &str) -> CpuTimes {
    let parts: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();

    CpuTimes {
        user: parts.first().copied().unwrap_or(0),
        nice: parts.get(1).copied().unwrap_or(0),
        system: parts.get(2).copied().unwrap_or(0),
        idle: parts.get(3).copied().unwrap_or(0),
        iowait: parts.get(4).copied().unwrap_or(0),
        irq: parts.get(5).copied().unwrap_or(0),
        softirq: parts.get(6).copied().unwrap_or(0),
        steal: parts.get(7).copied().unwrap_or(0),
    }
}

/// Calculate CPU usage percentages from two snapshots.
pub fn calculate_usage(prev: &CpuSnapshot, curr: &CpuSnapshot) -> CpuUsage {
    let total_pct = calc_pct(&prev.total, &curr.total);
    let per_core_pct: Vec<f64> = prev
        .per_core
        .iter()
        .zip(curr.per_core.iter())
        .map(|(p, c)| calc_pct(p, c))
        .collect();

    CpuUsage {
        total: total_pct,
        per_core: per_core_pct,
    }
}

fn calc_pct(prev: &CpuTimes, curr: &CpuTimes) -> f64 {
    let total_diff = curr.total().saturating_sub(prev.total());
    if total_diff == 0 {
        return 0.0;
    }
    let active_diff = curr.active().saturating_sub(prev.active());
    (active_diff as f64 / total_diff as f64) * 100.0
}

#[derive(Clone, Debug, Default)]
pub struct CpuUsage {
    pub total: f64,
    pub per_core: Vec<f64>,
}
