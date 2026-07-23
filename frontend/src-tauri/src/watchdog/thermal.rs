use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

const GPU_CRITICAL_TEMP: f64 = 85.0;
const CPU_CRITICAL_TEMP: f64 = 90.0;

static WATCHDOG_RUNNING: AtomicBool = AtomicBool::new(false);

pub fn start_watchdog(
    interval_ms: u64,
    on_critical: impl Fn(String) + Send + 'static,
) -> Arc<AtomicBool> {
    let running = Arc::new(AtomicBool::new(true));
    let running_clone = running.clone();

    std::thread::spawn(move || {
        WATCHDOG_RUNNING.store(true, Ordering::Relaxed);

        while running_clone.load(Ordering::Relaxed) {
            let snapshot = crate::hardware::hwmon::read_all_sensors("Unknown");

            if snapshot.cpu_temp >= CPU_CRITICAL_TEMP {
                log::warn!(
                    "CRITICAL: CPU temperature {}°C exceeds limit {}°C",
                    snapshot.cpu_temp, CPU_CRITICAL_TEMP
                );
                force_all_fans_max();
                on_critical(format!(
                    "CRITICAL: CPU at {:.0}°C - Fans forced to 100%",
                    snapshot.cpu_temp
                ));
            }

            if snapshot.gpu_temp >= GPU_CRITICAL_TEMP {
                log::warn!(
                    "CRITICAL: GPU temperature {}°C exceeds limit {}°C",
                    snapshot.gpu_temp, GPU_CRITICAL_TEMP
                );
                force_all_fans_max();
                on_critical(format!(
                    "CRITICAL: GPU at {:.0}°C - Fans forced to 100%",
                    snapshot.gpu_temp
                ));
            }

            std::thread::sleep(Duration::from_millis(interval_ms));
        }

        WATCHDOG_RUNNING.store(false, Ordering::Relaxed);
    });

    running
}

pub fn stop_watchdog(running: &Arc<AtomicBool>) {
    running.store(false, Ordering::Relaxed);
}

pub fn is_running() -> bool {
    WATCHDOG_RUNNING.load(Ordering::Relaxed)
}

fn force_all_fans_max() {
    let fans = crate::hardware::hwmon::read_all_fans();
    for fan in fans {
        let _ = crate::fans::control::write_pwm(&fan.hwmon_path, fan.channel, 255);
        let _ = crate::fans::control::set_pwm_enable(&fan.hwmon_path, fan.channel, 1);
    }
}
