use gtk4::prelude::*;
use gtk4::glib;
use gtk4_layer_shell as layer_shell;
use std::cell::Cell;
use std::process::Command;
use std::rc::Rc;

pub struct QuickSettings {
    pub window: gtk4::Window,
}

impl QuickSettings {
    pub fn new(app: &gtk4::Application) -> Self {
        let window = gtk4::Window::builder()
            .application(app)
            .default_width(340)
            .default_height(10)
            .build();

        layer_shell::init_for_window(&window);
        layer_shell::set_layer(&window, layer_shell::Layer::Overlay);
        layer_shell::set_anchor(&window, layer_shell::Edge::Top, true);
        layer_shell::set_anchor(&window, layer_shell::Edge::Right, true);
        layer_shell::set_margin(&window, layer_shell::Edge::Top, 42);
        layer_shell::set_margin(&window, layer_shell::Edge::Right, 8);
        layer_shell::set_namespace(&window, "arkon-quicksettings");
        layer_shell::set_keyboard_mode(&window, layer_shell::KeyboardMode::OnDemand);

        let provider = gtk4::CssProvider::new();
        provider.load_from_string(arkon_theme::quicksettings_css());
        gtk4::style_context_add_provider_for_display(
            &gtk4::gdk::Display::default().expect("no display"),
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );

        let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        main_box.add_css_class("qs-panel");

        // ── Toggle tiles ──────────────────────────────────────────────────
        let tiles = gtk4::FlowBox::new();
        tiles.set_homogeneous(true);
        tiles.set_max_children_per_line(3);
        tiles.set_min_children_per_line(3);
        tiles.set_selection_mode(gtk4::SelectionMode::None);
        tiles.set_column_spacing(8);
        tiles.set_row_spacing(8);

        let wifi_tile = build_toggle_tile(
            "WiFi",
            || wifi_connected(),
            |active| {
                let arg = if active { "on" } else { "off" };
                let _ = Command::new("nmcli").args(["radio", "wifi", arg]).spawn();
            },
        );
        tiles.append(&wifi_tile);

        let bt_tile = build_toggle_tile(
            "Bluetooth",
            || bt_powered(),
            |active| {
                let arg = if active { "on" } else { "off" };
                let _ = Command::new("bluetoothctl").args(["power", arg]).spawn();
            },
        );
        tiles.append(&bt_tile);

        let dnd_tile = build_toggle_tile(
            "DND",
            || false,
            |_active| {
                // DND toggled via notification daemon in future
            },
        );
        tiles.append(&dnd_tile);

        let gamemode_tile = build_toggle_tile(
            "GameMode",
            || gamemode_active(),
            |active| {
                if active {
                    let _ = Command::new("gamemoded").arg("-d").spawn();
                } else {
                    let _ = Command::new("gamemoded").arg("-r").spawn();
                }
            },
        );
        tiles.append(&gamemode_tile);

        let power_tile = build_toggle_tile(
            "Power Save",
            || current_power_profile() == "power-saver",
            |active| {
                let profile = if active { "power-saver" } else { "balanced" };
                let _ = Command::new("powerprofilesctl")
                    .args(["set", profile])
                    .spawn();
            },
        );
        tiles.append(&power_tile);

        let night_tile = build_toggle_tile(
            "Night Light",
            || false,
            |active| {
                if active {
                    let _ = Command::new("hyprctl")
                        .args(["keyword", "decoration:screen_shader", "/usr/share/arkon/nightlight.glsl"])
                        .spawn();
                } else {
                    let _ = Command::new("hyprctl")
                        .args(["keyword", "decoration:screen_shader", ""])
                        .spawn();
                }
            },
        );
        tiles.append(&night_tile);

        main_box.append(&tiles);

        // ── Volume slider ─────────────────────────────────────────────────
        let vol_row = build_slider_row(
            "\u{1f50a}",
            get_volume_pct,
            |val| {
                let pct = format!("{}%", val as u32);
                let _ = Command::new("wpctl")
                    .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &pct])
                    .spawn();
            },
        );
        main_box.append(&vol_row);

        // ── Brightness slider ─────────────────────────────────────────────
        let bright_row = build_slider_row(
            "\u{2600}",
            get_brightness_pct,
            |val| {
                let pct = format!("{}%", val as u32);
                let _ = Command::new("brightnessctl")
                    .args(["set", &pct])
                    .spawn();
            },
        );
        main_box.append(&bright_row);

        // ── Power profile row ─────────────────────────────────────────────
        let power_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        power_row.add_css_class("qs-power-row");

        let power_label = gtk4::Label::new(Some("Power:"));
        power_label.add_css_class("qs-row-label");
        power_row.append(&power_label);

        for profile in ["performance", "balanced", "power-saver"] {
            let btn = gtk4::Button::with_label(match profile {
                "performance" => "Perf",
                "balanced" => "Bal",
                "power-saver" => "Save",
                _ => profile,
            });
            btn.add_css_class("qs-power-btn");

            if current_power_profile() == profile {
                btn.add_css_class("active");
            }

            let p = profile.to_string();
            btn.connect_clicked(move |b| {
                let _ = Command::new("powerprofilesctl")
                    .args(["set", &p])
                    .spawn();
                b.add_css_class("active");
            });
            power_row.append(&btn);
        }

        main_box.append(&power_row);

        // ── Bottom buttons ────────────────────────────────────────────────
        let bottom = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        bottom.add_css_class("qs-bottom");
        bottom.set_halign(gtk4::Align::End);

        let settings_btn = gtk4::Button::with_label("\u{2699} Settings");
        settings_btn.add_css_class("qs-action-btn");
        settings_btn.connect_clicked(|_| {
            let _ = Command::new("arkon-settings").spawn();
        });
        bottom.append(&settings_btn);

        let lock_btn = gtk4::Button::with_label("\u{1f512} Lock");
        lock_btn.add_css_class("qs-action-btn");
        lock_btn.connect_clicked(|_| {
            let _ = Command::new("swaylock").args(["-f", "-c", "080a16"]).spawn();
        });
        bottom.append(&lock_btn);

        let power_btn = gtk4::Button::with_label("\u{23fb} Power");
        power_btn.add_css_class("qs-action-btn");
        power_btn.add_css_class("qs-power-off");
        power_btn.connect_clicked(|_| {
            let _ = Command::new("systemctl").arg("poweroff").spawn();
        });
        bottom.append(&power_btn);

        main_box.append(&bottom);

        window.set_child(Some(&main_box));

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

        Self { window }
    }

    pub fn toggle(&self) {
        self.window.set_visible(!self.window.is_visible());
    }
}

