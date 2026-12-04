use std::env;

pub fn setup_env() {
    env::set_var("XDG_CURRENT_DESKTOP", "Hyprland");
    env::set_var("XDG_SESSION_TYPE", "wayland");
    env::set_var("XDG_SESSION_DESKTOP", "arkon");

    if env::var("MOZ_ENABLE_WAYLAND").is_err() {
        env::set_var("MOZ_ENABLE_WAYLAND", "1");
    }
    if env::var("QT_QPA_PLATFORM").is_err() {
        env::set_var("QT_QPA_PLATFORM", "wayland;xcb");
    }
    if env::var("QT_WAYLAND_DISABLE_WINDOWDECORATION").is_err() {
        env::set_var("QT_WAYLAND_DISABLE_WINDOWDECORATION", "1");
    }
    if env::var("SDL_VIDEODRIVER").is_err() {
        env::set_var("SDL_VIDEODRIVER", "wayland,x11");
    }
    if env::var("CLUTTER_BACKEND").is_err() {
        env::set_var("CLUTTER_BACKEND", "wayland");
    }
    if env::var("GDK_BACKEND").is_err() {
        env::set_var("GDK_BACKEND", "wayland,x11");
    }
}
