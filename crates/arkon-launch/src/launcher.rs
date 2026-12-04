use gtk4::prelude::*;
use gtk4::gdk;
use gtk4::glib;
use gtk4_layer_shell as layer_shell;
use std::cell::RefCell;
use std::process::Command;
use std::rc::Rc;

use crate::apps::{self, DesktopEntry};
use crate::search;

const CATEGORIES: &[(&str, &[&str])] = &[
    ("All", &[]),
    ("Games", &["Game", "X-Game"]),
    ("Internet", &["Network", "WebBrowser", "Email", "Chat"]),
    ("Media", &["AudioVideo", "Audio", "Video", "Graphics", "Photography"]),
    ("Dev", &["Development", "IDE", "TextEditor", "Debugger"]),
    ("System", &["System", "Settings", "Utility", "FileManager", "TerminalEmulator"]),
    ("Office", &["Office", "WordProcessor", "Spreadsheet", "Presentation"]),
];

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

    // ── Top bar: search + game mode toggle ────────────────────────────────
    let top_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    top_bar.add_css_class("search-container");
    top_bar.set_halign(gtk4::Align::Center);
    top_bar.set_width_request(700);

    let search_entry = gtk4::SearchEntry::new();
    search_entry.add_css_class("search-entry");
    search_entry.set_placeholder_text(Some("Search apps\u{2026}"));
    search_entry.set_hexpand(true);
    top_bar.append(&search_entry);

    let gamemode_btn = gtk4::Button::with_label("GAME OFF");
    gamemode_btn.add_css_class("launch-gamemode");
    gamemode_btn.set_tooltip_text(Some("Toggle GameMode"));
    if is_gamemode_active() {
        gamemode_btn.set_label("GAME ON");
        gamemode_btn.add_css_class("active");
    }
    gamemode_btn.connect_clicked(|btn| {
        let active = is_gamemode_active();
        if active {
            let _ = Command::new("gamemoded").arg("-r").spawn();
            btn.set_label("GAME OFF");
            btn.remove_css_class("active");
        } else {
            let _ = Command::new("gamemoded").arg("-d").spawn();
            btn.set_label("GAME ON");
            btn.add_css_class("active");
        }
    });
    top_bar.append(&gamemode_btn);

    overlay.append(&top_bar);

    // ── Category tabs ─────────────────────────────────────────────────────
    let cat_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
    cat_bar.add_css_class("category-bar");
    cat_bar.set_halign(gtk4::Align::Center);

    let active_category: Rc<RefCell<usize>> = Rc::new(RefCell::new(0));
    let category_buttons: Rc<RefCell<Vec<gtk4::Button>>> = Rc::new(RefCell::new(Vec::new()));

    for (i, (name, _)) in CATEGORIES.iter().enumerate() {
        let btn = gtk4::Button::with_label(name);
        btn.add_css_class("category-btn");
        if i == 0 {
            btn.add_css_class("active");
        }
        cat_bar.append(&btn);
        category_buttons.borrow_mut().push(btn);
    }

    overlay.append(&cat_bar);

    // ── App grid ──────────────────────────────────────────────────────────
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

    // ── Category filtering ────────────────────────────────────────────────
    for (i, btn) in category_buttons.borrow().iter().enumerate() {
        let entries = entries.clone();
        let widgets = entry_widgets.clone();
        let active = active_category.clone();
        let buttons = category_buttons.clone();
        let search = search_entry.clone();

        btn.connect_clicked(move |_| {
            *active.borrow_mut() = i;
            for (j, b) in buttons.borrow().iter().enumerate() {
                if j == i {
                    b.add_css_class("active");
                } else {
                    b.remove_css_class("active");
                }
            }
            apply_filter(&entries, &widgets.borrow(), &search.text(), i);
        });
    }

    // ── Search filtering ──────────────────────────────────────────────────
    let filter_entries = entries.clone();
    let filter_flow = flow.clone();
    let filter_widgets = entry_widgets.clone();
    let filter_active = active_category.clone();
    search_entry.connect_search_changed(move |entry| {
        let query = entry.text().to_string();
        let cat_idx = *filter_active.borrow();
        let widgets = filter_widgets.borrow();

        if query.is_empty() {
            apply_filter(&filter_entries, &widgets, "", cat_idx);
        } else {
            let matched = search::filter(&filter_entries, &query);
            for (i, w) in widgets.iter().enumerate() {
                let in_search = matched.contains(&i);
                let in_cat = matches_category(&filter_entries[i], cat_idx);
                w.set_visible(in_search && in_cat);
            }
            if let Some(&first) = matched.first() {
                if let Some(w) = widgets.get(first) {
                    if w.is_visible() {
                        filter_flow.select_child(w);
                    }
                }
            }
        }
    });

    // ── Activation: launch app ────────────────────────────────────────────
    let activate_entries = entries.clone();
    let activate_window = window.clone();
    flow.connect_child_activated(move |_, child| {
        let idx = child.index() as usize;
        if let Some(entry) = activate_entries.get(idx) {
            launch_app(entry);
            activate_window.close();
        }
    });

    // ── Escape to close ───────────────────────────────────────────────────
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

fn apply_filter(
    entries: &[DesktopEntry],
    widgets: &[gtk4::FlowBoxChild],
    query: &str,
    cat_idx: usize,
) {
    if query.is_empty() {
        for (i, w) in widgets.iter().enumerate() {
            w.set_visible(matches_category(&entries[i], cat_idx));
        }
    } else {
        let matched = search::filter(entries, query);
        for (i, w) in widgets.iter().enumerate() {
            let in_search = matched.contains(&i);
            let in_cat = matches_category(&entries[i], cat_idx);
            w.set_visible(in_search && in_cat);
        }
    }
}

fn matches_category(entry: &DesktopEntry, cat_idx: usize) -> bool {
    if cat_idx == 0 {
        return true;
    }
    let (_, cat_keys) = CATEGORIES[cat_idx];
    entry
        .categories
        .iter()
        .any(|c| cat_keys.iter().any(|k| c == k))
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

    // Show game badge for games
    if entry.categories.iter().any(|c| c == "Game" || c == "X-Game") {
        let badge = gtk4::Label::new(Some("GAME"));
        badge.add_css_class("app-badge");
        badge.add_css_class("app-badge-game");
        vbox.append(&badge);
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

    if entry.terminal {
        let mut term = Command::new("foot");
        term.arg("-e").args(&parts);
        let _ = term.spawn();
    } else {
        let mut cmd = Command::new(parts[0]);
        if parts.len() > 1 {
            cmd.args(&parts[1..]);
        }
        let _ = cmd.spawn();
    }
}

fn is_gamemode_active() -> bool {
    Command::new("gamemoded")
        .arg("-s")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("active"))
        .unwrap_or(false)
}
