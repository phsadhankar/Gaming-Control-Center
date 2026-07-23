use crate::FanInfo;
use crate::hardware::SensorSnapshot;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static LAST_IDLE: AtomicU64 = AtomicU64::new(0);
static LAST_TOTAL: AtomicU64 = AtomicU64::new(0);

pub fn read_all_sensors(gpu_vendor: &str) -> SensorSnapshot {
    let cpu_temp = read_cpu_temp();
    let cpu_usage = read_cpu_usage();
    let (cpu_clock, cpu_cores) = read_cpu_info();

    let (gpu_temp, gpu_usage, gpu_fan_speed, gpu_fan_rpm, gpu_power, gpu_power_limit,
         gpu_core_clock, gpu_mem_clock, gpu_mem_used, gpu_mem_total) = read_gpu_metrics(gpu_vendor);

    let (ram_used, ram_total, ram_percentage) = read_ram_info();

    let fans = read_all_fans();

    SensorSnapshot {
        cpu_temp,
        cpu_usage,
        cpu_clock,
        cpu_cores,
        gpu_temp,
        gpu_usage,
        gpu_fan_speed,
        gpu_fan_rpm,
        gpu_power,
        gpu_power_limit,
        gpu_core_clock,
        gpu_mem_clock,
        gpu_mem_used,
        gpu_mem_total,
        ram_used,
        ram_total,
        ram_percentage,
        fans,
        gpu_vendor: gpu_vendor.to_string(),
        gpu_name: String::new(),
    }
}

fn read_cpu_temp() -> f64 {
    let pkg_temp = Path::new("/sys/class/thermal/thermal_zone2/temp");
    if pkg_temp.exists() {
        if let Ok(content) = fs::read_to_string(pkg_temp) {
            if let Ok(temp) = content.trim().parse::<f64>() {
                let temp_c = temp / 1000.0;
                if temp_c > 0.0 && temp_c < 150.0 {
                    return temp_c;
                }
            }
        }
    }

    let thermal_path = Path::new("/sys/class/thermal");
    if let Ok(entries) = fs::read_dir(thermal_path) {
        let mut best_temp = 0.0f64;
        let mut best_priority = 0u32;

        for entry in entries.flatten() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();

            if !name_str.starts_with("thermal_zone") {
                continue;
            }

            let type_file = entry.path().join("type");
            let temp_file = entry.path().join("temp");

            let zone_type = fs::read_to_string(&type_file)
                .map(|s| s.trim().to_string())
                .unwrap_or_default();

            if let Ok(content) = fs::read_to_string(&temp_file) {
                if let Ok(temp) = content.trim().parse::<f64>() {
                    let temp_c = temp / 1000.0;
                    if temp_c <= 0.0 || temp_c >= 150.0 {
                        continue;
                    }

                    let priority = match zone_type.as_str() {
                        "x86_pkg_temp" => 100,
                        "cpu-thermal" => 90,
                        _ if zone_type.starts_with("acpitz") => 10,
                        _ => 0,
                    };

                    if priority > best_priority || (priority == best_priority && temp_c > best_temp) {
                        best_temp = temp_c;
                        best_priority = priority;
                    }
                }
            }
        }

        if best_temp > 0.0 {
            return best_temp;
        }
    }

    for hwmon in fs::read_dir("/sys/class/hwmon").ok().into_iter().flatten().flatten() {
        let name_file = hwmon.path().join("name");
        if let Ok(name) = fs::read_to_string(&name_file) {
            let name = name.trim();
            if name == "k10temp" || name == "coretemp" {
                for i in 1..=5 {
                    let temp_file = hwmon.path().join(format!("temp{}_input", i));
                    if let Ok(content) = fs::read_to_string(&temp_file) {
                        if let Ok(temp) = content.trim().parse::<f64>() {
                            let temp_c = temp / 1000.0;
                            if temp_c > 0.0 && temp_c < 150.0 {
                                return temp_c;
                            }
                        }
                    }
                }
            }
        }
    }

    0.0
}

fn read_cpu_usage() -> f64 {
    let stat = fs::read_to_string("/proc/stat").unwrap_or_default();
    if let Some(line) = stat.lines().next() {
        let parts: Vec<u64> = line.split_whitespace()
            .skip(1)
            .filter_map(|s| s.parse().ok())
            .collect();

        if parts.len() >= 4 {
            let idle = parts[3];
            let total: u64 = parts.iter().sum();

            let last_idle = LAST_IDLE.swap(idle, Ordering::Relaxed);
            let last_total = LAST_TOTAL.swap(total, Ordering::Relaxed);

            let idle_diff = idle.saturating_sub(last_idle);
            let total_diff = total.saturating_sub(last_total);

            if total_diff > 0 {
                return ((total_diff - idle_diff) as f64 / total_diff as f64) * 100.0;
            }
        }
    }
    0.0
}

