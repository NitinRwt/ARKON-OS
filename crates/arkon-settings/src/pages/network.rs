use gtk4::prelude::*;
use gtk4::glib;
use std::process::Command;

pub fn build() -> gtk4::Box {
    let page = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    page.set_margin_start(32);
    page.set_margin_end(32);
    page.set_margin_top(32);

    let title = gtk4::Label::new(Some("Network"));
    title.add_css_class("page-title");
    title.set_halign(gtk4::Align::Start);
    page.append(&title);

    // ── Connection status ──────────────────────────────────────────────────
    let status_title = gtk4::Label::new(Some("Active Connections"));
    status_title.add_css_class("section-title");
    status_title.set_halign(gtk4::Align::Start);
    page.append(&status_title);

    let connections_box = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    refresh_connections(&connections_box);

    let refresh_box = connections_box.clone();
    glib::timeout_add_seconds_local(10, move || {
        refresh_connections(&refresh_box);
        glib::ControlFlow::Continue
    });

    page.append(&connections_box);

    // ── WiFi toggle ────────────────────────────────────────────────────────
    let wifi_title = gtk4::Label::new(Some("Wireless"));
    wifi_title.add_css_class("section-title");
    wifi_title.set_halign(gtk4::Align::Start);
    page.append(&wifi_title);

    let wifi_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    wifi_row.add_css_class("setting-row");

    let wifi_label = gtk4::Label::new(Some("Wi-Fi"));
    wifi_label.add_css_class("setting-label");
    wifi_label.set_hexpand(true);
    wifi_label.set_halign(gtk4::Align::Start);
    wifi_row.append(&wifi_label);

    let wifi_switch = gtk4::Switch::new();
    wifi_switch.set_active(is_wifi_enabled());
    wifi_switch.connect_state_set(|_, state| {
        let action = if state { "on" } else { "off" };
        let _ = Command::new("nmcli").args(["radio", "wifi", action]).spawn();
        glib::Propagation::Proceed
    });
    wifi_row.append(&wifi_switch);
    page.append(&wifi_row);

    // ── Hostname ───────────────────────────────────────────────────────────
    let hostname = std::fs::read_to_string("/etc/hostname")
        .unwrap_or_else(|_| "arkon".into())
        .trim()
        .to_string();

    let host_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    host_row.add_css_class("setting-row");

    let host_label = gtk4::Label::new(Some("Hostname"));
    host_label.add_css_class("setting-label");
    host_label.set_hexpand(true);
    host_label.set_halign(gtk4::Align::Start);
    host_row.append(&host_label);

    let host_value = gtk4::Label::new(Some(&hostname));
    host_value.add_css_class("setting-value");
    host_row.append(&host_value);
    page.append(&host_row);

    page
}

fn refresh_connections(container: &gtk4::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }

    let output = Command::new("nmcli")
        .args(["-t", "-f", "NAME,TYPE,DEVICE", "connection", "show", "--active"])
        .output();

    if let Ok(o) = output {
        let text = String::from_utf8_lossy(&o.stdout);
        for line in text.lines() {
            let parts: Vec<&str> = line.split(':').collect();
            if parts.len() >= 3 {
                let name = parts[0];
                let conn_type = parts[1];
                let device = parts[2];

                let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
                row.add_css_class("setting-row");

                let label = gtk4::Label::new(Some(name));
                label.add_css_class("setting-label");
                label.set_hexpand(true);
                label.set_halign(gtk4::Align::Start);
                row.append(&label);

                let info = gtk4::Label::new(Some(&format!("{} ({})", conn_type, device)));
                info.add_css_class("setting-value");
                row.append(&info);

                container.append(&row);
            }
        }
    }

    if container.first_child().is_none() {
        let no_conn = gtk4::Label::new(Some("No active connections"));
        no_conn.add_css_class("setting-description");
        container.append(&no_conn);
    }
}

fn is_wifi_enabled() -> bool {
    Command::new("nmcli")
        .args(["radio", "wifi"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "enabled")
        .unwrap_or(false)
}
