use gtk4::prelude::*;
use gtk4::glib;
use gtk4_layer_shell as layer_shell;

use crate::daemon::{Notification, Urgency};

pub fn show(app: &gtk4::Application, notif: Notification) {
    let window = gtk4::ApplicationWindow::builder()
        .application(app)
        .build();

    layer_shell::init_for_window(&window);
    layer_shell::set_layer(&window, layer_shell::Layer::Overlay);
    layer_shell::set_anchor(&window, layer_shell::Edge::Top, true);
    layer_shell::set_anchor(&window, layer_shell::Edge::Right, true);
    layer_shell::set_margin(&window, layer_shell::Edge::Top, 8);
    layer_shell::set_margin(&window, layer_shell::Edge::Right, 8);
    layer_shell::set_namespace(&window, "arkon-notify");

    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    card.add_css_class("notification");
    match notif.urgency {
        Urgency::Critical => card.add_css_class("urgency-critical"),
        Urgency::Low => card.add_css_class("urgency-low"),
        Urgency::Normal => {}
    }

    // ── Header row: app name + close button ────────────────────────────────
    let header = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);

    if !notif.app_name.is_empty() {
        let app_label = gtk4::Label::new(Some(&notif.app_name.to_uppercase()));
        app_label.add_css_class("notification-app");
        app_label.set_halign(gtk4::Align::Start);
        app_label.set_hexpand(true);
        header.append(&app_label);
    } else {
        let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
        spacer.set_hexpand(true);
        header.append(&spacer);
    }

    let close_btn = gtk4::Button::with_label("×");
    close_btn.add_css_class("notification-close");
    let close_window = window.clone();
    close_btn.connect_clicked(move |_| {
        close_window.close();
    });
    header.append(&close_btn);
    card.append(&header);

    // ── Summary ────────────────────────────────────────────────────────────
    let summary = gtk4::Label::new(Some(&notif.summary));
    summary.add_css_class("notification-summary");
    summary.set_halign(gtk4::Align::Start);
    summary.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    summary.set_max_width_chars(50);
    card.append(&summary);

    // ── Body ───────────────────────────────────────────────────────────────
    if !notif.body.is_empty() {
        let body = gtk4::Label::new(Some(&notif.body));
        body.add_css_class("notification-body");
        body.set_halign(gtk4::Align::Start);
        body.set_wrap(true);
        body.set_max_width_chars(50);
        card.append(&body);
    }

    // ── Actions ────────────────────────────────────────────────────────────
    if notif.actions.len() >= 2 {
        let action_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
        // Actions come in pairs: [id, label, id, label, ...]
        for chunk in notif.actions.chunks(2) {
            if chunk.len() == 2 {
                let label = &chunk[1];
                let btn = gtk4::Button::with_label(label);
                btn.add_css_class("notification-action");
                let win = window.clone();
                btn.connect_clicked(move |_| {
                    win.close();
                });
                action_box.append(&btn);
            }
        }
        card.append(&action_box);
    }

    window.set_child(Some(&card));
    window.present();

    // ── Auto-dismiss ───────────────────────────────────────────────────────
    let timeout_ms = match notif.urgency {
        Urgency::Critical => 0, // persistent
        _ => {
            if notif.timeout > 0 {
                notif.timeout as u32
            } else {
                5000
            }
        }
    };

    if timeout_ms > 0 {
        let dismiss_window = window.clone();
        glib::timeout_add_local_once(
            std::time::Duration::from_millis(timeout_ms as u64),
            move || {
                dismiss_window.close();
            },
        );
    }
}
