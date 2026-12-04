use gtk4::prelude::*;
use gtk4::glib;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct PerfData {
    cpu_pct: f64,
    ram_used_gb: f64,
    ram_total_gb: f64,
    ram_pct: f64,
    cpu_temp: Option<f64>,
    gpu_pct: Option<f64>,
    gpu_temp: Option<f64>,
    gpu_name: String,
}

pub struct PerfWidget {
    pub container: gtk4::Box,
}

impl PerfWidget {
    pub fn new() -> Self {
        let container = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        container.add_css_class("perf-widget");

        let cpu_label = gtk4::Label::new(Some("CPU ---%"));
        cpu_label.add_css_class("perf-label");
        cpu_label.add_css_class("perf-cpu");
        cpu_label.set_tooltip_text(Some("CPU usage"));
        container.append(&cpu_label);

        let ram_label = gtk4::Label::new(Some("RAM ---%"));
        ram_label.add_css_class("perf-label");
        ram_label.add_css_class("perf-ram");
        ram_label.set_tooltip_text(Some("RAM usage"));
        container.append(&ram_label);

        let gpu_label = gtk4::Label::new(Some("GPU"));
        gpu_label.add_css_class("perf-label");
        gpu_label.add_css_class("perf-gpu");
        gpu_label.set_visible(false);
        container.append(&gpu_label);

        let temp_label = gtk4::Label::new(None);
        temp_label.add_css_class("perf-label");
        temp_label.add_css_class("perf-temp");
        temp_label.set_visible(false);
        container.append(&temp_label);

        let shared = Arc::new(Mutex::new(PerfData::default()));
        let (tx, rx) = glib::MainContext::channel(glib::Priority::DEFAULT);

        std::thread::spawn({
            let shared = shared.clone();
            let tx = tx.clone();
            move || perf_poller(shared, tx)
        });

        {
            let cpu_label = cpu_label.clone();
            let ram_label = ram_label.clone();
            let gpu_label = gpu_label.clone();
            let temp_label = temp_label.clone();

            rx.attach(None, move |data: PerfData| {
                cpu_label.set_text(&format!("CPU {}%", data.cpu_pct as u32));
                cpu_label.set_tooltip_text(Some(&format!(
                    "CPU: {}%{}",
                    data.cpu_pct as u32,
                    data.cpu_temp
                        .map(|t| format!(" · {:.0}°C", t))
                        .unwrap_or_default()
                )));

                ram_label.set_text(&format!("RAM {}%", data.ram_pct as u32));
                ram_label.set_tooltip_text(Some(&format!(
                    "RAM: {:.1} / {:.1} GB",
                    data.ram_used_gb, data.ram_total_gb
                )));

                if let Some(gpu_pct) = data.gpu_pct {
                    gpu_label.set_visible(true);
                    gpu_label.set_text(&format!("GPU {}%", gpu_pct as u32));
                    gpu_label.set_tooltip_text(Some(&format!(
                        "{}: {}%{}",
                        if data.gpu_name.is_empty() { "GPU" } else { &data.gpu_name },
                        gpu_pct as u32,
                        data.gpu_temp
                            .map(|t| format!(" · {:.0}°C", t))
                            .unwrap_or_default()
                    )));
                }

                if let Some(cpu_temp) = data.cpu_temp {
                    temp_label.set_visible(true);
                    temp_label.set_text(&format!("{:.0}°C", cpu_temp));

                    if cpu_temp > 85.0 {
                        temp_label.add_css_class("perf-hot");
                    } else {
                        temp_label.remove_css_class("perf-hot");
                    }
                }

                glib::ControlFlow::Continue
            });
        }

        Self { container }
    }
}

fn perf_poller(shared: Arc<Mutex<PerfData>>, tx: glib::Sender<PerfData>) {
    let mut prev_idle: u64 = 0;
    let mut prev_total: u64 = 0;

    loop {
        let (cpu_pct, idle, total) = read_cpu_usage(prev_idle, prev_total);
        prev_idle = idle;
        prev_total = total;

        let (ram_used_gb, ram_total_gb, ram_pct) = read_ram();
        let cpu_temp = read_cpu_temp();
        let (gpu_pct, gpu_temp, gpu_name) = read_gpu();

        let data = PerfData {
            cpu_pct,
            ram_used_gb,
            ram_total_gb,
            ram_pct,
            cpu_temp,
            gpu_pct,
            gpu_temp,
            gpu_name,
        };

        {
            let mut lock = shared.lock().unwrap();
            *lock = data.clone();
        }
        let _ = tx.send(data);

        std::thread::sleep(std::time::Duration::from_secs(2));
    }
}