fn build_toggle_tile(
    label: &str,
    check: fn() -> bool,
    action: fn(bool),
) -> gtk4::Box {
    let tile = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    tile.add_css_class("qs-tile");

    let active = Rc::new(Cell::new(check()));

    let icon_btn = gtk4::Button::with_label(label);
    icon_btn.add_css_class("qs-tile-btn");

    if active.get() {
        icon_btn.add_css_class("active");
    }

    let state = active.clone();
    let btn = icon_btn.clone();
    icon_btn.connect_clicked(move |_| {
        let new_state = !state.get();
        state.set(new_state);
        action(new_state);
        if new_state {
            btn.add_css_class("active");
        } else {
            btn.remove_css_class("active");
        }
    });

    tile.append(&icon_btn);
    tile
}

fn build_slider_row(
    icon: &str,
    get_value: fn() -> f64,
    set_value: fn(f64),
) -> gtk4::Box {
    let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    row.add_css_class("qs-slider-row");

    let label = gtk4::Label::new(Some(icon));
    label.add_css_class("qs-slider-icon");
    row.append(&label);

    let scale = gtk4::Scale::with_range(gtk4::Orientation::Horizontal, 0.0, 100.0, 1.0);
    scale.set_hexpand(true);
    scale.set_value(get_value());
    scale.add_css_class("qs-slider");

    let pct_label = gtk4::Label::new(Some(&format!("{}%", get_value() as u32)));
    pct_label.add_css_class("qs-slider-pct");

    let pct_clone = pct_label.clone();
    scale.connect_value_changed(move |s| {
        let val = s.value();
        pct_clone.set_text(&format!("{}%", val as u32));
        set_value(val);
    });

    row.append(&scale);
    row.append(&pct_label);

    row
}

fn wifi_connected() -> bool {
    Command::new("nmcli")
        .args(["radio", "wifi"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "enabled")
        .unwrap_or(false)
}

fn bt_powered() -> bool {
    Command::new("bluetoothctl")
        .args(["show"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("Powered: yes"))
        .unwrap_or(false)
}

fn gamemode_active() -> bool {
    Command::new("gamemoded")
        .arg("-s")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("active"))
        .unwrap_or(false)
}

fn current_power_profile() -> String {
    Command::new("powerprofilesctl")
        .args(["get"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "balanced".into())
}

fn get_volume_pct() -> f64 {
    Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
        .ok()
        .and_then(|o| {
            let text = String::from_utf8_lossy(&o.stdout);
            text.split_whitespace()
                .nth(1)
                .and_then(|v| v.parse::<f64>().ok())
                .map(|v| (v * 100.0).round())
        })
        .unwrap_or(50.0)
}

fn get_brightness_pct() -> f64 {
    Command::new("brightnessctl")
        .args(["info", "-m"])
        .output()
        .ok()
        .and_then(|o| {
            let text = String::from_utf8_lossy(&o.stdout);
            // Format: "device,class,current,max,percentage"
            // e.g. "intel_backlight,backlight,500,1000,50%"
            text.split(',')
                .nth(3)
                .and_then(|pct| pct.trim_end_matches('%').trim().parse::<f64>().ok())
        })
        .unwrap_or(100.0)
}
