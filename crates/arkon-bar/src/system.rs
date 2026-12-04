use gtk4::prelude::*;
use gtk4::glib;
use std::process::Command;

pub struct SystemIndicators {
    pub container: gtk4::Box,
}

impl SystemIndicators {
    pub fn new() -> Self {
        let container = gtk4::Box::new(gtk4::Orientation::Horizontal, 2);

        let vol_btn = indicator_button("vol", get_volume_label);
        vol_btn.connect_clicked(|_| {
            let _ = Command::new("wpctl")
                .args(["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"])
                .spawn();
        });
        container.append(&vol_btn);

        let net_label = gtk4::Label::new(Some("net"));
        net_label.add_css_class("system-indicator");
        update_network(&net_label);

        let net_clone = net_label.clone();
        glib::timeout_add_seconds_local(10, move || {
            update_network(&net_clone);
            glib::ControlFlow::Continue
        });
        container.append(&net_label);

        if battery_present() {
            let bat_label = gtk4::Label::new(Some("bat"));
            bat_label.add_css_class("system-indicator");
            update_battery(&bat_label);

            let bat_clone = bat_label.clone();
            glib::timeout_add_seconds_local(30, move || {
                update_battery(&bat_clone);
                glib::ControlFlow::Continue
            });
            container.append(&bat_label);
        }

        Self { container }
    }
}

fn indicator_button(
    initial: &str,
    updater: fn() -> String,
) -> gtk4::Button {
    let btn = gtk4::Button::with_label(initial);
    btn.add_css_class("system-indicator");
    btn.set_label(&updater());

    let btn_clone = btn.clone();
    glib::timeout_add_seconds_local(2, move || {
        btn_clone.set_label(&updater());
        glib::ControlFlow::Continue
    });

    btn
}

fn get_volume_label() -> String {
    let output = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output();

    match output {
        Ok(o) => {
            let text = String::from_utf8_lossy(&o.stdout);
            // "Volume: 0.75" or "Volume: 0.75 [MUTED]"
            if text.contains("[MUTED]") {
                "🔇".into()
            } else if let Some(vol_str) = text.split_whitespace().nth(1) {
                if let Ok(v) = vol_str.parse::<f64>() {
                    let pct = (v * 100.0).round() as i32;
                    format!("{}%", pct)
                } else {
                    "vol?".into()
                }
            } else {
                "vol?".into()
            }
        }
        Err(_) => "vol?".into(),
    }
}

fn update_network(label: &gtk4::Label) {
    let output = Command::new("nmcli")
        .args(["-t", "-f", "TYPE,STATE,CONNECTION", "device"])
        .output();

    match output {
        Ok(o) => {
            let text = String::from_utf8_lossy(&o.stdout);
            for line in text.lines() {
                let parts: Vec<&str> = line.split(':').collect();
                if parts.len() >= 3 && parts[1] == "connected" {
                    let name = parts[2];
                    let display = if name.len() > 10 {
                        format!("{}…", &name[..9])
                    } else {
                        name.to_string()
                    };
                    label.set_text(&display);
                    label.set_tooltip_text(Some(name));
                    return;
                }
            }
            label.set_text("offline");
        }
        Err(_) => label.set_text("net?"),
    }
}

fn battery_present() -> bool {
    std::path::Path::new("/sys/class/power_supply/BAT0").exists()
        || std::path::Path::new("/sys/class/power_supply/BAT1").exists()
}

fn update_battery(label: &gtk4::Label) {
    let bat_path = if std::path::Path::new("/sys/class/power_supply/BAT0").exists() {
        "/sys/class/power_supply/BAT0"
    } else {
        "/sys/class/power_supply/BAT1"
    };

    let capacity = std::fs::read_to_string(format!("{}/capacity", bat_path))
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(0);

    let status = std::fs::read_to_string(format!("{}/status", bat_path))
        .unwrap_or_default();
    let status = status.trim();

    let icon = if status == "Charging" {
        "⚡"
    } else if capacity > 80 {
        "█"
    } else if capacity > 50 {
        "▆"
    } else if capacity > 20 {
        "▃"
    } else {
        "▁"
    };

    label.set_text(&format!("{} {}%", icon, capacity));
    label.set_tooltip_text(Some(&format!("Battery: {}% ({})", capacity, status)));
}
