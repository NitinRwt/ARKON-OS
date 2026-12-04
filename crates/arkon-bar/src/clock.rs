use gtk4::prelude::*;
use gtk4::glib;

pub struct ClockWidget {
    pub label: gtk4::Label,
}

impl ClockWidget {
    pub fn new() -> Self {
        let label = gtk4::Label::new(None);
        label.add_css_class("clock-label");
        update_time(&label);

        let tick_label = label.clone();
        glib::timeout_add_seconds_local(1, move || {
            update_time(&tick_label);
            glib::ControlFlow::Continue
        });

        Self { label }
    }
}

fn update_time(label: &gtk4::Label) {
    let now = chrono::Local::now();
    label.set_text(&now.format("%H:%M").to_string());
    label.set_tooltip_text(Some(&now.format("%A, %B %e, %Y").to_string()));
}
