use std::fs;
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::path::Path;

const LACT_SOCKET: &str = "/run/lactd.sock";

pub fn set_performance_level(card_path: &str, level: &str) -> Result<(), String> {
    let device_path = Path::new(card_path).join("device");
    let perf_file = device_path.join("power_dpm_force_performance_level");

    let valid_levels = ["auto", "low", "high", "manual", "profile_standard", "profile_peak"];
    if !valid_levels.contains(&level) {
        return Err(format!("Invalid performance level: {}", level));
    }

    fs::write(&perf_file, level)
        .map_err(|e| format!("Failed to write performance level: {} (try running as root or using LACT daemon)", e))
}

pub fn set_power_cap(card_path: &str, watts: u32) -> Result<(), String> {
    let device_path = Path::new(card_path).join("device");
    let hwmon_dir = device_path.join("hwmon");

    if let Ok(entries) = fs::read_dir(&hwmon_dir) {
        for entry in entries.flatten() {
            let cap_file = entry.path().join("power1_cap_max");
            if cap_file.exists() {
                let max = fs::read_to_string(&cap_file)
                    .ok()
                    .and_then(|s| s.trim().parse::<u32>().ok())
                    .unwrap_or(0);

                let target = watts * 1_000_000;
                if target > max {
                    return Err(format!("Power cap {}W exceeds maximum {}W", watts, max / 1_000_000));
                }

                let cap_file = entry.path().join("power1_cap");
                fs::write(&cap_file, target.to_string())
                    .map_err(|e| format!("Failed to write power cap: {}", e))?;
                return Ok(());
            }
        }
    }

    Err("Could not find power cap file".to_string())
}

pub fn send_lact_command(command: &str, args: &serde_json::Value) -> Result<serde_json::Value, String> {
    let mut stream = UnixStream::connect(LACT_SOCKET)
        .map_err(|e| format!("Failed to connect to LACT daemon: {} (is lactd running?)", e))?;

    let request = serde_json::json!({
        "command": command,
        "args": args
    });

    let request_str = serde_json::to_string(&request)
        .map_err(|e| format!("Failed to serialize request: {}", e))?;

    stream.write_all(request_str.as_bytes())
        .map_err(|e| format!("Failed to send request: {}", e))?;
    stream.write_all(b"\n")
        .map_err(|e| format!("Failed to send newline: {}", e))?;

    use std::io::Read;
    let mut response = String::new();
    stream.read_to_string(&mut response)
        .map_err(|e| format!("Failed to read response: {}", e))?;

    let response: serde_json::Value = serde_json::from_str(&response)
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    Ok(response)
}

pub fn get_gpu_config(gpu_id: &str) -> Result<serde_json::Value, String> {
    send_lact_command("get_gpu_config", &serde_json::json!({"id": gpu_id}))
}

pub fn set_gpu_config(gpu_id: &str, config: serde_json::Value) -> Result<serde_json::Value, String> {
    let result = send_lact_command("set_gpu_config", &serde_json::json!({
        "id": gpu_id,
        "config": config
    }))?;

    if let Some(status) = result.get("status") {
        if status == "ok" {
            std::thread::sleep(std::time::Duration::from_millis(1000));
            let _ = send_lact_command("confirm_pending_config", &serde_json::json!({
                "command": "confirm"
            }));
        }
    }

    Ok(result)
}
