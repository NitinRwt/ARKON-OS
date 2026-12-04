use gtk4::prelude::*;
use gtk4::glib;
use gtk4_layer_shell as layer_shell;
use std::sync::atomic::{AtomicI32, Ordering};

use crate::daemon::{Notification, Urgency};

static ACTIVE_COUNT: AtomicI32 = AtomicI32::new(0);
const NOTIF_HEIGHT: i32 = 90;
const NOTIF_GAP: i32 = 8;

pub fn show(app: &gtk4::Application, notif: Notification) {
    let window = gtk4::ApplicationWindow::builder()
        .application(app)
        .build();

    layer_shell::init_for_window(&window);
    layer_shell::set_layer(&window, layer_shell::Layer::Overlay);
    layer_shell::set_anchor(&window, layer_shell::Edge::Top, true);
    layer_shell::set_anchor(&window, layer_shell::Edge::Right, true);

    let slot = ACTIVE_COUNT.fetch_add(1, Ordering::Relaxed);
    let top_margin = 8 + slot * (NOTIF_HEIGHT + NOTIF_GAP);
    layer_shell::set_margin(&window, layer_shell::Edge::Top, top_margin);
    layer_shell::set_margin(&window, layer_shell::Edge::Right, 8);
    layer_shell::set_namespace(&window, "arkon-notify");

    let card = if notif.is_media {
        build_media_card(&notif, &window)
    } else {
        build_standard_card(&notif, &window)
    };

    window.set_child(Some(&card));
    window.present();

    // Auto-dismiss
    let timeout_ms = match notif.urgency {
        Urgency::Critical => 0,
        _ => {
            if notif.timeout > 0 {
                notif.timeout as u32
            } else if notif.is_media {
                4000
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
                ACTIVE_COUNT.fetch_sub(1, Ordering::Relaxed);
            },
        );
    } else {
        let win = window.clone();
        window.connect_destroy(move |_| {
            drop(&win);
            ACTIVE_COUNT.fetch_sub(1, Ordering::Relaxed);
        });
    }
}

fn build_standard_card(notif: &Notification, window: &gtk4::ApplicationWindow) -> gtk4::Box {
    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    card.add_css_class("notification");
    match notif.urgency {
        Urgency::Critical => card.add_css_class("urgency-critical"),
        Urgency::Low => card.add_css_class("urgency-low"),
        Urgency::Normal => {}
    }

    // Header row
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

    let close_btn = gtk4::Button::with_label("\u{00d7}");
    close_btn.add_css_class("notification-close");
    let close_window = window.clone();
    close_btn.connect_clicked(move |_| {
        close_window.close();
        ACTIVE_COUNT.fetch_sub(1, Ordering::Relaxed);
    });
    header.append(&close_btn);
    card.append(&header);

    // Summary
    let summary = gtk4::Label::new(Some(&notif.summary));
    summary.add_css_class("notification-summary");
    summary.set_halign(gtk4::Align::Start);
    summary.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    summary.set_max_width_chars(50);
    card.append(&summary);

    // Body
    if !notif.body.is_empty() {
        let body = gtk4::Label::new(Some(&notif.body));
        body.add_css_class("notification-body");
        body.set_halign(gtk4::Align::Start);
        body.set_wrap(true);
        body.set_max_width_chars(50);
        card.append(&body);
    }

    // Progress bar
    if let Some(progress) = notif.progress {
        let pbar = gtk4::ProgressBar::new();
        pbar.add_css_class("notification-progress");
        pbar.set_fraction(progress as f64 / 100.0);
        card.append(&pbar);
    }

    // Actions
    if notif.actions.len() >= 2 {
        let action_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
        for chunk in notif.actions.chunks(2) {
            if chunk.len() == 2 {
                let label = &chunk[1];
                let btn = gtk4::Button::with_label(label);
                btn.add_css_class("notification-action");
                let win = window.clone();
                btn.connect_clicked(move |_| {
                    win.close();
                    ACTIVE_COUNT.fetch_sub(1, Ordering::Relaxed);
                });
                action_box.append(&btn);
            }
        }
        card.append(&action_box);
    }

    card
}

fn build_media_card(notif: &Notification, window: &gtk4::ApplicationWindow) -> gtk4::Box {
    let card = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    card.add_css_class("notification");
    card.add_css_class("notification-media");

    // Album art placeholder
    let art = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    art.add_css_class("media-notif-art");
    art.set_size_request(56, 56);

    if let Some(ref img_path) = notif.image_path {
        if !img_path.is_empty() {
            let picture = gtk4::Picture::for_filename(img_path);
            picture.set_size_request(56, 56);
            picture.add_css_class("media-notif-picture");
            art.append(&picture);
        } else {
            let icon = gtk4::Label::new(Some("\u{266b}"));
            icon.add_css_class("media-notif-icon");
            art.append(&icon);
        }
    } else {
        let icon = gtk4::Label::new(Some("\u{266b}"));
        icon.add_css_class("media-notif-icon");
        art.append(&icon);
    }
    card.append(&art);

    // Track info
    let info = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    info.set_hexpand(true);
    info.set_valign(gtk4::Align::Center);

    let app_label = gtk4::Label::new(Some(
        &notif.app_name.to_uppercase(),
    ));
    app_label.add_css_class("notification-app");
    app_label.set_halign(gtk4::Align::Start);
    info.append(&app_label);

    let title = gtk4::Label::new(Some(&notif.summary));
    title.add_css_class("notification-summary");
    title.set_halign(gtk4::Align::Start);
    title.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    title.set_max_width_chars(30);
    info.append(&title);

    if !notif.body.is_empty() {
        let artist = gtk4::Label::new(Some(&notif.body));
        artist.add_css_class("notification-body");
        artist.set_halign(gtk4::Align::Start);
        artist.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        artist.set_max_width_chars(30);
        info.append(&artist);
    }
    card.append(&info);

    // Close button
    let close_btn = gtk4::Button::with_label("\u{00d7}");
    close_btn.add_css_class("notification-close");
    close_btn.set_valign(gtk4::Align::Start);
    let close_window = window.clone();
    close_btn.connect_clicked(move |_| {
        close_window.close();
        ACTIVE_COUNT.fetch_sub(1, Ordering::Relaxed);
    });
    card.append(&close_btn);

    card
}
