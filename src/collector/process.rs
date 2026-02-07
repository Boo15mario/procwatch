use std::collections::HashMap;
use std::fs;

#[derive(Clone, Debug)]
pub struct ProcessInfo {
    pub pid: i32,
    pub ppid: i32,
    pub name: String,
    pub command_line: String,
    pub status: char,
    pub uid: u32,
    pub cpu_percent: f64,
    pub memory_bytes: u64,        // RSS in bytes
    pub virtual_memory: u64,      // VmSize
    pub resident_memory: u64,     // VmRSS
    pub writable_memory: u64,     // RssAnon
    pub shared_memory: u64,       // RssShmem + RssFile
    pub cpu_time: u64,            // utime + stime in ticks
    pub start_time: u64,          // starttime in ticks
    pub nice: i64,
    pub priority: i64,
    pub wchan: String,
    pub cgroup: String,
    pub unit: String,
    pub session: i32,
    pub seat: String,
    pub owner: String,
    pub security_context: String,
    pub disk_read_total: u64,
    pub disk_write_total: u64,
    pub disk_read_rate: f64,
    pub disk_write_rate: f64,
}

/// Previous process state for delta calculations.
#[derive(Clone, Debug)]
pub struct PrevProcessState {
    pub cpu_time: u64,
    pub disk_read: u64,
    pub disk_write: u64,
}

/// Read all processes from /proc.
pub fn read_processes(
    prev_states: &HashMap<i32, PrevProcessState>,
    total_cpu_ticks_delta: u64,
    interval_secs: f64,
    num_cpus: usize,
) -> (Vec<ProcessInfo>, HashMap<i32, PrevProcessState>) {
    let mut processes = Vec::new();
    let mut new_states = HashMap::new();

    let proc_dir = match fs::read_dir("/proc") {
        Ok(d) => d,
        Err(_) => return (processes, new_states),
    };

    for entry in proc_dir.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        let pid: i32 = match name_str.parse() {
            Ok(p) => p,
            Err(_) => continue,
        };

        if let Some(info) = read_single_process(pid, prev_states, total_cpu_ticks_delta, interval_secs, num_cpus) {
            new_states.insert(
                pid,
                PrevProcessState {
                    cpu_time: info.cpu_time,
                    disk_read: info.disk_read_total,
                    disk_write: info.disk_write_total,
                },
            );
            processes.push(info);
        }
    }

    (processes, new_states)
}

fn read_single_process(
    pid: i32,
    prev_states: &HashMap<i32, PrevProcessState>,
    total_cpu_ticks_delta: u64,
    interval_secs: f64,
    num_cpus: usize,
) -> Option<ProcessInfo> {
    let proc_path = format!("/proc/{}", pid);

    // Read /proc/[pid]/stat
    let stat_content = fs::read_to_string(format!("{}/stat", proc_path)).ok()?;
    let stat = parse_stat(&stat_content)?;

    // Read /proc/[pid]/status for memory details and UID
    let status_content = fs::read_to_string(format!("{}/status", proc_path)).unwrap_or_default();
    let status_fields = parse_status(&status_content);

    // Read /proc/[pid]/cmdline
    let cmdline = fs::read_to_string(format!("{}/cmdline", proc_path))
        .unwrap_or_default()
        .replace('\0', " ")
        .trim()
        .to_string();

    // Read /proc/[pid]/io (may fail due to permissions)
    let (disk_read, disk_write) = read_io(pid);

    // Read /proc/[pid]/cgroup
    let cgroup = fs::read_to_string(format!("{}/cgroup", proc_path))
        .unwrap_or_default()
        .lines()
        .next()
        .unwrap_or("")
        .to_string();

    // Parse cgroup for systemd unit
    let unit = cgroup
        .split('/')
        .last()
        .unwrap_or("")
        .to_string();

    // Security context from /proc/[pid]/attr/current
    let security_context = fs::read_to_string(format!("{}/attr/current", proc_path))
        .unwrap_or_default()
        .trim()
        .to_string();

    // Wchan
    let wchan = fs::read_to_string(format!("{}/wchan", proc_path))
        .unwrap_or_default()
        .trim()
        .to_string();

    let cpu_time = stat.utime + stat.stime;

    // Calculate CPU% (scaled so one full core = 100%)
    let cpu_percent = if let Some(prev) = prev_states.get(&pid) {
        if total_cpu_ticks_delta > 0 {
            let proc_delta = cpu_time.saturating_sub(prev.cpu_time);
            (proc_delta as f64 / total_cpu_ticks_delta as f64) * 100.0 * num_cpus.max(1) as f64
        } else {
            0.0
        }
    } else {
        0.0
    };

    // Calculate disk rates
    let (disk_read_rate, disk_write_rate) = if let Some(prev) = prev_states.get(&pid) {
        if interval_secs > 0.0 {
            let dr = disk_read.saturating_sub(prev.disk_read) as f64 / interval_secs;
            let dw = disk_write.saturating_sub(prev.disk_write) as f64 / interval_secs;
            (dr, dw)
        } else {
            (0.0, 0.0)
        }
    } else {
        (0.0, 0.0)
    };

    let uid = status_fields.uid;
    let vm_size = status_fields.vm_size;
    let vm_rss = status_fields.vm_rss;
    let rss_anon = status_fields.rss_anon;
    let rss_shared = status_fields.rss_file + status_fields.rss_shmem;

    Some(ProcessInfo {
        pid,
        ppid: stat.ppid,
        name: stat.name,
        command_line: if cmdline.is_empty() {
            format!("[{}]", stat.name_raw)
        } else {
            cmdline
        },
        status: stat.state,
        uid,
        cpu_percent,
        memory_bytes: vm_rss,
        virtual_memory: vm_size,
        resident_memory: vm_rss,
        writable_memory: rss_anon,
        shared_memory: rss_shared,
        cpu_time,
        start_time: stat.starttime,
        nice: stat.nice,
        priority: stat.priority,
        wchan,
        cgroup,
        unit,
        session: stat.session,
        seat: String::new(),
        owner: String::new(),
        security_context,
        disk_read_total: disk_read,
        disk_write_total: disk_write,
        disk_read_rate,
        disk_write_rate,
    })
}

