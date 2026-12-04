use gtk4::prelude::*;
use gtk4::gdk;
use gtk4::glib;
use gtk4_layer_shell as layer_shell;
use std::cell::RefCell;
use std::process::Command;
use std::rc::Rc;

use crate::apps::{self, DesktopEntry};
use crate::search;

pub fn build(app: &gtk4::Application) {
    let provider = gtk4::CssProvider::new();
    provider.load_from_string(arkon_theme::launcher_css());
    gtk4::style_context_add_provider_for_display(
        &gdk::Display::default().expect("no display"),
        &provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let window = gtk4::ApplicationWindow::builder()
        .application(app)
        .build();

    layer_shell::init_for_window(&window);
    layer_shell::set_layer(&window, layer_shell::Layer::Overlay);
    layer_shell::set_keyboard_mode(&window, layer_shell::KeyboardMode::Exclusive);
    layer_shell::set_anchor(&window, layer_shell::Edge::Top, true);
    layer_shell::set_anchor(&window, layer_shell::Edge::Bottom, true);
    layer_shell::set_anchor(&window, layer_shell::Edge::Left, true);
    layer_shell::set_anchor(&window, layer_shell::Edge::Right, true);
    layer_shell::set_namespace(&window, "arkon-launch");

    let entries = Rc::new(apps::scan_applications());
    let overlay = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    overlay.add_css_class("launcher-backdrop");

    // ── Search bar ─────────────────────────────────────────────────────────
    let search_container = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    search_container.add_css_class("search-container");
    search_container.set_halign(gtk4::Align::Center);
    search_container.set_width_request(600);

    let search_entry = gtk4::SearchEntry::new();
    search_entry.add_css_class("search-entry");
    search_entry.set_placeholder_text(Some("Search apps…"));
    search_container.append(&search_entry);
    overlay.append(&search_container);

    // ── App grid ───────────────────────────────────────────────────────────
    let scroll = gtk4::ScrolledWindow::builder()
        .vexpand(true)
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .build();

    let flow = gtk4::FlowBox::builder()
        .max_children_per_line(8)
        .min_children_per_line(4)
        .selection_mode(gtk4::SelectionMode::Single)
        .homogeneous(true)
        .row_spacing(4)
        .column_spacing(4)
        .build();
    flow.add_css_class("app-grid");

    let entry_widgets: Rc<RefCell<Vec<gtk4::FlowBoxChild>>> = Rc::new(RefCell::new(Vec::new()));

    for entry in entries.iter() {
        let child = make_app_item(entry);
        flow.append(&child);
        entry_widgets.borrow_mut().push(child);
    }

    scroll.set_child(Some(&flow));
    overlay.append(&scroll);

    // ── Search filtering ───────────────────────────────────────────────────
    let filter_entries = entries.clone();
    let filter_flow = flow.clone();
    let filter_widgets = entry_widgets.clone();
    search_entry.connect_search_changed(move |entry| {
        let query = entry.text().to_string();
        let matched = search::filter(&filter_entries, &query);
        let widgets = filter_widgets.borrow();
        for (i, w) in widgets.iter().enumerate() {
            w.set_visible(matched.contains(&i));
        }
        if let Some(&first) = matched.first() {
            if let Some(w) = widgets.get(first) {
                filter_flow.select_child(w);
            }
        }
    });

    // ── Activation: launch app ─────────────────────────────────────────────
    let activate_entries = entries.clone();
    let activate_window = window.clone();
    flow.connect_child_activated(move |_, child| {
        let idx = child.index() as usize;
        if let Some(entry) = activate_entries.get(idx) {
            launch_app(entry);
            activate_window.close();
        }
    });

    // ── Escape to close ────────────────────────────────────────────────────
    let esc_window = window.clone();
    let key_ctrl = gtk4::EventControllerKey::new();
    key_ctrl.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape {
            esc_window.close();
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    window.add_controller(key_ctrl);

    window.set_child(Some(&overlay));
    search_entry.grab_focus();
    window.present();
}

fn make_app_item(entry: &DesktopEntry) -> gtk4::FlowBoxChild {
    let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    vbox.add_css_class("app-item");
    vbox.set_halign(gtk4::Align::Center);

    if !entry.icon.is_empty() {
        let icon_theme = gtk4::IconTheme::for_display(&gdk::Display::default().unwrap());
        if icon_theme.has_icon(&entry.icon) {
            let img = gtk4::Image::from_icon_name(&entry.icon);
            img.set_pixel_size(48);
            img.add_css_class("app-icon");
            vbox.append(&img);
        } else {
            let img = gtk4::Image::from_icon_name("application-x-executable");
            img.set_pixel_size(48);
            img.add_css_class("app-icon");
            vbox.append(&img);
        }
    }

    let label = gtk4::Label::new(Some(&entry.name));
    label.add_css_class("app-name");
    label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    label.set_max_width_chars(14);
    vbox.append(&label);

    if !entry.comment.is_empty() {
        vbox.set_tooltip_text(Some(&entry.comment));
    }

    let child = gtk4::FlowBoxChild::new();
    child.set_child(Some(&vbox));
    child
}

fn launch_app(entry: &DesktopEntry) {
    let parts: Vec<&str> = entry.exec.split_whitespace().collect();
    if parts.is_empty() {
        return;
    }
    tracing::info!(app = %entry.name, exec = %entry.exec, "launching");

    let mut cmd = Command::new(parts[0]);
    if parts.len() > 1 {
        cmd.args(&parts[1..]);
    }

    if entry.terminal {
        let mut term = Command::new("foot");
        term.arg("-e").args(&parts);
        let _ = term.spawn();
    } else {
        let _ = cmd.spawn();
    }
}
