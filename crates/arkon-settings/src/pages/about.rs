use gtk4::prelude::*;
use std::process::Command;

pub fn build() -> gtk4::Box {
    let page = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    page.set_margin_start(32);
    page.set_margin_end(32);
    page.set_margin_top(32);
    page.set_halign(gtk4::Align::Center);

    // ── Logo / Title ───────────────────────────────────────────────────────
    let logo = gtk4::Image::from_icon_name("arkon-logo");
    logo.set_pixel_size(80);
    logo.add_css_class("about-logo");
    page.append(&logo);

    let title = gtk4::Label::new(Some("ARKON OS"));
    title.add_css_class("about-title");
    page.append(&title);

    let version = read_os_field("VERSION").unwrap_or_else(|| "1.0".into());
    let codename = read_os_field("VERSION_CODENAME").unwrap_or_default();
    let ver_text = if codename.is_empty() {
        version
    } else {
        format!("{} \"{}\"", version, codename)
    };
    let ver_label = gtk4::Label::new(Some(&ver_text));
    ver_label.add_css_class("about-version");
    page.append(&ver_label);

    // ── System info ────────────────────────────────────────────────────────
    let info_box = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    info_box.set_width_request(400);

    info_row(&info_box, "Variant", &read_os_field("VARIANT").unwrap_or_default());
    info_row(&info_box, "Kernel", &kernel_version());
    info_row(&info_box, "Desktop", "ARKON Shell (Hyprland)");
    info_row(&info_box, "Compositor", &hyprland_version());
    info_row(&info_box, "CPU", &cpu_model());
    info_row(&info_box, "GPU", &gpu_model());
    info_row(&info_box, "Memory", &memory_info());

    page.append(&info_box);
    page
}

fn info_row(container: &gtk4::Box, label: &str, value: &str) {
    let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    row.add_css_class("setting-row");

    let l = gtk4::Label::new(Some(label));
    l.add_css_class("setting-label");
    l.set_hexpand(true);
    l.set_halign(gtk4::Align::Start);
    row.append(&l);

    let v = gtk4::Label::new(Some(value));
    v.add_css_class("setting-value");
    v.set_halign(gtk4::Align::End);
    row.append(&v);

    container.append(&row);
}

fn read_os_field(key: &str) -> Option<String> {
    let content = std::fs::read_to_string("/etc/os-release").ok()?;
    for line in content.lines() {
        if let Some(val) = line.strip_prefix(&format!("{}=", key)) {
            return Some(val.trim_matches('"').to_string());
        }
    }
    None
}

fn kernel_version() -> String {
    Command::new("uname")
        .arg("-r")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".into())
}

fn hyprland_version() -> String {
    Command::new("hyprctl")
        .arg("version")
        .output()
        .ok()
        .and_then(|o| {
            let text = String::from_utf8_lossy(&o.stdout);
            text.lines()
                .find(|l| l.starts_with("Tag:"))
                .map(|l| l.trim_start_matches("Tag:").trim().to_string())
        })
        .unwrap_or_else(|| "Hyprland".into())
}

fn cpu_model() -> String {
    std::fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("model name"))
                .and_then(|l| l.split(':').nth(1))
                .map(|n| n.trim().to_string())
        })
        .unwrap_or_else(|| "unknown".into())
}

fn gpu_model() -> String {
    Command::new("lspci")
        .output()
        .ok()
        .and_then(|o| {
            let text = String::from_utf8_lossy(&o.stdout);
            text.lines()
                .find(|l| l.contains("VGA") || l.contains("3D"))
                .and_then(|l| l.split(':').last())
                .map(|s| s.trim().to_string())
        })
        .unwrap_or_else(|| "unknown".into())
}

fn memory_info() -> String {
    std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("MemTotal"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|kb| kb.parse::<u64>().ok())
                .map(|kb| format!("{:.1} GB", kb as f64 / 1_048_576.0))
        })
        .unwrap_or_else(|| "unknown".into())
}
