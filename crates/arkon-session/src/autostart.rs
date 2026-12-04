use std::fs;
use std::path::PathBuf;

fn xdg_config_home() -> PathBuf {
    std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let home = std::env::var("HOME").expect("HOME not set");
            PathBuf::from(home).join(".config")
        })
}

pub fn write_portal_config() {
    let dir = xdg_config_home().join("xdg-desktop-portal");
    fs::create_dir_all(&dir).ok();

    let conf = dir.join("hyprland-portals.conf");
    if !conf.exists() {
        let content = "\
[preferred]
default=hyprland;gtk
org.freedesktop.impl.portal.FileChooser=gtk
";
        if let Err(e) = fs::write(&conf, content) {
            tracing::warn!(error = %e, "failed to write portal config");
        } else {
            tracing::info!("wrote xdg-desktop-portal config");
        }
    }
}
