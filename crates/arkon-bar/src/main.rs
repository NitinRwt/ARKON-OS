mod bar;
mod calendar;
mod clock;
mod gaming;
mod hyprland;
mod media;
mod notch;
mod perf;
mod quicksettings;
mod system;
mod workspaces;

use gtk4::prelude::*;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("arkon_bar=info".parse().unwrap()),
        )
        .init();

    let app = gtk4::Application::builder()
        .application_id("org.arkon.bar")
        .build();

    app.connect_activate(bar::build);
    app.run();
}
