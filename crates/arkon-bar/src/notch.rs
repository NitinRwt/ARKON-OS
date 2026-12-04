use gtk4::prelude::*;
use gtk4::glib;
use gtk4_layer_shell as layer_shell;
use std::process::Command;

pub struct NotchPopup {
    pub window: gtk4::Window,
}

impl NotchPopup {
    pub fn new(app: &gtk4::Application) -> Self {
        let window = gtk4::Window::builder()
            .application(app)
            .default_width(420)
            .default_height(10)
            .build();

        layer_shell::init_for_window(&window);
        layer_shell::set_layer(&window, layer_shell::Layer::Overlay);
        layer_shell::set_anchor(&window, layer_shell::Edge::Top, true);
        layer_shell::set_margin(&window, layer_shell::Edge::Top, 42);
        layer_shell::set_namespace(&window, "arkon-notch");
        layer_shell::set_keyboard_mode(&window, layer_shell::KeyboardMode::OnDemand);

        let provider = gtk4::CssProvider::new();
        provider.load_from_string(NOTCH_CSS);
        gtk4::style_context_add_provider_for_display(
            &gtk4::gdk::Display::default().expect("no display"),
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );

        let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
        main_box.add_css_class("notch-panel");

        // ── Now Playing section ───────────────────────────────────────────
        let media_section = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
        media_section.add_css_class("notch-media");

        let art_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        art_box.add_css_class("notch-art");
        art_box.set_size_request(72, 72);
        let art_icon = gtk4::Label::new(Some("\u{266b}"));
        art_icon.add_css_class("notch-art-icon");
        art_box.append(&art_icon);
        media_section.append(&art_box);

        let media_info = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
        media_info.set_hexpand(true);
        media_info.set_valign(gtk4::Align::Center);

        let now_playing = gtk4::Label::new(Some("NOW PLAYING"));
        now_playing.add_css_class("notch-label");
        now_playing.set_halign(gtk4::Align::Start);
        media_info.append(&now_playing);

        let title_label = gtk4::Label::new(Some("No media playing"));
        title_label.add_css_class("notch-title");
        title_label.set_halign(gtk4::Align::Start);
        title_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        title_label.set_max_width_chars(30);
        media_info.append(&title_label);

        let artist_label = gtk4::Label::new(Some(""));
        artist_label.add_css_class("notch-artist");
        artist_label.set_halign(gtk4::Align::Start);
        artist_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        artist_label.set_max_width_chars(30);
        media_info.append(&artist_label);

        media_section.append(&media_info);

        // Media controls
        let controls = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
        controls.set_valign(gtk4::Align::Center);

        let prev_btn = gtk4::Button::with_label("\u{23ee}");
        prev_btn.add_css_class("notch-ctrl-btn");
        controls.append(&prev_btn);

        let play_btn = gtk4::Button::with_label("\u{25b6}");
        play_btn.add_css_class("notch-ctrl-btn");
        play_btn.add_css_class("notch-play");
        controls.append(&play_btn);

        let next_btn = gtk4::Button::with_label("\u{23ed}");
        next_btn.add_css_class("notch-ctrl-btn");
        controls.append(&next_btn);

        media_section.append(&controls);
        main_box.append(&media_section);

        // ── Quick toggles row ─────────────────────────────────────────────
        let toggles = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        toggles.add_css_class("notch-toggles");
        toggles.set_halign(gtk4::Align::Center);

        let wifi_btn = make_toggle("WiFi", || {
            Command::new("nmcli").args(["radio", "wifi"])
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "enabled")
                .unwrap_or(false)
        });
        toggles.append(&wifi_btn);

