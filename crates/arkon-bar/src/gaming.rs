use gtk4::prelude::*;
use gtk4::glib;
use std::cell::Cell;
use std::process::Command;
use std::rc::Rc;

pub struct GamingToggle {
    pub button: gtk4::Button,
}

impl GamingToggle {
    pub fn new() -> Self {
        let active = Rc::new(Cell::new(is_gamemode_active()));
        let button = gtk4::Button::with_label("GAME");
        button.add_css_class("gaming-toggle");

        if active.get() {
            button.add_css_class("active");
        }

        let btn = button.clone();
        let state = active.clone();
        button.connect_clicked(move |_| {
            let currently_active = state.get();
            if currently_active {
                let _ = Command::new("gamemoded").arg("-r").spawn();
            } else {
                let _ = Command::new("gamemoded").arg("-d").spawn();
            }
            let new_state = !currently_active;
            state.set(new_state);
            if new_state {
                btn.add_css_class("active");
                btn.set_tooltip_text(Some("Gaming Mode ON — lower latency, higher performance"));
            } else {
                btn.remove_css_class("active");
                btn.set_tooltip_text(Some("Gaming Mode OFF"));
            }
        });

        let poll_btn = button.clone();
        let poll_state = active;
        glib::timeout_add_seconds_local(5, move || {
            let now = is_gamemode_active();
            if now != poll_state.get() {
                poll_state.set(now);
                if now {
                    poll_btn.add_css_class("active");
                } else {
                    poll_btn.remove_css_class("active");
                }
            }
            glib::ControlFlow::Continue
        });

        Self { button }
    }
}

fn is_gamemode_active() -> bool {
    Command::new("gamemoded")
        .arg("-s")
        .output()
        .map(|o| {
            let text = String::from_utf8_lossy(&o.stdout);
            text.contains("active")
        })
        .unwrap_or(false)
}