fn read_cpu_info() -> (u64, u32) {
    let mut clock = 0u64;
    let mut cores = 0u32;

    if let Ok(content) = fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq") {
        if let Ok(freq) = content.trim().parse::<u64>() {
            clock = freq / 1000;
        }
    }

    if let Ok(content) = fs::read_to_string("/proc/cpuinfo") {
        for line in content.lines() {
            if line.starts_with("processor") {
                cores += 1;
            }
        }
    }

    (clock, cores)
}

fn read_gpu_metrics(gpu_vendor: &str) -> (f64, f64, u32, u32, f64, f64, u64, u64, u64, u64) {
    for card in fs::read_dir("/sys/class/drm").ok().into_iter().flatten().flatten() {
        let name = card.file_name();
        let name_str = name.to_string_lossy();
        if !name_str.starts_with("card") || name_str.contains('-') {
            continue;
        }

        let device_path = card.path().join("device");
        let vendor_file = device_path.join("vendor");
        let vendor = fs::read_to_string(&vendor_file).unwrap_or_default();
        let vendor = vendor.trim().to_string();

        match vendor.as_str() {
            "0x1002" => {
                return read_amd_gpu_metrics(&device_path);
            }
            "0x10de" => {
                return read_nvidia_gpu_metrics();
            }
            "0x8086" => {
                return read_intel_gpu_metrics(&card.path(), &device_path, gpu_vendor);
            }
            _ => {}
        }
    }

    (0.0, 0.0, 0, 0, 0.0, 0.0, 0, 0, 0, 0)
}

fn read_intel_gpu_metrics(card_path: &std::path::Path, device_path: &std::path::Path, _gpu_vendor: &str) -> (f64, f64, u32, u32, f64, f64, u64, u64, u64, u64) {
    let mut temp = 0.0;
    let mut usage = 0.0;
    let mut core_clock: u64 = 0;
    let mut mem_used: u64 = 0;
    let mut mem_total: u64 = 0;

    if let Ok(content) = fs::read_to_string(card_path.join("gpu_busy_percent")) {
        usage = content.trim().parse().unwrap_or(0.0);
    }

    if let Ok(content) = fs::read_to_string(card_path.join("gt_cur_freq_mhz")) {
        core_clock = content.trim().parse().unwrap_or(0);
    }

    if let Ok(content) = fs::read_to_string(device_path.join("mem_info_vram_used")) {
        mem_used = content.trim().parse().unwrap_or(0);
    }

    if let Ok(content) = fs::read_to_string(device_path.join("mem_info_vram_total")) {
        mem_total = content.trim().parse().unwrap_or(0);
    }

    if mem_total == 0 {
        if let Ok(meminfo) = fs::read_to_string("/proc/meminfo") {
            for line in meminfo.lines() {
                if line.starts_with("MemTotal:") {
                    mem_total = line.split_whitespace().nth(1).unwrap_or("0").parse().unwrap_or(0) * 1024;
                    break;
                }
            }
        }
    }

    let hwmon_dir = device_path.join("hwmon");
    if let Ok(entries) = fs::read_dir(&hwmon_dir) {
        for entry in entries.flatten() {
            let hwmon = entry.path();
            if let Ok(content) = fs::read_to_string(hwmon.join("temp1_input")) {
                let t: f64 = content.trim().parse().unwrap_or(0.0) / 1000.0;
                if t > 0.0 && t < 150.0 {
                    temp = t;
                }
            }
            break;
        }
    }

    if temp == 0.0 {
        temp = read_cpu_temp();
    }

    (temp, usage, 0, 0, 0.0, 0.0, core_clock, 0, mem_used, mem_total)
}

fn read_amd_gpu_metrics(device_path: &std::path::Path) -> (f64, f64, u32, u32, f64, f64, u64, u64, u64, u64) {
    let mut temp = 0.0;
    let mut usage = 0.0;
    let mut fan_speed = 0u32;
    let mut fan_rpm = 0u32;
    let power = 0.0;
    let mut power_limit = 0.0;

    if let Ok(content) = fs::read_to_string(device_path.join("gpu_busy_percent")) {
        usage = content.trim().parse().unwrap_or(0.0);
    }

    let hwmon_dir = device_path.join("hwmon");
    if let Ok(entries) = fs::read_dir(&hwmon_dir) {
        for entry in entries.flatten() {
            let hwmon = entry.path();

            if let Ok(content) = fs::read_to_string(hwmon.join("temp1_input")) {
                temp = content.trim().parse::<f64>().unwrap_or(0.0) / 1000.0;
            }
            if let Ok(content) = fs::read_to_string(hwmon.join("fan1_input")) {
                fan_rpm = content.trim().parse().unwrap_or(0);
                fan_speed = (fan_rpm as f64 / 3000.0 * 100.0).min(100.0) as u32;
            }
            if let Ok(content) = fs::read_to_string(hwmon.join("power1_cap")) {
                power_limit = content.trim().parse::<f64>().unwrap_or(0.0) / 1_000_000.0;
            }
            break;
        }
    }

    let mut mem_used = 0u64;
    let mem_total = 12000u64;
    if let Ok(content) = fs::read_to_string(device_path.join("mem_info_vram_used")) {
        mem_used = content.trim().parse().unwrap_or(0);
    }

    (temp, usage, fan_speed, fan_rpm, power, power_limit, 0, 0, mem_used, mem_total)
}