        let bt_btn = make_toggle("BT", || {
            Command::new("bluetoothctl").args(["show"])
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).contains("Powered: yes"))
                .unwrap_or(false)
        });
        toggles.append(&bt_btn);

        let dnd_btn = make_toggle("DND", || false);
        toggles.append(&dnd_btn);

        let game_btn = make_toggle("Game", || {
            Command::new("gamemoded").arg("-s")
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).contains("active"))
                .unwrap_or(false)
        });
        toggles.append(&game_btn);

        main_box.append(&toggles);

        // ── System stats row ──────────────────────────────────────────────
        let stats = gtk4::Box::new(gtk4::Orientation::Horizontal, 16);
        stats.add_css_class("notch-stats");
        stats.set_halign(gtk4::Align::Center);

        let cpu_stat = gtk4::Label::new(Some("CPU ---%"));
        cpu_stat.add_css_class("notch-stat");
        cpu_stat.add_css_class("notch-stat-cpu");
        stats.append(&cpu_stat);

        let ram_stat = gtk4::Label::new(Some("RAM ---%"));
        ram_stat.add_css_class("notch-stat");
        ram_stat.add_css_class("notch-stat-ram");
        stats.append(&ram_stat);

        let temp_stat = gtk4::Label::new(Some(""));
        temp_stat.add_css_class("notch-stat");
        temp_stat.add_css_class("notch-stat-temp");
        stats.append(&temp_stat);

        main_box.append(&stats);

        // Update stats periodically
        {
            let cpu_stat = cpu_stat.clone();
            let ram_stat = ram_stat.clone();
            let temp_stat = temp_stat.clone();
            glib::timeout_add_seconds_local(3, move || {
                if let Ok(stat) = std::fs::read_to_string("/proc/stat") {
                    if let Some(line) = stat.lines().next() {
                        let vals: Vec<u64> = line.split_whitespace().skip(1)
                            .filter_map(|v| v.parse().ok()).collect();
                        if vals.len() >= 4 {
                            let idle = vals[3] + vals.get(4).copied().unwrap_or(0);
                            let total: u64 = vals.iter().sum();
                            if total > 0 {
                                let busy = total - idle;
                                let pct = (busy as f64 / total as f64 * 100.0).round();
                                cpu_stat.set_text(&format!("CPU {}%", pct as u32));
                            }
                        }
                    }
                }

                if let Ok(meminfo) = std::fs::read_to_string("/proc/meminfo") {
                    let mut total_kb: u64 = 0;
                    let mut avail_kb: u64 = 0;
                    for line in meminfo.lines() {
                        if line.starts_with("MemTotal:") {
                            total_kb = line.split_whitespace().nth(1)
                                .and_then(|v| v.parse().ok()).unwrap_or(0);
                        } else if line.starts_with("MemAvailable:") {
                            avail_kb = line.split_whitespace().nth(1)
                                .and_then(|v| v.parse().ok()).unwrap_or(0);
                        }
                    }
                    if total_kb > 0 {
                        let used = total_kb - avail_kb;
                        let pct = (used as f64 / total_kb as f64 * 100.0).round();
                        ram_stat.set_text(&format!("RAM {}%", pct as u32));
                    }
                }

                let temp = read_temp();
                if let Some(t) = temp {
                    temp_stat.set_text(&format!("{:.0}\u{00b0}C", t));
                }

                glib::ControlFlow::Continue
            });
        }

        // Update media info periodically
        {
            let title_label = title_label.clone();
            let artist_label = artist_label.clone();
            let play_btn = play_btn.clone();
            glib::timeout_add_seconds_local(2, move || {
                update_media_labels(&title_label, &artist_label, &play_btn);
                glib::ControlFlow::Continue
            });
        }

        // Wire media control buttons
        prev_btn.connect_clicked(|_| mpris_cmd("Previous"));
        play_btn.connect_clicked(|_| mpris_cmd("PlayPause"));
        next_btn.connect_clicked(|_| mpris_cmd("Next"));

        // Close on Escape
        let esc = gtk4::EventControllerKey::new();
        let win = window.clone();
        esc.connect_key_pressed(move |_, key, _, _| {
            if key == gtk4::gdk::Key::Escape {
                win.set_visible(false);
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
        window.add_controller(esc);

        window.set_child(Some(&main_box));

        Self { window }
    }

    pub fn toggle(&self) {
        self.window.set_visible(!self.window.is_visible());
    }
}

fn make_toggle(label: &str, check: fn() -> bool) -> gtk4::Button {
    let btn = gtk4::Button::with_label(label);
    btn.add_css_class("notch-toggle");
    if check() {
        btn.add_css_class("active");
    }

    let lbl = label.to_string();
    btn.connect_clicked(move |b| {
        let was_active = b.has_css_class("active");
        match lbl.as_str() {
            "WiFi" => {
                let arg = if was_active { "off" } else { "on" };
                let _ = Command::new("nmcli").args(["radio", "wifi", arg]).spawn();
            }
            "BT" => {
                let arg = if was_active { "off" } else { "on" };
                let _ = Command::new("bluetoothctl").args(["power", arg]).spawn();
            }
            "Game" => {
                if was_active {
                    let _ = Command::new("gamemoded").arg("-r").spawn();
                } else {
                    let _ = Command::new("gamemoded").arg("-d").spawn();
                }
            }
            _ => {}
        }
        if was_active {
            b.remove_css_class("active");
        } else {
            b.add_css_class("active");
        }
    });

    btn
}

fn update_media_labels(
    title: &gtk4::Label,
    artist: &gtk4::Label,
    play_btn: &gtk4::Button,
) {
    let output = Command::new("playerctl")
        .args(["metadata", "--format", "{{status}}\n{{title}}\n{{artist}}"])
        .output();

    match output {
        Ok(o) if o.status.success() => {
            let text = String::from_utf8_lossy(&o.stdout);
            let lines: Vec<&str> = text.lines().collect();
            let status = lines.first().copied().unwrap_or("");
            let t = lines.get(1).copied().unwrap_or("No media playing");
            let a = lines.get(2).copied().unwrap_or("");

            title.set_text(t);
            artist.set_text(a);
            play_btn.set_label(if status == "Playing" { "\u{23f8}" } else { "\u{25b6}" });
        }
        _ => {
            title.set_text("No media playing");
            artist.set_text("");
            play_btn.set_label("\u{25b6}");
        }
    }
}

fn mpris_cmd(action: &str) {
    let _ = Command::new("playerctl").arg(action.to_lowercase()).spawn();
}

fn read_temp() -> Option<f64> {
    for entry in std::fs::read_dir("/sys/class/hwmon").ok()? {
        let entry = entry.ok()?;
        let name = std::fs::read_to_string(entry.path().join("name")).unwrap_or_default();
        if name.trim() == "coretemp" || name.trim() == "k10temp" {
            return std::fs::read_to_string(entry.path().join("temp1_input"))
                .ok()
                .and_then(|s| s.trim().parse::<f64>().ok())
                .map(|v| v / 1000.0);
        }
    }
    std::fs::read_to_string("/sys/class/thermal/thermal_zone0/temp")
        .ok()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .map(|v| v / 1000.0)
}

const NOTCH_CSS: &str = r#"
.notch-panel {
    background-color: rgba(8, 10, 22, 0.96);
    border: 1px solid rgba(48, 106, 255, 0.18);
    border-radius: 20px;
    padding: 16px 20px;
}

/* ── Media section ─────────────────────────────────────────────────── */

.notch-media {
    padding-bottom: 10px;
    border-bottom: 1px solid rgba(30, 37, 69, 0.4);
}

.notch-art {
    background-color: rgba(48, 106, 255, 0.08);
    border-radius: 12px;
    min-width: 72px;
    min-height: 72px;
}

.notch-art-icon {
    color: #306aff;
    font-size: 28px;
    padding: 20px;
}

.notch-label {
    color: #647aaa;
    font-size: 9px;
    font-weight: 700;
    letter-spacing: 1.5px;
}

.notch-title {
    color: #dce6fa;
    font-size: 15px;
    font-weight: 600;
}

.notch-artist {
    color: #8ca0c8;
    font-size: 12px;
}

.notch-ctrl-btn {
    min-width: 36px;
    min-height: 36px;
    border-radius: 50%;
    padding: 0;
    background-color: transparent;
    color: #8ca0c8;
    font-size: 16px;
    border: none;
    transition: all 150ms ease;
}

.notch-ctrl-btn:hover {
    background-color: rgba(48, 106, 255, 0.15);
    color: #dce6fa;
}

.notch-play {
    min-width: 44px;
    min-height: 44px;
    background-color: rgba(48, 106, 255, 0.15);
    color: #306aff;
    font-size: 18px;
}

.notch-play:hover {
    background-color: rgba(48, 106, 255, 0.25);
    color: #5a8aff;
}

/* ── Quick toggles ─────────────────────────────────────────────────── */

.notch-toggles {
    padding: 6px 0;
}

.notch-toggle {
    min-width: 72px;
    min-height: 36px;
    border-radius: 10px;
    padding: 6px 14px;
    background-color: rgba(14, 18, 36, 0.9);
    color: #8ca0c8;
    font-size: 11px;
    font-weight: 600;
    border: 1px solid rgba(30, 37, 69, 0.5);
    transition: all 150ms ease;
}

.notch-toggle:hover {
    background-color: rgba(48, 106, 255, 0.1);
    color: #dce6fa;
}

.notch-toggle.active {
    background-color: rgba(48, 106, 255, 0.2);
    border-color: rgba(48, 106, 255, 0.4);
    color: #306aff;
}

/* ── Stats row ─────────────────────────────────────────────────────── */

.notch-stats {
    padding-top: 6px;
    border-top: 1px solid rgba(30, 37, 69, 0.4);
}

.notch-stat {
    color: #8ca0c8;
    font-size: 12px;
    font-weight: 500;
}

.notch-stat-cpu { color: #5aaaff; }
.notch-stat-ram { color: #50c878; }
.notch-stat-temp { color: #ffbe50; }
"#;
