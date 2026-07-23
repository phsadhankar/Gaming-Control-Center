pub mod gpu_detect;
pub mod hwmon;
pub mod nvidia;
pub mod amd;
pub mod setup;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum GpuVendor {
    #[serde(rename = "amd")]
    Amd,
    #[serde(rename = "nvidia")]
    Nvidia,
    #[serde(rename = "intel")]
    Intel,
    #[serde(rename = "unknown")]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuInfo {
    pub name: String,
    pub vendor: GpuVendor,
    pub card_path: String,
    pub hwmon_path: String,
    pub pci_id: String,
    pub driver: String,
    pub card_index: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SensorSnapshot {
    pub cpu_temp: f64,
    pub cpu_usage: f64,
    pub cpu_clock: u64,
    pub cpu_cores: u32,
    pub gpu_temp: f64,
    pub gpu_usage: f64,
    pub gpu_fan_speed: u32,
    pub gpu_fan_rpm: u32,
    pub gpu_power: f64,
    pub gpu_power_limit: f64,
    pub gpu_core_clock: u64,
    pub gpu_mem_clock: u64,
    pub gpu_mem_used: u64,
    pub gpu_mem_total: u64,
    pub ram_used: f64,
    pub ram_total: f64,
    pub ram_percentage: f64,
    pub fans: Vec<super::FanInfo>,
    pub gpu_vendor: String,
    pub gpu_name: String,
}