fn read_nvidia_gpu_metrics() -> (f64, f64, u32, u32, f64, f64, u64, u64, u64, u64) {
    let output = std::process::Command::new("nvidia-smi")
        .args([
            "--query-gpu=temperature.gpu,utilization.gpu,fan.speed,power.draw,power.limit,clocks.current.graphics,clocks.current.memory,memory.used,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .output();

    if let Ok(out) = output {
        let stdout = String::from_utf8_lossy(&out.stdout);
        if let Some(line) = stdout.lines().next() {
            let parts: Vec<&str> = line.split(", ").map(|s| s.trim()).collect();
            if parts.len() >= 9 {
                let temp = parts[0].parse().unwrap_or(0.0);
                let usage = parts[1].parse().unwrap_or(0.0);
                let fan_speed = parts[2].parse().unwrap_or(0);
                let power = parts[3].parse().unwrap_or(0.0);
                let power_limit = parts[4].parse().unwrap_or(0.0);
                let core_clock = parts[5].parse().unwrap_or(0);
                let mem_clock = parts[6].parse().unwrap_or(0);
                let mem_used = parts[7].parse().unwrap_or(0.0) as u64;
                let mem_total = parts[8].parse().unwrap_or(0.0) as u64;

                return (temp, usage, fan_speed, 0, power, power_limit,
                        core_clock, mem_clock, mem_used, mem_total);
            }
        }
    }

    (0.0, 0.0, 0, 0, 0.0, 0.0, 0, 0, 0, 0)
}

fn read_ram_info() -> (f64, f64, f64) {
    let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let mut total = 0u64;
    let mut available = 0u64;

    for line in meminfo.lines() {
        if line.starts_with("MemTotal:") {
            total = line.split_whitespace().nth(1).unwrap_or("0").parse().unwrap_or(0);
        } else if line.starts_with("MemAvailable:") {
            available = line.split_whitespace().nth(1).unwrap_or("0").parse().unwrap_or(0);
        }
    }

    let total_gb = total as f64 / 1048576.0;
    let used_gb = (total - available) as f64 / 1048576.0;
    let percentage = if total > 0 { (used_gb / total_gb) * 100.0 } else { 0.0 };

    (used_gb, total_gb, percentage)
}

pub fn read_all_fans() -> Vec<FanInfo> {
    let mut fans = Vec::new();

    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        for entry in entries.flatten() {
            let hwmon_path = entry.path();
            let name_file = hwmon_path.join("name");
            let chip_name = fs::read_to_string(&name_file)
                .map(|s| s.trim().to_string())
                .unwrap_or_default();

            for channel in 1..=8 {
                let fan_file = hwmon_path.join(format!("fan{}_input", channel));
                if !fan_file.exists() {
                    continue;
                }

                let rpm = fs::read_to_string(&fan_file)
                    .ok()
                    .and_then(|s| s.trim().parse().ok())
                    .unwrap_or(0);

                let pwm_file = hwmon_path.join(format!("pwm{}", channel));
                let pwm = if pwm_file.exists() {
                    fs::read_to_string(&pwm_file)
                        .ok()
                        .and_then(|s| s.trim().parse().ok())
                        .unwrap_or(0)
                } else {
                    0
                };

                let enable_file = hwmon_path.join(format!("pwm{}_enable", channel));
                let enable = if enable_file.exists() {
                    fs::read_to_string(&enable_file)
                        .ok()
                        .and_then(|s| s.trim().parse().ok())
                        .unwrap_or(2)
                } else {
                    2
                };

                let label = hwmon_path.join(format!("fan{}_label", channel));
                let label = fs::read_to_string(&label)
                    .map(|s| s.trim().to_string())
                    .unwrap_or_else(|_| format!("{} Fan {}", chip_name, channel));

                fans.push(FanInfo {
                    name: label,
                    hwmon_path: hwmon_path.to_string_lossy().to_string(),
                    channel,
                    rpm,
                    pwm,
                    enable,
                });
            }
        }
    }

    fans
}

pub fn read_temp_from_hwmon(hwmon_path: &str, channel: u32) -> f64 {
    let temp_file = format!("{}/temp{}_input", hwmon_path, channel);
    fs::read_to_string(&temp_file)
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .map(|v: f64| v / 1000.0)
        .unwrap_or(0.0)
}
