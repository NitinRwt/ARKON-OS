use gtk4::prelude::*;
use gtk4::glib;
use std::process::Command;

pub fn build() -> gtk4::Box {
    let page = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    page.set_margin_start(32);
    page.set_margin_end(32);
    page.set_margin_top(32);

    let title = gtk4::Label::new(Some("Gaming"));
    title.add_css_class("page-title");
    title.set_halign(gtk4::Align::Start);
    page.append(&title);

    // ── GameMode ───────────────────────────────────────────────────────────
    let gm_title = gtk4::Label::new(Some("Performance"));
    gm_title.add_css_class("section-title");
    gm_title.set_halign(gtk4::Align::Start);
    page.append(&gm_title);

    let gm_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    gm_row.add_css_class("setting-row");

    let gm_text = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    let gm_label = gtk4::Label::new(Some("GameMode"));
    gm_label.add_css_class("setting-label");
    gm_label.set_halign(gtk4::Align::Start);
    gm_text.append(&gm_label);
    let gm_desc = gtk4::Label::new(Some("Optimizes CPU governor, I/O scheduler, and GPU clocks for gaming"));
    gm_desc.add_css_class("setting-description");
    gm_desc.set_halign(gtk4::Align::Start);
    gm_text.append(&gm_desc);
    gm_text.set_hexpand(true);
    gm_row.append(&gm_text);

    let gm_switch = gtk4::Switch::new();
    gm_switch.set_active(is_gamemode_active());
    gm_switch.connect_state_set(|_, state| {
        if state {
            let _ = Command::new("gamemoded").arg("-d").spawn();
        } else {
            let _ = Command::new("gamemoded").arg("-r").spawn();
        }
        glib::Propagation::Proceed
    });
    gm_row.append(&gm_switch);
    page.append(&gm_row);

    // ── MangoHud ───────────────────────────────────────────────────────────
    let mango_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    mango_row.add_css_class("setting-row");

    let mango_text = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    let mango_label = gtk4::Label::new(Some("MangoHud Overlay"));
    mango_label.add_css_class("setting-label");
    mango_label.set_halign(gtk4::Align::Start);
    mango_text.append(&mango_label);
    let mango_desc = gtk4::Label::new(Some("Show FPS, frame time, CPU/GPU stats in-game"));
    mango_desc.add_css_class("setting-description");
    mango_desc.set_halign(gtk4::Align::Start);
    mango_text.append(&mango_desc);
    mango_text.set_hexpand(true);
    mango_row.append(&mango_text);

    let mango_switch = gtk4::Switch::new();
    mango_switch.set_active(is_mangohud_enabled());
    mango_switch.connect_state_set(|_, state| {
        let val = if state { "1" } else { "0" };
        set_env_persistent("MANGOHUD", val);
        glib::Propagation::Proceed
    });
    mango_row.append(&mango_switch);
    page.append(&mango_row);

    // ── VRR ────────────────────────────────────────────────────────────────
    let vrr_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    vrr_row.add_css_class("setting-row");

    let vrr_text = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    let vrr_label = gtk4::Label::new(Some("Variable Refresh Rate"));
    vrr_label.add_css_class("setting-label");
    vrr_label.set_halign(gtk4::Align::Start);
    vrr_text.append(&vrr_label);
    let vrr_desc = gtk4::Label::new(Some("FreeSync / G-Sync adaptive sync (requires compatible monitor)"));
    vrr_desc.add_css_class("setting-description");
    vrr_desc.set_halign(gtk4::Align::Start);
    vrr_text.append(&vrr_desc);
    vrr_text.set_hexpand(true);
    vrr_row.append(&vrr_text);

    let vrr_switch = gtk4::Switch::new();
    vrr_switch.set_active(true);
    vrr_switch.connect_state_set(|_, state| {
        let val = if state { "1" } else { "0" };
        let _ = Command::new("hyprctl")
            .args(["keyword", "misc:vrr", val])
            .spawn();
        glib::Propagation::Proceed
    });
    vrr_row.append(&vrr_switch);
    page.append(&vrr_row);

    // ── Tearing ────────────────────────────────────────────────────────────
    let tear_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    tear_row.add_css_class("setting-row");

    let tear_text = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    let tear_label = gtk4::Label::new(Some("Allow Tearing"));
    tear_label.add_css_class("setting-label");
    tear_label.set_halign(gtk4::Align::Start);
    tear_text.append(&tear_label);
    let tear_desc = gtk4::Label::new(Some("Reduces input latency in fullscreen games at the cost of visual tearing"));
    tear_desc.add_css_class("setting-description");
    tear_desc.set_halign(gtk4::Align::Start);
    tear_text.append(&tear_desc);
    tear_text.set_hexpand(true);
    tear_row.append(&tear_text);

    let tear_switch = gtk4::Switch::new();
    tear_switch.set_active(true);
    tear_switch.connect_state_set(|_, state| {
        let val = if state { "true" } else { "false" };
        let _ = Command::new("hyprctl")
            .args(["keyword", "general:allow_tearing", val])
            .spawn();
        glib::Propagation::Proceed
    });
    tear_row.append(&tear_switch);
    page.append(&tear_row);

    page
}

fn is_gamemode_active() -> bool {
    Command::new("gamemoded")
        .arg("-s")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("active"))
        .unwrap_or(false)
}

fn is_mangohud_enabled() -> bool {
    std::env::var("MANGOHUD").map(|v| v == "1").unwrap_or(false)
}

fn set_env_persistent(key: &str, val: &str) {
    std::env::set_var(key, val);
    if let Ok(home) = std::env::var("HOME") {
        let profile_dir = std::path::PathBuf::from(home).join(".config/environment.d");
        let _ = std::fs::create_dir_all(&profile_dir);
        let file = profile_dir.join("arkon-gaming.conf");
        let content = std::fs::read_to_string(&file).unwrap_or_default();
        let mut lines: Vec<String> = content
            .lines()
            .filter(|l| !l.starts_with(&format!("{}=", key)))
            .map(String::from)
            .collect();
        lines.push(format!("{}={}", key, val));
        let _ = std::fs::write(&file, lines.join("\n") + "\n");
    }
}
