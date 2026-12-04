use gtk4::prelude::*;
use std::process::Command;

pub fn build() -> gtk4::Box {
    let page = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    page.set_margin_start(32);
    page.set_margin_end(32);
    page.set_margin_top(32);

    let title = gtk4::Label::new(Some("Audio"));
    title.add_css_class("page-title");
    title.set_halign(gtk4::Align::Start);
    page.append(&title);

    // ── Output volume ──────────────────────────────────────────────────────
    let vol_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    vol_row.add_css_class("setting-row");

    let vol_label = gtk4::Label::new(Some("Output Volume"));
    vol_label.add_css_class("setting-label");
    vol_label.set_hexpand(true);
    vol_label.set_halign(gtk4::Align::Start);
    vol_row.append(&vol_label);

    let vol_scale = gtk4::Scale::with_range(gtk4::Orientation::Horizontal, 0.0, 100.0, 1.0);
    vol_scale.set_value(get_volume());
    vol_scale.set_width_request(250);
    vol_scale.set_draw_value(true);
    vol_scale.connect_value_changed(|s| {
        let pct = s.value() as u32;
        let _ = Command::new("wpctl")
            .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{}%", pct)])
            .spawn();
    });
    vol_row.append(&vol_scale);
    page.append(&vol_row);

    // ── Input volume ───────────────────────────────────────────────────────
    let mic_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    mic_row.add_css_class("setting-row");

    let mic_label = gtk4::Label::new(Some("Microphone Volume"));
    mic_label.add_css_class("setting-label");
    mic_label.set_hexpand(true);
    mic_label.set_halign(gtk4::Align::Start);
    mic_row.append(&mic_label);

    let mic_scale = gtk4::Scale::with_range(gtk4::Orientation::Horizontal, 0.0, 100.0, 1.0);
    mic_scale.set_value(get_mic_volume());
    mic_scale.set_width_request(250);
    mic_scale.set_draw_value(true);
    mic_scale.connect_value_changed(|s| {
        let pct = s.value() as u32;
        let _ = Command::new("wpctl")
            .args(["set-volume", "@DEFAULT_AUDIO_SOURCE@", &format!("{}%", pct)])
            .spawn();
    });
    mic_row.append(&mic_scale);
    page.append(&mic_row);

    // ── Mute toggle ────────────────────────────────────────────────────────
    let mute_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    mute_row.add_css_class("setting-row");

    let mute_label = gtk4::Label::new(Some("Mute Output"));
    mute_label.add_css_class("setting-label");
    mute_label.set_hexpand(true);
    mute_label.set_halign(gtk4::Align::Start);
    mute_row.append(&mute_label);

    let mute_switch = gtk4::Switch::new();
    mute_switch.set_active(is_muted());
    mute_switch.connect_state_set(|_, state| {
        let arg = if state { "1" } else { "0" };
        let _ = Command::new("wpctl")
            .args(["set-mute", "@DEFAULT_AUDIO_SINK@", arg])
            .spawn();
        gtk4::glib::Propagation::Proceed
    });
    mute_row.append(&mute_switch);
    page.append(&mute_row);

    page
}

fn get_volume() -> f64 {
    Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
        .ok()
        .and_then(|o| {
            let s = String::from_utf8_lossy(&o.stdout);
            s.split_whitespace()
                .nth(1)?
                .parse::<f64>()
                .ok()
                .map(|v| v * 100.0)
        })
        .unwrap_or(50.0)
}

fn get_mic_volume() -> f64 {
    Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SOURCE@"])
        .output()
        .ok()
        .and_then(|o| {
            let s = String::from_utf8_lossy(&o.stdout);
            s.split_whitespace()
                .nth(1)?
                .parse::<f64>()
                .ok()
                .map(|v| v * 100.0)
        })
        .unwrap_or(50.0)
}

fn is_muted() -> bool {
    Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("[MUTED]"))
        .unwrap_or(false)
}