struct StatFields {
    name: String,
    name_raw: String,
    state: char,
    ppid: i32,
    session: i32,
    utime: u64,
    stime: u64,
    nice: i64,
    priority: i64,
    starttime: u64,
}

fn parse_stat(content: &str) -> Option<StatFields> {
    // Format: pid (comm) state ppid pgrp session tty_nr tpgid flags
    //         minflt cminflt majflt cmajflt utime stime cutime cstime
    //         priority nice num_threads itrealvalue starttime ...
    let open = content.find('(')?;
    let close = content.rfind(')')?;

    let name_raw = content[open + 1..close].to_string();
    // Truncate very long names for display
    let name = if name_raw.len() > 64 {
        format!("{}...", &name_raw[..61])
    } else {
        name_raw.clone()
    };

    let rest = &content[close + 2..];
    let fields: Vec<&str> = rest.split_whitespace().collect();
    if fields.len() < 20 {
        return None;
    }

    Some(StatFields {
        name,
        name_raw,
        state: fields[0].chars().next().unwrap_or('?'),
        ppid: fields[1].parse().unwrap_or(0),
        session: fields[3].parse().unwrap_or(0),
        utime: fields[11].parse().unwrap_or(0),
        stime: fields[12].parse().unwrap_or(0),
        priority: fields[15].parse().unwrap_or(0),
        nice: fields[16].parse().unwrap_or(0),
        starttime: fields[19].parse().unwrap_or(0),
    })
}

struct StatusFields {
    uid: u32,
    vm_size: u64,
    vm_rss: u64,
    rss_anon: u64,
    rss_file: u64,
    rss_shmem: u64,
}

fn parse_status(content: &str) -> StatusFields {
    let mut fields = StatusFields {
        uid: 0,
        vm_size: 0,
        vm_rss: 0,
        rss_anon: 0,
        rss_file: 0,
        rss_shmem: 0,
    };

    for line in content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 2 {
            continue;
        }
        match parts[0] {
            "Uid:" => {
                fields.uid = parts[1].parse().unwrap_or(0);
            }
            "VmSize:" => {
                fields.vm_size = parts[1].parse::<u64>().unwrap_or(0) * 1024;
            }
            "VmRSS:" => {
                fields.vm_rss = parts[1].parse::<u64>().unwrap_or(0) * 1024;
            }
            "RssAnon:" => {
                fields.rss_anon = parts[1].parse::<u64>().unwrap_or(0) * 1024;
            }
            "RssFile:" => {
                fields.rss_file = parts[1].parse::<u64>().unwrap_or(0) * 1024;
            }
            "RssShmem:" => {
                fields.rss_shmem = parts[1].parse::<u64>().unwrap_or(0) * 1024;
            }
            _ => {}
        }
    }

    fields
}

fn read_io(pid: i32) -> (u64, u64) {
    let content = match fs::read_to_string(format!("/proc/{}/io", pid)) {
        Ok(c) => c,
        Err(_) => return (0, 0),
    };

    let mut read_bytes = 0u64;
    let mut write_bytes = 0u64;

    for line in content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 2 {
            continue;
        }
        match parts[0] {
            "read_bytes:" => read_bytes = parts[1].parse().unwrap_or(0),
            "write_bytes:" => write_bytes = parts[1].parse().unwrap_or(0),
            _ => {}
        }
    }

    (read_bytes, write_bytes)
}
