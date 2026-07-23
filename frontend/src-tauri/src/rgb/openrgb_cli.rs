use serde::{Deserialize, Serialize};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RgbDevice {
    pub index: u32,
    pub name: String,
    pub device_type: String,
    pub description: String,
    pub location: String,
    pub modes: Vec<String>,
    pub zones: Vec<RgbZone>,
    pub led_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RgbZone {
    pub index: u32,
    pub name: String,
    pub led_count: usize,
    pub zone_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RgbState {
    pub devices: Vec<RgbDevice>,
    pub active_colors: Vec<Vec<String>>,
    pub active_modes: Vec<String>,
}

pub fn list_devices() -> Result<String, String> {
    let output = Command::new("openrgb")
        .args(["--list-devices"])
        .output()
        .map_err(|e| format!("Failed to run openrgb: {} (is openrgb installed?)", e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        if stderr.contains("connection refused") || stderr.contains("No such file") {
            Err("OpenRGB daemon is not running. Start it with: systemctl --user start openrgb".to_string())
        } else {
            Err(format!("OpenRGB error: {}", stderr))
        }
    }
}

pub fn list_devices_structured() -> Result<Vec<RgbDevice>, String> {
    let output = Command::new("openrgb")
        .args(["--list-devices"])
        .output()
        .map_err(|e| format!("Failed to run openrgb: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    parse_device_list(&stdout)
}

fn parse_device_list(output: &str) -> Result<Vec<RgbDevice>, String> {
    let mut devices = Vec::new();
    let mut current_device: Option<RgbDevice> = None;
    let mut current_leds_line = String::new();

    for line in output.lines() {
        let trimmed = line.trim();

        if let Some(colon_pos) = trimmed.find(": ") {
            let before_colon = &trimmed[..colon_pos];
            if let Ok(index) = before_colon.trim().parse::<u32>() {
                let name = trimmed[colon_pos + 2..].trim().to_string();
                if let Some(mut dev) = current_device.take() {
                    dev.led_count = count_leds_per_zone(&current_leds_line, &dev.zones);
                    devices.push(dev);
                    current_leds_line.clear();
                }
                current_device = Some(RgbDevice {
                    index,
                    name,
                    device_type: String::new(),
                    description: String::new(),
                    location: String::new(),
                    modes: Vec::new(),
                    zones: Vec::new(),
                    led_count: 0,
                });
                continue;
            }
        }

        if current_device.is_some() {
            let dev = current_device.as_mut().unwrap();

            if let Some(val) = trimmed.strip_prefix("Type:") {
                dev.device_type = val.trim().to_string();
            } else if let Some(val) = trimmed.strip_prefix("Description:") {
                dev.description = val.trim().to_string();
            } else if let Some(val) = trimmed.strip_prefix("Location:") {
                dev.location = val.trim().to_string();
            } else if let Some(val) = trimmed.strip_prefix("Modes:") {
                dev.modes = parse_modes(val);
            } else if let Some(val) = trimmed.strip_prefix("Zones:") {
                dev.zones = parse_zones(val);
            } else if trimmed.starts_with("LEDs:") {
                current_leds_line = trimmed.strip_prefix("LEDs:").unwrap_or("").to_string();
            }
        }
    }

    if let Some(mut dev) = current_device.take() {
        dev.led_count = count_leds_per_zone(&current_leds_line, &dev.zones);
        devices.push(dev);
    }

    Ok(devices)
}

fn count_leds_per_zone(leds_line: &str, zones: &[RgbZone]) -> usize {
    if zones.is_empty() {
        return leds_line.matches("LED").count();
    }

    let mut total = 0;
    for zone in zones {
        let count = leds_line.matches(&format!("{}, LED", zone.name)).count();
        total += count;
    }
    if total > 0 { total } else { leds_line.matches("LED").count() }
}

fn parse_modes(val: &str) -> Vec<String> {
    let mut modes = Vec::new();
    let mut current = String::new();
    let mut in_quote = false;

    for ch in val.chars() {
        match ch {
            '\'' => in_quote = !in_quote,
            ' ' if !in_quote => {
                if !current.is_empty() {
                    modes.push(current.trim().to_string());
                    current.clear();
                }
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        modes.push(current.trim().to_string());
    }
    modes
}

fn parse_zones(val: &str) -> Vec<RgbZone> {
    let mut zones = Vec::new();
    let mut current_zone_name = String::new();
    let mut in_quote = false;
    let mut zone_index = 0u32;

    for ch in val.chars() {
        match ch {
            '\'' => {
                if in_quote {
                    let name = current_zone_name.trim().to_string();
                    let zone_type = if name.contains("Addressable") {
                        "addressable".to_string()
                    } else {
                        "standard".to_string()
                    };
                    zones.push(RgbZone {
                        index: zone_index,
                        name,
                        led_count: 0,
                        zone_type,
                    });
                    zone_index += 1;
                    current_zone_name.clear();
                }
                in_quote = !in_quote;
            }
            _ if in_quote => current_zone_name.push(ch),
            _ => {}
        }
    }

    zones
}

pub fn set_color(device: &str, color: &str) -> Result<String, String> {
    let color_hex = color.trim_start_matches('#');

    let output = Command::new("openrgb")
        .args([
            "--device", device,
            "--mode", "static",
            "--color", color_hex,
        ])
        .output()
        .map_err(|e| format!("Failed to run openrgb: {}", e))?;

    if output.status.success() {
        Ok(format!("Color set to {} on device {}", color, device))
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

pub fn set_zone_color(device: &str, zone: &str, color: &str) -> Result<String, String> {
    let color_hex = color.trim_start_matches('#');

    let output = Command::new("openrgb")
        .args([
            "--device", device,
            "--zone", zone,
            "--mode", "static",
            "--color", color_hex,
        ])
        .output()
        .map_err(|e| format!("Failed to run openrgb: {}", e))?;

    if output.status.success() {
        Ok(format!("Zone {} color set to {} on device {}", zone, color, device))
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

pub fn set_mode(device: &str, mode: &str) -> Result<String, String> {
    let output = Command::new("openrgb")
        .args([
            "--device", device,
            "--mode", mode,
        ])
        .output()
        .map_err(|e| format!("Failed to run openrgb: {}", e))?;

    if output.status.success() {
        Ok(format!("Mode set to {} on device {}", mode, device))
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

pub fn set_brightness(device: &str, brightness: u32) -> Result<String, String> {
    let output = Command::new("openrgb")
        .args([
            "--device", device,
            "--brightness", &brightness.to_string(),
        ])
        .output()
        .map_err(|e| format!("Failed to run openrgb: {}", e))?;

    if output.status.success() {
        Ok(format!("Brightness set to {}% on device {}", brightness, device))
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

pub fn set_speed(device: &str, speed: u32) -> Result<String, String> {
    let output = Command::new("openrgb")
        .args([
            "--device", device,
            "--speed", &speed.to_string(),
        ])
        .output()
        .map_err(|e| format!("Failed to run openrgb: {}", e))?;

    if output.status.success() {
        Ok(format!("Speed set to {}% on device {}", speed, device))
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

pub fn set_zone_size(device: &str, zone: &str, size: u32) -> Result<String, String> {
    let output = Command::new("openrgb")
        .args([
            "--device", device,
            "--zone", zone,
            "--size", &size.to_string(),
        ])
        .output()
        .map_err(|e| format!("Failed to run openrgb: {}", e))?;

    if output.status.success() {
        Ok(format!("Zone {} size set to {} on device {}", zone, size, device))
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

pub fn run_command(command: &str, args: &[String]) -> Result<String, String> {
    let cmd_args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();

    let output = Command::new("openrgb")
        .arg(command)
        .args(&cmd_args)
        .output()
        .map_err(|e| format!("Failed to run openrgb: {}", e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

pub fn load_profile(profile_path: &str) -> Result<String, String> {
    let output = Command::new("openrgb")
        .args(["--profile", profile_path])
        .output()
        .map_err(|e| format!("Failed to run openrgb: {}", e))?;

    if output.status.success() {
        Ok(format!("Profile loaded from {}", profile_path))
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

pub fn save_profile(profile_path: &str) -> Result<String, String> {
    let output = Command::new("openrgb")
        .args(["--save", profile_path])
        .output()
        .map_err(|e| format!("Failed to run openrgb: {}", e))?;

    if output.status.success() {
        Ok(format!("Profile saved to {}", profile_path))
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}
