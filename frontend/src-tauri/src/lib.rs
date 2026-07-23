use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::Manager;

pub mod hardware;
pub mod rgb;
pub mod fans;
pub mod watchdog;
pub mod profiles;

use hardware::SensorSnapshot;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FanInfo {
    pub name: String,
    pub hwmon_path: String,
    pub channel: u32,
    pub rpm: u32,
    pub pwm: u8,
    pub enable: u32,
}

#[derive(Default)]
pub struct AppState {
    pub gpus: Mutex<Vec<hardware::GpuInfo>>,
    pub sensor_data: Mutex<hardware::SensorSnapshot>,
}

#[tauri::command]
fn get_system_sensors(state: tauri::State<AppState>) -> SensorSnapshot {
    let data = state.sensor_data.lock().unwrap();
    data.clone()
}

#[tauri::command]
fn get_detected_gpus(state: tauri::State<AppState>) -> Vec<hardware::GpuInfo> {
    let gpus = state.gpus.lock().unwrap();
    gpus.clone()
}

#[tauri::command]
fn set_fan_mode(hwmon_path: String, channel: u32, mode: u32) -> Result<(), String> {
    fans::control::set_pwm_enable(&hwmon_path, channel, mode)
}

#[tauri::command]
fn set_fan_speed(hwmon_path: String, channel: u32, value: u8) -> Result<(), String> {
    fans::control::write_pwm(&hwmon_path, channel, value)
}

#[tauri::command]
fn set_nvidia_fan_speed(gpu_index: u32, percent: u32) -> Result<(), String> {
    hardware::nvidia::set_fan_speed(gpu_index, percent)
}

#[tauri::command]
fn set_nvidia_performance_level(level: String) -> Result<(), String> {
    hardware::nvidia::set_performance_level(&level)
}

#[tauri::command]
fn set_nvidia_overclock(core_offset: i32, mem_offset: i32, power_limit: u32) -> Result<(), String> {
    hardware::nvidia::set_overclock(core_offset, mem_offset, power_limit)
}

#[tauri::command]
fn set_amd_performance_level(card_path: String, level: String) -> Result<(), String> {
    hardware::amd::set_performance_level(&card_path, &level)
}

#[tauri::command]
fn set_amd_power_cap(card_path: String, watts: u32) -> Result<(), String> {
    hardware::amd::set_power_cap(&card_path, watts)
}

#[tauri::command]
fn send_lact_command(command: String, args: serde_json::Value) -> Result<serde_json::Value, String> {
    hardware::amd::send_lact_command(&command, &args)
}

#[tauri::command]
fn send_openrgb_command(command: String, args: Vec<String>) -> Result<String, String> {
    rgb::openrgb_cli::run_command(&command, &args)
}

#[tauri::command]
fn openrgb_list_devices() -> Result<String, String> {
    rgb::openrgb_cli::list_devices()
}

#[tauri::command]
fn openrgb_list_devices_structured() -> Result<Vec<rgb::openrgb_cli::RgbDevice>, String> {
    rgb::openrgb_cli::list_devices_structured()
}

#[tauri::command]
fn openrgb_set_color(device: String, color: String) -> Result<String, String> {
    rgb::openrgb_cli::set_color(&device, &color)
}

#[tauri::command]
fn openrgb_set_zone_color(device: String, zone: String, color: String) -> Result<String, String> {
    rgb::openrgb_cli::set_zone_color(&device, &zone, &color)
}

#[tauri::command]
fn openrgb_set_mode(device: String, mode: String) -> Result<String, String> {
    rgb::openrgb_cli::set_mode(&device, &mode)
}

#[tauri::command]
fn openrgb_set_brightness(device: String, brightness: u32) -> Result<String, String> {
    rgb::openrgb_cli::set_brightness(&device, brightness)
}

#[tauri::command]
fn openrgb_set_speed(device: String, speed: u32) -> Result<String, String> {
    rgb::openrgb_cli::set_speed(&device, speed)
}

#[tauri::command]
fn openrgb_set_zone_size(device: String, zone: String, size: u32) -> Result<String, String> {
    rgb::openrgb_cli::set_zone_size(&device, &zone, size)
}

#[tauri::command]
fn read_mangohud_config() -> Result<String, String> {
    profiles::mangohud::read_config()
}

#[tauri::command]
fn write_mangohud_config(content: String) -> Result<(), String> {
    profiles::mangohud::write_config(&content)
}

