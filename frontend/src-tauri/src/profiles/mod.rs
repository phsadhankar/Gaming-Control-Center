pub mod mangohud;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub icon: String,
    pub description: String,
    pub fan_mode: String,
    pub gpu_perf_level: String,
    pub rgb_enabled: bool,
    pub rgb_mode: String,
    pub rgb_color: String,
    pub mangohud_enabled: bool,
    pub fan_curves: Vec<FanCurve>,
    pub gpu_overclock: GpuOverclock,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FanCurve {
    pub name: String,
    pub source: String,
    pub points: Vec<FanPoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FanPoint {
    pub temp: u32,
    pub speed: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuOverclock {
    pub core_offset: i32,
    pub mem_offset: i32,
    pub power_limit: u32,
    pub voltage_offset: i32,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            name: String::new(),
            icon: "📋".to_string(),
            description: String::new(),
            fan_mode: "auto".to_string(),
            gpu_perf_level: "auto".to_string(),
            rgb_enabled: true,
            rgb_mode: "static".to_string(),
            rgb_color: "#00d4ff".to_string(),
            mangohud_enabled: true,
            fan_curves: Vec::new(),
            gpu_overclock: GpuOverclock::default(),
        }
    }
}

impl Default for GpuOverclock {
    fn default() -> Self {
        Self {
            core_offset: 0,
            mem_offset: 0,
            power_limit: 200,
            voltage_offset: 0,
        }
    }
}

pub fn get_preset_profiles() -> Vec<Profile> {
    vec![
        Profile {
            name: "Eco".to_string(),
            icon: "🌿".to_string(),
            description: "Silent operation, reduced power".to_string(),
            fan_mode: "silent".to_string(),
            gpu_perf_level: "low".to_string(),
            rgb_enabled: false,
            rgb_mode: "static".to_string(),
            rgb_color: "#22c55e".to_string(),
            mangohud_enabled: false,
            fan_curves: vec![
                FanCurve {
                    name: "CPU Fan".to_string(),
                    source: "cpu".to_string(),
                    points: vec![
                        FanPoint { temp: 30, speed: 20 },
                        FanPoint { temp: 50, speed: 30 },
                        FanPoint { temp: 70, speed: 50 },
                        FanPoint { temp: 85, speed: 70 },
                    ],
                },
            ],
            gpu_overclock: GpuOverclock {
                core_offset: -50,
                mem_offset: 0,
                power_limit: 150,
                voltage_offset: -30,
            },
        },
        Profile {
            name: "Balanced".to_string(),
            icon: "⚖️".to_string(),
            description: "Optimal power-to-noise ratio".to_string(),
            fan_mode: "auto".to_string(),
            gpu_perf_level: "auto".to_string(),
            rgb_enabled: true,
            rgb_mode: "static".to_string(),
            rgb_color: "#00d4ff".to_string(),
            mangohud_enabled: true,
            fan_curves: vec![
                FanCurve {
                    name: "CPU Fan".to_string(),
                    source: "cpu".to_string(),
                    points: vec![
                        FanPoint { temp: 30, speed: 20 },
                        FanPoint { temp: 45, speed: 35 },
                        FanPoint { temp: 60, speed: 55 },
                        FanPoint { temp: 75, speed: 80 },
                        FanPoint { temp: 85, speed: 100 },
                    ],
                },
            ],
            gpu_overclock: GpuOverclock::default(),
        },
        Profile {
            name: "Performance".to_string(),
            icon: "🔥".to_string(),
            description: "High clocks, aggressive cooling".to_string(),
            fan_mode: "aggressive".to_string(),
            gpu_perf_level: "high".to_string(),
            rgb_enabled: true,
            rgb_mode: "breathing".to_string(),
            rgb_color: "#f59e0b".to_string(),
            mangohud_enabled: true,
            fan_curves: vec![
                FanCurve {
                    name: "CPU Fan".to_string(),
                    source: "cpu".to_string(),
                    points: vec![
                        FanPoint { temp: 30, speed: 30 },
                        FanPoint { temp: 50, speed: 55 },
                        FanPoint { temp: 65, speed: 80 },
                        FanPoint { temp: 80, speed: 100 },
                    ],
                },
            ],
            gpu_overclock: GpuOverclock {
                core_offset: 100,
                mem_offset: 200,
                power_limit: 220,
                voltage_offset: 0,
            },
        },
        Profile {
            name: "Maximum".to_string(),
            icon: "⚡".to_string(),
            description: "Full power, max fans".to_string(),
            fan_mode: "max".to_string(),
            gpu_perf_level: "high".to_string(),
            rgb_enabled: true,
            rgb_mode: "rainbow".to_string(),
            rgb_color: "#a855f7".to_string(),
            mangohud_enabled: true,
            fan_curves: vec![
                FanCurve {
                    name: "CPU Fan".to_string(),
                    source: "cpu".to_string(),
                    points: vec![
                        FanPoint { temp: 25, speed: 50 },
                        FanPoint { temp: 40, speed: 70 },
                        FanPoint { temp: 55, speed: 90 },
                        FanPoint { temp: 70, speed: 100 },
                    ],
                },
            ],
            gpu_overclock: GpuOverclock {
                core_offset: 200,
                mem_offset: 500,
                power_limit: 250,
                voltage_offset: 20,
            },
        },
    ]
}
