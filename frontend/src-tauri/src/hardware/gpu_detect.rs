use super::{GpuInfo, GpuVendor};
use std::fs;
use std::path::Path;

pub fn enumerate_gpus() -> Vec<GpuInfo> {
    let mut gpus = Vec::new();
    let drm_path = Path::new("/sys/class/drm");

    if let Ok(entries) = fs::read_dir(drm_path) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();

            if !name_str.starts_with("card") || name_str.contains('-') {
                continue;
            }

            let card_path = entry.path();
            let device_path = card_path.join("device");

            if !device_path.exists() {
                continue;
            }

            let vendor = read_vendor(&device_path);
            let driver = read_driver(&device_path);
            let pci_id = read_pci_id(&device_path);
            let card_name = read_card_name(&device_path, &vendor);
            let hwmon_path = find_hwmon_for_device(&device_path);
            let card_index = extract_card_index(&name_str);

            gpus.push(GpuInfo {
                name: card_name,
                vendor,
                card_path: card_path.to_string_lossy().to_string(),
                hwmon_path,
                pci_id,
                driver,
                card_index,
            });
        }
    }

    gpus
}

fn read_vendor(device_path: &Path) -> GpuVendor {
    fs::read_to_string(device_path.join("vendor"))
        .ok()
        .and_then(|s| s.trim().to_string().into())
        .map(|v: String| match v.as_str() {
            "0x1002" => GpuVendor::Amd,
            "0x10de" => GpuVendor::Nvidia,
            "0x8086" => GpuVendor::Intel,
            _ => GpuVendor::Unknown,
        })
        .unwrap_or(GpuVendor::Unknown)
}

fn read_driver(device_path: &Path) -> String {
    let uevent = fs::read_to_string(device_path.join("uevent")).unwrap_or_default();
    for line in uevent.lines() {
        if let Some(driver) = line.strip_prefix("DRIVER=") {
            return driver.to_string();
        }
    }
    "unknown".to_string()
}

fn read_pci_id(device_path: &Path) -> String {
    let vendor = fs::read_to_string(device_path.join("vendor"))
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let device = fs::read_to_string(device_path.join("device"))
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    format!("{}:{}", vendor, device)
}

fn read_card_name(device_path: &Path, vendor: &GpuVendor) -> String {
    match vendor {
        GpuVendor::Nvidia => {
            let output = std::process::Command::new("nvidia-smi")
                .args(["--query-gpu=gpu_name", "--format=csv,noheader"])
                .output();
            if let Ok(out) = output {
                let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !name.is_empty() {
                    return name;
                }
            }
            "NVIDIA GPU".to_string()
        }
        GpuVendor::Amd => {
            let output = std::process::Command::new("lspci")
                .args(["-mm", "-s"])
                .output();
            if let Ok(out) = output {
                let stdout = String::from_utf8_lossy(&out.stdout);
                for line in stdout.lines() {
                    if line.contains("VGA") || line.contains("Display") {
                        if let Some(start) = line.rfind('"') {
                            if let Some(end) = line[start + 1..].find('"') {
                                return line[start + 1..start + 1 + end].to_string();
                            }
                        }
                    }
                }
            }

            let product = fs::read_to_string(device_path.join("product_name"))
                .unwrap_or_default();
            let product = product.trim().to_string();
            if !product.is_empty() {
                return product;
            }
            "AMD GPU".to_string()
        }
        GpuVendor::Intel => {
            let output = std::process::Command::new("lspci")
                .args(["-mm"])
                .output();
            if let Ok(out) = output {
                let stdout = String::from_utf8_lossy(&out.stdout);
                for line in stdout.lines() {
                    if (line.contains("VGA") || line.contains("Display") || line.contains("3D")
                        || line.contains("Display controller"))
                        && line.contains("Intel")
                    {
                        if let Some(start) = line.rfind('"') {
                            if let Some(end) = line[start + 1..].find('"') {
                                return line[start + 1..start + 1 + end].to_string();
                            }
                        }
                    }
                }
            }

            let uevent = fs::read_to_string(device_path.join("uevent")).unwrap_or_default();
            for line in uevent.lines() {
                if let Some(pci) = line.strip_prefix("PCI_ID=") {
                    return format!("Intel GPU ({})", pci);
                }
            }

            "Intel GPU".to_string()
        }
        GpuVendor::Unknown => "Unknown GPU".to_string(),
    }
}

fn find_hwmon_for_device(device_path: &Path) -> String {
    let drm_hwmon = device_path.join("hwmon");
    if let Ok(entries) = fs::read_dir(&drm_hwmon) {
        for entry in entries.flatten() {
            return entry.path().to_string_lossy().to_string();
        }
    }

    let card_name = device_path.file_name().unwrap_or_default().to_string_lossy();
    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        for entry in entries.flatten() {
            let name_file = entry.path().join("name");
            if let Ok(name) = fs::read_to_string(&name_file) {
                let name = name.trim();
                if (name == "amdgpu" && card_name.contains("card"))
                    || (name == "nvidia" && card_name.contains("card"))
                    || (name == "i915" && card_name.contains("card"))
                    || (name == "xe" && card_name.contains("card"))
                {
                    return entry.path().to_string_lossy().to_string();
                }
            }
        }
    }

    String::new()
}

fn extract_card_index(name: &str) -> u32 {
    name.strip_prefix("card")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}
