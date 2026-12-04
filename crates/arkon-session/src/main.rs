mod config;
mod autostart;
mod environment;

use std::process::Command;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("arkon_session=info".parse().unwrap()),
        )
        .init();

    tracing::info!("ARKON session starting");

    environment::setup_env();

    let config_dir = config::ensure_config_dir();
    let hyprland_conf = config_dir.join("hyprland.conf");

    if !hyprland_conf.exists() {
        tracing::info!("generating default Hyprland config");
        config::write_default_config(&hyprland_conf);
    }

    autostart::write_portal_config();

    tracing::info!("launching Hyprland");
    let status = Command::new("Hyprland")
        .arg("-c")
        .arg(&hyprland_conf)
        .status();

    match status {
        Ok(s) => {
            tracing::info!(code = ?s.code(), "Hyprland exited");
            std::process::exit(s.code().unwrap_or(0));
        }
        Err(e) => {
            tracing::error!(error = %e, "failed to launch Hyprland");
            std::process::exit(1);
        }
    }
}