fn read_cpu_usage(prev_idle: u64, prev_total: u64) -> (f64, u64, u64) {
    let stat = match std::fs::read_to_string("/proc/stat") {
        Ok(s) => s,
        Err(_) => return (0.0, prev_idle, prev_total),
    };

    let first_line = match stat.lines().next() {
        Some(l) => l,
        None => return (0.0, prev_idle, prev_total),
    };

    let vals: Vec<u64> = first_line
        .split_whitespace()
        .skip(1)
        .filter_map(|v| v.parse().ok())
        .collect();

    if vals.len() < 4 {
        return (0.0, prev_idle, prev_total);
    }

    let idle = vals[3] + vals.get(4).copied().unwrap_or(0);
    let total: u64 = vals.iter().sum();

    if prev_total == 0 {
        return (0.0, idle, total);
    }

    let diff_idle = idle.saturating_sub(prev_idle) as f64;
    let diff_total = total.saturating_sub(prev_total) as f64;

    let pct = if diff_total > 0.0 {
        ((diff_total - diff_idle) / diff_total * 100.0).round()
    } else {
        0.0
    };

    (pct, idle, total)
}

fn read_ram() -> (f64, f64, f64) {
    let meminfo = match std::fs::read_to_string("/proc/meminfo") {
        Ok(s) => s,
        Err(_) => return (0.0, 0.0, 0.0),
    };

    let mut total_kb: u64 = 0;
    let mut available_kb: u64 = 0;

    for line in meminfo.lines() {
        if line.starts_with("MemTotal:") {
            total_kb = parse_meminfo_value(line);
        } else if line.starts_with("MemAvailable:") {
            available_kb = parse_meminfo_value(line);
        }
    }

    if total_kb == 0 {
        return (0.0, 0.0, 0.0);
    }

    let used_kb = total_kb.saturating_sub(available_kb);
    let total_gb = total_kb as f64 / 1_048_576.0;
    let used_gb = used_kb as f64 / 1_048_576.0;
    let pct = (used_kb as f64 / total_kb as f64 * 100.0).round();

    (used_gb, total_gb, pct)
}

fn parse_meminfo_value(line: &str) -> u64 {
    line.split_whitespace()
        .nth(1)
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

fn read_cpu_temp() -> Option<f64> {
    // Try hwmon thermal zones
    for entry in std::fs::read_dir("/sys/class/hwmon").ok()? {
        let entry = entry.ok()?;
        let name_path = entry.path().join("name");
        let name = std::fs::read_to_string(&name_path).unwrap_or_default();
        let name = name.trim();

        if name == "coretemp" || name == "k10temp" || name == "zenpower" {
            let temp_path = entry.path().join("temp1_input");
            if let Ok(val) = std::fs::read_to_string(&temp_path) {
                if let Ok(millideg) = val.trim().parse::<f64>() {
                    return Some(millideg / 1000.0);
                }
            }
        }
    }

    // Fallback: thermal_zone0
    let path = "/sys/class/thermal/thermal_zone0/temp";
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .map(|v| v / 1000.0)
}

fn read_gpu() -> (Option<f64>, Option<f64>, String) {
    // Try NVIDIA first (nvidia-smi)
    if let Ok(output) = std::process::Command::new("nvidia-smi")
        .args(["--query-gpu=utilization.gpu,temperature.gpu,name", "--format=csv,noheader,nounits"])
        .output()
    {
        let text = String::from_utf8_lossy(&output.stdout);
        let parts: Vec<&str> = text.trim().split(", ").collect();
        if parts.len() >= 3 {
            let pct = parts[0].trim().parse::<f64>().ok();
            let temp = parts[1].trim().parse::<f64>().ok();
            let name = parts[2].trim().to_string();
            return (pct, temp, name);
        }
    }

    // Try AMD (via /sys/class/drm)
    for entry in std::fs::read_dir("/sys/class/drm").into_iter().flatten() {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        let path = entry.path();
        let gpu_busy = path.join("device/gpu_busy_percent");
        if gpu_busy.exists() {
            let pct = std::fs::read_to_string(&gpu_busy)
                .ok()
                .and_then(|s| s.trim().parse::<f64>().ok());

            let temp = path
                .join("device/hwmon")
                .read_dir()
                .ok()
                .and_then(|mut d| d.next())
                .and_then(|e| e.ok())
                .and_then(|e| {
                    std::fs::read_to_string(e.path().join("temp1_input"))
                        .ok()
                        .and_then(|s| s.trim().parse::<f64>().ok())
                        .map(|v| v / 1000.0)
                });

            return (pct, temp, "AMD GPU".into());
        }
    }

    (None, None, String::new())
}
