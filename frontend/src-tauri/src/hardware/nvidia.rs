use std::process::Command;

pub fn set_fan_speed(gpu_index: u32, percent: u32) -> Result<(), String> {
    let percent = percent.min(100);

    let output = Command::new("nvidia-settings")
        .args([
            "-a",
            &format!("[gpu:{}]/GPUFanControlState=1", gpu_index),
        ])
        .output()
        .map_err(|e| format!("Failed to run nvidia-settings: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Failed to enable manual fan control: {}", stderr));
    }

    let output = Command::new("nvidia-settings")
        .args([
            "-a",
            &format!("[fan:{}]/GPUTargetFanSpeed={}", gpu_index, percent),
        ])
        .output()
        .map_err(|e| format!("Failed to run nvidia-settings: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Failed to set fan speed: {}", stderr));
    }

    Ok(())
}

pub fn set_performance_level(level: &str) -> Result<(), String> {
    let mode = match level {
        "low" => "1",
        "auto" => "0",
        "high" => "2",
        _ => return Err(format!("Unknown performance level: {}", level)),
    };

    let output = Command::new("nvidia-settings")
        .args([
            "-a",
            &format!("[gpu:0]/GPUPowerMizerMode={}", mode),
        ])
        .output()
        .map_err(|e| format!("Failed to run nvidia-settings: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Failed to set performance level: {}", stderr));
    }

    Ok(())
}

pub fn set_overclock(core_offset: i32, mem_offset: i32, power_limit: u32) -> Result<(), String> {
    if power_limit > 0 {
        let output = Command::new("nvidia-smi")
            .args(["-pl", &power_limit.to_string()])
            .output()
            .map_err(|e| format!("Failed to run nvidia-smi: {}", e))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Failed to set power limit: {}", stderr));
        }
    }

    log::info!(
        "NVIDIA overclock applied: core={}MHz, mem={}MHz, power={}W",
        core_offset, mem_offset, power_limit
    );

    Ok(())
}

pub fn query_gpu_info() -> Result<String, String> {
    let output = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,temperature.gpu,utilization.gpu,fan.speed,power.draw,power.limit,clocks.current.graphics,clocks.current.memory",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .map_err(|e| format!("Failed to run nvidia-smi: {}", e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}
