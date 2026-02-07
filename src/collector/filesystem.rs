use std::ffi::CString;
use std::fs;

#[derive(Clone, Debug)]
pub struct FilesystemInfo {
    pub device: String,
    pub mount_point: String,
    pub fs_type: String,
    pub subvolume: String,
    pub total: u64,
    pub free: u64,
    pub available: u64,
    pub used: u64,
    pub used_percent: f64,
}

/// Filesystem types considered as pseudo/virtual.
const PSEUDO_FS_TYPES: &[&str] = &[
    "sysfs",
    "proc",
    "devtmpfs",
    "devpts",
    "tmpfs",
    "securityfs",
    "cgroup",
    "cgroup2",
    "pstore",
    "debugfs",
    "hugetlbfs",
    "mqueue",
    "configfs",
    "fusectl",
    "binfmt_misc",
    "autofs",
    "efivarfs",
    "tracefs",
    "bpf",
    "ramfs",
    "rpc_pipefs",
    "nfsd",
    "fuse.gvfsd-fuse",
    "fuse.portal",
    "overlay",
    "nsfs",
];

pub fn is_pseudo_fs(fs_type: &str) -> bool {
    PSEUDO_FS_TYPES.contains(&fs_type)
}

/// Read mounted filesystems.
pub fn read_filesystems(include_pseudo: bool) -> Vec<FilesystemInfo> {
    let content = fs::read_to_string("/proc/mounts").unwrap_or_default();
    let mut filesystems = Vec::new();

    for line in content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 4 {
            continue;
        }

        let device = parts[0].to_string();
        let mount_point = parts[1].replace("\\040", " ");
        let fs_type = parts[2].to_string();
        let mount_opts = parts[3];

        if !include_pseudo && is_pseudo_fs(&fs_type) {
            continue;
        }

        // Parse btrfs subvolume from mount options
        let subvolume = mount_opts
            .split(',')
            .find_map(|opt| opt.strip_prefix("subvol="))
            .unwrap_or("")
            .to_string();

        // Get space info via statvfs
        if let Some(stat) = statvfs_info(&mount_point) {
            let total = stat.0;
            let free = stat.1;
            let available = stat.2;
            let used = total.saturating_sub(free);
            let used_percent = if total > 0 {
                (used as f64 / total as f64) * 100.0
            } else {
                0.0
            };

            filesystems.push(FilesystemInfo {
                device,
                mount_point,
                fs_type,
                subvolume,
                total,
                free,
                available,
                used,
                used_percent,
            });
        }
    }

    filesystems
}

/// Call statvfs on a path. Returns (total, free, available) in bytes.
fn statvfs_info(path: &str) -> Option<(u64, u64, u64)> {
    let c_path = CString::new(path).ok()?;
    match nix::sys::statvfs::statvfs(c_path.as_c_str()) {
        Ok(stat) => {
            let block_size = stat.block_size() as u64;
            let total = stat.blocks() as u64 * block_size;
            let free = stat.blocks_free() as u64 * block_size;
            let available = stat.blocks_available() as u64 * block_size;
            Some((total, free, available))
        }
        Err(_) => None,
    }
}
