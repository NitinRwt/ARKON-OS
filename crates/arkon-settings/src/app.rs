use gtk4::prelude::*;
use gtk4::gdk;
use std::cell::RefCell;
use std::rc::Rc;

use crate::pages;

pub fn build(app: &gtk4::Application) {
    let provider = gtk4::CssProvider::new();
    provider.load_from_string(arkon_theme::settings_css());
    gtk4::style_context_add_provider_for_display(
        &gdk::Display::default().expect("no display"),
        &provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let window = gtk4::ApplicationWindow::builder()
        .application(app)
        .title("ARKON Settings")
        .default_width(900)
        .default_height(650)
        .build();

    let hbox = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);

    // ── Sidebar ────────────────────────────────────────────────────────────
    let sidebar = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    sidebar.add_css_class("sidebar");

    let header = gtk4::Label::new(Some("SETTINGS"));
    header.add_css_class("sidebar-header");
    header.set_halign(gtk4::Align::Start);
    sidebar.append(&header);

    let page_names = ["Display", "Audio", "Network", "Gaming", "About"];
    let content_stack = gtk4::Stack::new();
    content_stack.set_hexpand(true);
    content_stack.set_vexpand(true);
    content_stack.add_css_class("content-area");

    content_stack.add_named(&pages::display::build(), Some("display"));
    content_stack.add_named(&pages::audio::build(), Some("audio"));
    content_stack.add_named(&pages::network::build(), Some("network"));
    content_stack.add_named(&pages::gaming::build(), Some("gaming"));
    content_stack.add_named(&pages::about::build(), Some("about"));

    let sidebar_buttons: Rc<RefCell<Vec<gtk4::Button>>> = Rc::new(RefCell::new(Vec::new()));

    for (i, name) in page_names.iter().enumerate() {
        let btn = gtk4::Button::with_label(name);
        btn.add_css_class("sidebar-item");
        if i == 0 {
            btn.add_css_class("active");
        }

        let stack = content_stack.clone();
        let all_btns = sidebar_buttons.clone();
        let page_id = page_names[i].to_lowercase();
        btn.connect_clicked(move |clicked_btn| {
            stack.set_visible_child_name(&page_id);
            for b in all_btns.borrow().iter() {
                b.remove_css_class("active");
            }
            clicked_btn.add_css_class("active");
        });

        sidebar.append(&btn);
        sidebar_buttons.borrow_mut().push(btn);
    }

    hbox.append(&sidebar);
    hbox.append(&content_stack);

    window.set_child(Some(&hbox));
    window.present();
}
