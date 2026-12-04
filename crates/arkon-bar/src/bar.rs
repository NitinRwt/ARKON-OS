use gtk4::prelude::*;
use gtk4::gdk;
use gtk4_layer_shell as layer_shell;

pub fn build(app: &gtk4::Application) {
    let provider = gtk4::CssProvider::new();
    provider.load_from_string(arkon_theme::bar_css());
    gtk4::style_context_add_provider_for_display(
        &gdk::Display::default().expect("no display"),
        &provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let window = gtk4::ApplicationWindow::builder()
        .application(app)
        .build();

    layer_shell::init_for_window(&window);
    layer_shell::set_layer(&window, layer_shell::Layer::Top);
    layer_shell::auto_exclusive_zone_enable(&window);
    layer_shell::set_anchor(&window, layer_shell::Edge::Top, true);
    layer_shell::set_anchor(&window, layer_shell::Edge::Left, true);
    layer_shell::set_anchor(&window, layer_shell::Edge::Right, true);
    layer_shell::set_namespace(&window, "arkon-bar");

    let main_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    main_box.add_css_class("bar");

    // ── Left: workspaces ───────────────────────────────────────────────────
    let left_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    left_box.add_css_class("bar-left");

    let ws_widget = crate::workspaces::WorkspaceWidget::new();
    left_box.append(&ws_widget.container);
    main_box.append(&left_box);

    // ── Center: spacer ─────────────────────────────────────────────────────
    let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    main_box.append(&spacer);

    // ── Right: indicators + clock ──────────────────────────────────────────
    let right_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
    right_box.add_css_class("bar-right");

    let gaming = crate::gaming::GamingToggle::new();
    right_box.append(&gaming.button);

    let sep = gtk4::Separator::new(gtk4::Orientation::Vertical);
    sep.add_css_class("separator");
    right_box.append(&sep);

    let sys = crate::system::SystemIndicators::new();
    right_box.append(&sys.container);

    let sep2 = gtk4::Separator::new(gtk4::Orientation::Vertical);
    sep2.add_css_class("separator");
    right_box.append(&sep2);

    let clock = crate::clock::ClockWidget::new();
    right_box.append(&clock.label);

    main_box.append(&right_box);
    window.set_child(Some(&main_box));
    window.present();
}
