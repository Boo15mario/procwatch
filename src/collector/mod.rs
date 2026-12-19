pub mod cpu;
pub mod disk;
pub mod filesystem;
pub mod memory;
pub mod network;
pub mod process;
pub mod system_info;

use cpu::CpuUsage;
use disk::DiskRate;
use filesystem::FilesystemInfo;
use memory::MemoryInfo;
use network::NetworkRate;
use process::{PrevProcessState, ProcessInfo};

use gtk4::glib;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

/// Complete system snapshot sent from collector to UI.
#[derive(Clone, Debug)]
pub struct SystemSnapshot {
    pub cpu_usage: CpuUsage,
    pub memory: MemoryInfo,
    pub network_rate: NetworkRate,
    pub disk_rate: DiskRate,
    pub processes: Vec<ProcessInfo>,
    pub filesystems: Vec<FilesystemInfo>,
}

/// Handle for controlling the collector thread.
pub struct CollectorHandle {
    stop_flag: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl CollectorHandle {
    pub fn stop(&self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }
}

impl Drop for CollectorHandle {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

/// Wrapper around glib receiver for attaching to main context.
pub struct SnapshotReceiver {
    rx: mpsc::Receiver<SystemSnapshot>,
}

impl SnapshotReceiver {
    /// Attach to the default main context, calling the callback for each snapshot.
    pub fn attach<F: Fn(SystemSnapshot) -> glib::ControlFlow + 'static>(
        self,
        _context: Option<&glib::MainContext>,
        callback: F,
    ) {
        let callback = std::rc::Rc::new(callback);
        let rx = std::rc::Rc::new(std::cell::RefCell::new(self.rx));

        glib::timeout_add_local(Duration::from_millis(100), move || {
            let rx = rx.borrow();
            // Drain all pending snapshots, use only the latest
            let mut latest = None;
            while let Ok(snapshot) = rx.try_recv() {
                latest = Some(snapshot);
            }
            if let Some(snapshot) = latest {
                let result = (callback)(snapshot);
                return result;
            }
            glib::ControlFlow::Continue
        });
    }
}

/// Start the background collector thread.
/// Returns a handle and a receiver for snapshots.
pub fn start_collector(
    process_interval_ms: u64,
    resource_interval_ms: u64,
    filesystem_interval_ms: u64,
    include_pseudo_fs: bool,
) -> (CollectorHandle, SnapshotReceiver) {
    let (sender, receiver) = mpsc::channel();
    let stop_flag = Arc::new(AtomicBool::new(false));
    let stop = stop_flag.clone();

    let thread = std::thread::Builder::new()
        .name("procwatch-collector".to_string())
        .spawn(move || {
            collector_loop(
                sender,
                stop,
                process_interval_ms,
                resource_interval_ms,
                filesystem_interval_ms,
                include_pseudo_fs,
            );
        })
        .expect("Failed to spawn collector thread");

    let handle = CollectorHandle {
        stop_flag,
        thread: Some(thread),
    };

    (handle, SnapshotReceiver { rx: receiver })
}

fn collector_loop(
    sender: mpsc::Sender<SystemSnapshot>,
    stop: Arc<AtomicBool>,
    process_interval_ms: u64,
    resource_interval_ms: u64,
    filesystem_interval_ms: u64,
    include_pseudo_fs: bool,
) {
    let base_interval = process_interval_ms.min(resource_interval_ms).min(filesystem_interval_ms);
    let sleep_duration = Duration::from_millis(base_interval.max(250));

    let mut prev_cpu = cpu::read_cpu_times();
    let mut prev_cpu_for_procs = prev_cpu.clone(); // separate tracker for process CPU%
    let num_cpus = prev_cpu.per_core.len();
    let mut prev_net = network::read_network_stats();
    let mut prev_disk = disk::read_disk_stats();
    let mut prev_proc_states: HashMap<i32, PrevProcessState> = HashMap::new();

    let mut last_process = Instant::now();
    let mut last_resource = Instant::now();
    let mut last_filesystem = Instant::now();

    let mut cached_processes = Vec::new();
    let mut cached_cpu = CpuUsage::default();
    let mut cached_memory = memory::read_memory_info();
    let mut cached_net_rate = NetworkRate::default();
    let mut cached_disk_rate = DiskRate::default();
    let mut cached_filesystems: Vec<FilesystemInfo> = Vec::new();

    loop {
        if stop.load(Ordering::Relaxed) {
            break;
        }

        std::thread::sleep(sleep_duration);

        if stop.load(Ordering::Relaxed) {
            break;
        }

        let now = Instant::now();

        let mut updated = false;

        // Resource update (CPU, memory, network, disk)
        if now.duration_since(last_resource) >= Duration::from_millis(resource_interval_ms) {
            // Hermes #21: the network/disk counter deltas span the
            // time since the previous RESOURCE update, not since the
            // previous collector-loop iteration (the loop may have
            // iterated for process/filesystem updates in between).
            let resource_secs = resource_interval_secs(last_resource, now);
            let curr_cpu = cpu::read_cpu_times();
            cached_cpu = cpu::calculate_usage(&prev_cpu, &curr_cpu);
            prev_cpu = curr_cpu;

            cached_memory = memory::read_memory_info();

            let curr_net = network::read_network_stats();
            cached_net_rate = network::calculate_rate(&prev_net, &curr_net, resource_secs);
            prev_net = curr_net;

            let curr_disk = disk::read_disk_stats();
            cached_disk_rate = disk::calculate_rate(&prev_disk, &curr_disk, resource_secs);
            prev_disk = curr_disk;

            last_resource = now;
            updated = true;
        }

        // Process update
        if now.duration_since(last_process) >= Duration::from_millis(process_interval_ms) {
            let curr_cpu_for_procs = cpu::read_cpu_times();
            let total_ticks_delta = curr_cpu_for_procs
                .total
                .total()
                .saturating_sub(prev_cpu_for_procs.total.total());

            let proc_elapsed = now.duration_since(last_process).as_secs_f64();
            let (procs, new_states) = process::read_processes(
                &prev_proc_states,
                total_ticks_delta,
                proc_elapsed,
                num_cpus,
            );

            cached_processes = procs;
            prev_proc_states = new_states;
            prev_cpu_for_procs = curr_cpu_for_procs;

            last_process = now;
            updated = true;
        }

        // Filesystem update
        if now.duration_since(last_filesystem) >= Duration::from_millis(filesystem_interval_ms) {
            cached_filesystems = filesystem::read_filesystems(include_pseudo_fs);
            last_filesystem = now;
            updated = true;
        }

        if updated {
            let snapshot = SystemSnapshot {
                cpu_usage: cached_cpu.clone(),
                memory: cached_memory.clone(),
                network_rate: cached_net_rate.clone(),
                disk_rate: cached_disk_rate.clone(),
                processes: cached_processes.clone(),
                filesystems: cached_filesystems.clone(),
            };

            if sender.send(snapshot).is_err() {
                break; // Receiver dropped
            }
        }
    }
}

/// Seconds between two resource-update instants — the denominator
/// for network/disk rates (Hermes #21).
fn resource_interval_secs(last_resource: Instant, now: Instant) -> f64 {
    now.duration_since(last_resource).as_secs_f64()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resource_interval_uses_resource_timestamp() {
        let now = Instant::now();
        // A resource timestamp 3 s in the past must yield ~3 s even
        // though the collector loop itself iterates far more often.
        let last_resource = now - Duration::from_millis(3000);
        let secs = resource_interval_secs(last_resource, now);
        assert!((2.9..3.1).contains(&secs), "got {}", secs);
        let last_resource = now - Duration::from_millis(250);
        let secs = resource_interval_secs(last_resource, now);
        assert!((0.2..0.35).contains(&secs), "got {}", secs);
    }
}
