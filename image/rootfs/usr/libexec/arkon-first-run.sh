#!/usr/bin/env bash
# Runs once on first ARKON Shell login to apply initial settings.
set -euo pipefail

MARKER="${HOME}/.config/arkon-first-run"
[[ -f "${MARKER}" ]] && exit 0

# Ensure Hyprland config directory exists
mkdir -p "${HOME}/.config/hypr"

# If arkon-session hasn't generated a config yet, copy the system default
if [[ ! -f "${HOME}/.config/hypr/hyprland.conf" ]]; then
    cp /etc/skel/.config/hypr/hyprland.conf "${HOME}/.config/hypr/hyprland.conf"
fi

# Set GTK theme to dark
mkdir -p "${HOME}/.config/gtk-4.0"
cat > "${HOME}/.config/gtk-4.0/settings.ini" << 'EOF'
[Settings]
gtk-application-prefer-dark-theme=1
gtk-icon-theme-name=Papirus-Dark
EOF

mkdir -p "${HOME}/.config/gtk-3.0"
cat > "${HOME}/.config/gtk-3.0/settings.ini" << 'EOF'
[Settings]
gtk-application-prefer-dark-theme=1
gtk-icon-theme-name=Papirus-Dark
gtk-font-name=Noto Sans 10
EOF

# Set cursor theme
mkdir -p "${HOME}/.icons/default"
cat > "${HOME}/.icons/default/index.theme" << 'EOF'
[Icon Theme]
Inherits=Adwaita
EOF

# Enable Flatpak Flathub repo for the user (if not already present)
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo 2>/dev/null || true

# Mark done
touch "${MARKER}"
