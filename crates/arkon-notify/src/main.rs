mod daemon;
mod popup;

use gtk4::prelude::*;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("arkon_notify=info".parse().unwrap()),
        )
        .init();

    let app = gtk4::Application::builder()
        .application_id("org.arkon.notify")
        .build();

    app.connect_activate(|app| {
        let provider = gtk4::CssProvider::new();
        provider.load_from_string(arkon_theme::notify_css());
        gtk4::style_context_add_provider_for_display(
            &gtk4::gdk::Display::default().expect("no display"),
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );

        let (tx, rx) = gtk4::glib::MainContext::channel::<daemon::Notification>(
            gtk4::glib::Priority::DEFAULT,
        );

        std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
            rt.block_on(daemon::run_server(tx));
        });

        let app_clone = app.clone();
        rx.attach(None, move |notif| {
            popup::show(&app_clone, notif);
            gtk4::glib::ControlFlow::Continue
        });

        // Keep the application alive (no visible window needed).
        app.hold();
    });

    app.run();
}
