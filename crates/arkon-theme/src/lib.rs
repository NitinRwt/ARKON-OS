pub mod colors {
    pub const ACCENT: &str = "#306aff";
    pub const ACCENT_HOVER: &str = "#4da6ff";
    pub const ACCENT_RGB: (u8, u8, u8) = (48, 106, 255);

    pub const BG_BASE: &str = "#080a16";
    pub const BG_SURFACE: &str = "#0a0d1c";
    pub const BG_ELEVATED: &str = "#0e1226";
    pub const BG_BUTTON: &str = "#161c34";
    pub const BG_HOVER: &str = "#1e2545";

    pub const FG_PRIMARY: &str = "#dce6fa";
    pub const FG_SECONDARY: &str = "#8ca0c8";
    pub const FG_DIM: &str = "#647aaa";

    pub const POSITIVE: &str = "#50c878";
    pub const WARNING: &str = "#ffbe50";
    pub const ERROR: &str = "#ff6464";

    pub const BORDER: &str = "#1e2545";
    pub const BORDER_ACTIVE: &str = "#306aff";
}

pub fn bar_css() -> &'static str {
    include_str!("css/bar.css")
}

pub fn launcher_css() -> &'static str {
    include_str!("css/launcher.css")
}

pub fn notify_css() -> &'static str {
    include_str!("css/notify.css")
}

pub fn settings_css() -> &'static str {
    include_str!("css/settings.css")
}

pub fn quicksettings_css() -> &'static str {
    include_str!("css/quicksettings.css")
}
