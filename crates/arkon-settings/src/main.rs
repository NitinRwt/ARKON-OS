mod app;
mod pages;

use gtk4::prelude::*;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("arkon_settings=info".parse().unwrap()),
        )
        .init();

    let application = gtk4::Application::builder()
        .application_id("org.arkon.settings")
        .build();

    application.connect_activate(app::build);
    application.run();
}
