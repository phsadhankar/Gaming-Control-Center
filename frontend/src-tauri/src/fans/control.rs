use std::fs;

pub fn write_pwm(hwmon_path: &str, channel: u32, value: u8) -> Result<(), String> {
    let pwm_file = format!("{}/pwm{}", hwmon_path, channel);
    fs::write(&pwm_file, value.to_string())
        .map_err(|e| format!("Failed to write PWM to {}: {}", pwm_file, e))
}

pub fn set_pwm_enable(hwmon_path: &str, channel: u32, mode: u32) -> Result<(), String> {
    let enable_file = format!("{}/pwm{}_enable", hwmon_path, channel);
    fs::write(&enable_file, mode.to_string())
        .map_err(|e| format!("Failed to write PWM enable to {}: {}", enable_file, e))
}

pub fn read_pwm(hwmon_path: &str, channel: u32) -> u8 {
    let pwm_file = format!("{}/pwm{}", hwmon_path, channel);
    fs::read_to_string(&pwm_file)
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}

pub fn read_fan_rpm(hwmon_path: &str, channel: u32) -> u32 {
    let fan_file = format!("{}/fan{}_input", hwmon_path, channel);
    fs::read_to_string(&fan_file)
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}

pub fn pwm_to_percent(pwm: u8) -> u32 {
    (pwm as u32 * 100 / 255).min(100)
}

pub fn percent_to_pwm(percent: u32) -> u8 {
    (percent.min(100) * 255 / 100) as u8
}
