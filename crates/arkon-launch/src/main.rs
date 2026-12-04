mod launcher;
mod apps;
mod search;

use gtk4::prelude::*;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("arkon_launch=info".parse().unwrap()),
        )
        .init();

    let app = gtk4::Application::builder()
        .application_id("org.arkon.launch")
        .build();

    app.connect_activate(launcher::build);
    app.run();
}
