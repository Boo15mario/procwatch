use std::fs;

#[derive(Clone, Debug)]
pub struct SystemInfo {
    pub hostname: String,
    pub os_name: String,
    pub os_version: String,
    pub kernel_version: String,
    pub cpu_model: String,
    pub cpu_cores: usize,
    pub total_ram: u64,
    pub gpu_info: Vec<String>,
    pub total_disk: u64,
}

impl SystemInfo {
    pub fn collect() -> Self {
        SystemInfo {
            hostname: Self::read_hostname(),
            os_name: Self::read_os_field("NAME"),
            os_version: Self::read_os_field("VERSION"),
            kernel_version: Self::read_kernel_version(),
            cpu_model: Self::read_cpu_model(),
            cpu_cores: Self::read_cpu_cores(),
            total_ram: Self::read_total_ram(),
            gpu_info: Self::read_gpu_info(),
            total_disk: 0, // Filled in by filesystem collector
        }
    }

    fn read_hostname() -> String {
        fs::read_to_string("/etc/hostname")
            .unwrap_or_default()
            .trim()
            .to_string()
    }

    fn read_os_field(field: &str) -> String {
        let content = fs::read_to_string("/etc/os-release").unwrap_or_default();
        for line in content.lines() {
            if let Some(value) = line.strip_prefix(&format!("{}=", field)) {
                return value.trim_matches('"').to_string();
            }
        }
        "Unknown".to_string()
    }

    fn read_kernel_version() -> String {
        let content = fs::read_to_string("/proc/version").unwrap_or_default();
        // "Linux version X.Y.Z ..."
        content
            .split_whitespace()
            .nth(2)
            .unwrap_or("Unknown")
            .to_string()
    }

    fn read_cpu_model() -> String {
        let content = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        for line in content.lines() {
            if line.starts_with("model name") {
                if let Some(val) = line.split(':').nth(1) {
                    return val.trim().to_string();
                }
            }
        }
        "Unknown CPU".to_string()
    }

    fn read_cpu_cores() -> usize {
        let content = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        content
            .lines()
            .filter(|l| l.starts_with("processor"))
            .count()
    }

    fn read_total_ram() -> u64 {
        let content = fs::read_to_string("/proc/meminfo").unwrap_or_default();
        for line in content.lines() {
            if let Some(rest) = line.strip_prefix("MemTotal:") {
                let parts: Vec<&str> = rest.trim().split_whitespace().collect();
                if let Some(kb_str) = parts.first() {
                    if let Ok(kb) = kb_str.parse::<u64>() {
                        return kb * 1024; // Convert kB to bytes
                    }
                }
            }
        }
        0
    }

    fn read_gpu_info() -> Vec<String> {
        let mut gpus = Vec::new();
        let drm_path = std::path::Path::new("/sys/class/drm");
        if let Ok(entries) = fs::read_dir(drm_path) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with("card") && !name.contains('-') {
                    let device_path = entry.path().join("device");
                    // Try to read vendor/device from sysfs
                    let vendor = fs::read_to_string(device_path.join("vendor"))
                        .unwrap_or_default()
                        .trim()
                        .to_string();
                    let device = fs::read_to_string(device_path.join("device"))
                        .unwrap_or_default()
                        .trim()
                        .to_string();

                    // Try DRM driver name
                    let driver = device_path
                        .join("driver")
                        .read_link()
                        .ok()
                        .and_then(|p| {
                            p.file_name()
                                .map(|n| n.to_string_lossy().to_string())
                        })
                        .unwrap_or_default();

                    if !vendor.is_empty() || !driver.is_empty() {
                        let gpu_name = Self::gpu_name_from_ids(&vendor, &device, &driver);
                        gpus.push(gpu_name);
                    }
                }
            }
        }
        if gpus.is_empty() {
            gpus.push("No GPU detected".to_string());
        }
        gpus
    }

    fn gpu_name_from_ids(vendor: &str, _device: &str, driver: &str) -> String {
        let vendor_name = match vendor {
            "0x8086" => "Intel",
            "0x1002" => "AMD",
            "0x10de" => "NVIDIA",
            _ => vendor,
        };
        if driver.is_empty() {
            vendor_name.to_string()
        } else {
            format!("{} ({})", vendor_name, driver)
        }
    }
}
