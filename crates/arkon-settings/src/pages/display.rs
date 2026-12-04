use gtk4::prelude::*;
use std::process::Command;

pub fn build() -> gtk4::Box {
    let page = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    page.set_margin_start(32);
    page.set_margin_end(32);
    page.set_margin_top(32);

    let title = gtk4::Label::new(Some("Display"));
    title.add_css_class("page-title");
    title.set_halign(gtk4::Align::Start);
    page.append(&title);

    // ── Monitor list ───────────────────────────────────────────────────────
    let monitors = detect_monitors();
    if monitors.is_empty() {
        let empty = gtk4::Label::new(Some("No monitors detected"));
        empty.add_css_class("setting-description");
        page.append(&empty);
    } else {
        for mon in &monitors {
            let row = setting_row(&mon.name, &format!("{}x{} @ {}Hz", mon.width, mon.height, mon.refresh));
            page.append(&row);
        }
    }

    // ── Scaling ────────────────────────────────────────────────────────────
    let scale_title = gtk4::Label::new(Some("Scale"));
    scale_title.add_css_class("section-title");
    scale_title.set_halign(gtk4::Align::Start);
    page.append(&scale_title);

    let scale_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    scale_row.add_css_class("setting-row");

    let scale_label = gtk4::Label::new(Some("Display Scale"));
    scale_label.add_css_class("setting-label");
    scale_label.set_hexpand(true);
    scale_label.set_halign(gtk4::Align::Start);
    scale_row.append(&scale_label);

    let scale = gtk4::Scale::with_range(gtk4::Orientation::Horizontal, 1.0, 2.0, 0.25);
    scale.set_value(1.0);
    scale.set_width_request(200);
    scale.set_draw_value(true);
    scale.connect_value_changed(|s| {
        let val = s.value();
        let _ = Command::new("hyprctl")
            .args(["keyword", "monitor", &format!(",preferred,auto,{}", val)])
            .spawn();
    });
    scale_row.append(&scale);
    page.append(&scale_row);

    page
}

struct MonitorInfo {
    name: String,
    width: u32,
    height: u32,
    refresh: f64,
}

fn detect_monitors() -> Vec<MonitorInfo> {
    let output = Command::new("hyprctl")
        .args(["monitors", "-j"])
        .output();

    let Ok(o) = output else {
        return Vec::new();
    };

    let text = String::from_utf8_lossy(&o.stdout);
    let Ok(monitors) = serde_json::from_str::<Vec<serde_json::Value>>(&text) else {
        return Vec::new();
    };

    monitors
        .iter()
        .filter_map(|m| {
            Some(MonitorInfo {
                name: m["name"].as_str()?.to_string(),
                width: m["width"].as_u64()? as u32,
                height: m["height"].as_u64()? as u32,
                refresh: m["refreshRate"].as_f64().unwrap_or(60.0),
            })
        })
        .collect()
}

fn setting_row(label: &str, value: &str) -> gtk4::Box {
    let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    row.add_css_class("setting-row");

    let l = gtk4::Label::new(Some(label));
    l.add_css_class("setting-label");
    l.set_hexpand(true);
    l.set_halign(gtk4::Align::Start);
    row.append(&l);

    let v = gtk4::Label::new(Some(value));
    v.add_css_class("setting-value");
    row.append(&v);

    row
}