#[tauri::command]
fn read_fancontrol_config() -> Result<String, String> {
    fans::config_gen::read_fancontrol_config()
}

#[tauri::command]
fn write_fancontrol_config(content: String) -> Result<(), String> {
    fans::config_gen::write_fancontrol_config(&content)
}

#[tauri::command]
fn generate_fancontrol_config(
    curves: Vec<profiles::FanCurve>,
    interval: u32,
) -> Result<String, String> {
    fans::config_gen::generate_config(&curves, interval)
}

#[tauri::command]
fn install_package(package: String) -> Result<String, String> {
    hardware::setup::install_package(&package)
}

#[tauri::command]
fn launch_mangohud_test() -> Result<(), String> {
    profiles::mangohud::launch_test_overlay()
}

#[tauri::command]
fn check_system_setup() -> SetupStatus {
    SetupStatus {
        hwmon_group: hardware::setup::check_hwmon_group(),
        video_group: hardware::setup::check_video_group(),
        openrgb_installed: hardware::setup::check_command("openrgb"),
        lact_installed: hardware::setup::check_command("lact"),
        nvidia_smi_installed: hardware::setup::check_command("nvidia-smi"),
        sensors_installed: hardware::setup::check_command("sensors"),
        mangohud_installed: hardware::setup::check_command("mangohud"),
        openrgb_daemon_running: hardware::setup::check_user_service("openrgb"),
        lact_daemon_running: hardware::setup::check_system_service("lactd"),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupStatus {
    pub hwmon_group: bool,
    pub video_group: bool,
    pub openrgb_installed: bool,
    pub lact_installed: bool,
    pub nvidia_smi_installed: bool,
    pub sensors_installed: bool,
    pub mangohud_installed: bool,
    pub openrgb_daemon_running: bool,
    pub lact_daemon_running: bool,
}

pub fn run() {
    let state = AppState::default();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_log::Builder::default().build())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_system_sensors,
            get_detected_gpus,
            set_fan_mode,
            set_fan_speed,
            set_nvidia_fan_speed,
            set_nvidia_performance_level,
            set_nvidia_overclock,
            set_amd_performance_level,
            set_amd_power_cap,
            send_lact_command,
            send_openrgb_command,
            openrgb_list_devices,
            openrgb_list_devices_structured,
            openrgb_set_color,
            openrgb_set_zone_color,
            openrgb_set_mode,
            openrgb_set_brightness,
            openrgb_set_speed,
            openrgb_set_zone_size,
            read_mangohud_config,
            write_mangohud_config,
            read_fancontrol_config,
            write_fancontrol_config,
            generate_fancontrol_config,
            check_system_setup,
            install_package,
            launch_mangohud_test,
        ])
        .setup(|app| {
            let handle = app.handle().clone();

            std::thread::spawn(move || {
                let gpus = hardware::gpu_detect::enumerate_gpus();
                log::info!("Detected {} GPUs", gpus.len());
                for gpu in &gpus {
                    log::info!("  GPU: {} ({:?})", gpu.name, gpu.vendor);
                }

                {
                    let state = handle.state::<AppState>();
                    let mut gpu_list = state.gpus.lock().unwrap();
                    *gpu_list = gpus;
                }

                loop {
                    let (vendor_str, name_str) = {
                        let state = handle.state::<AppState>();
                        let gpu_list = state.gpus.lock().unwrap();
                        if let Some(gpu) = gpu_list.first() {
                            let v = match gpu.vendor {
                                hardware::GpuVendor::Amd => "AMD".to_string(),
                                hardware::GpuVendor::Nvidia => "NVIDIA".to_string(),
                                hardware::GpuVendor::Intel => "Intel".to_string(),
                                hardware::GpuVendor::Unknown => "Unknown".to_string(),
                            };
                            (v, gpu.name.clone())
                        } else {
                            ("None".to_string(), "No GPU detected".to_string())
                        }
                    };
                    let mut snapshot = hardware::hwmon::read_all_sensors(&vendor_str);
                    snapshot.gpu_vendor = vendor_str;
                    snapshot.gpu_name = name_str;
                    {
                        let state = handle.state::<AppState>();
                        let mut data = state.sensor_data.lock().unwrap();
                        *data = snapshot;
                    }

                    std::thread::sleep(std::time::Duration::from_millis(1000));
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
