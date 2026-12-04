use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct DesktopEntry {
    pub name: String,
    pub exec: String,
    pub icon: String,
    pub categories: Vec<String>,
    pub comment: String,
    pub terminal: bool,
    pub no_display: bool,
    pub path: PathBuf,
}

pub fn scan_applications() -> Vec<DesktopEntry> {
    let dirs = application_dirs();
    let mut entries = Vec::new();
    let mut seen = HashMap::new();

    for dir in &dirs {
        if let Ok(rd) = fs::read_dir(dir) {
            for entry in rd.flatten() {
                let path = entry.path();
                if path.extension().map(|e| e == "desktop").unwrap_or(false) {
                    if let Some(de) = parse_desktop_file(&path) {
                        if !de.no_display && !de.exec.is_empty() {
                            let key = de.name.clone();
                            if !seen.contains_key(&key) {
                                seen.insert(key, entries.len());
                                entries.push(de);
                            }
                        }
                    }
                }
            }
        }
    }

    entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    entries
}

fn application_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    if let Ok(data_dirs) = std::env::var("XDG_DATA_DIRS") {
        for d in data_dirs.split(':') {
            dirs.push(PathBuf::from(d).join("applications"));
        }
    }

    dirs.push(PathBuf::from("/usr/share/applications"));
    dirs.push(PathBuf::from("/usr/local/share/applications"));

    if let Ok(home) = std::env::var("HOME") {
        dirs.push(PathBuf::from(home).join(".local/share/applications"));
    }

    dirs
}

fn parse_desktop_file(path: &Path) -> Option<DesktopEntry> {
    let content = fs::read_to_string(path).ok()?;
    let mut in_desktop_entry = false;
    let mut fields: HashMap<String, String> = HashMap::new();

    for line in content.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_desktop_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_desktop_entry {
            continue;
        }
        if let Some((key, val)) = line.split_once('=') {
            let key = key.trim();
            // Skip localized keys
            if key.contains('[') {
                continue;
            }
            fields.insert(key.to_string(), val.trim().to_string());
        }
    }

    if fields.get("Type").map(|t| t.as_str()) != Some("Application") {
        return None;
    }

    let name = fields.get("Name")?.clone();
    let exec = fields
        .get("Exec")
        .cloned()
        .unwrap_or_default()
        // Strip field codes
        .replace("%f", "")
        .replace("%F", "")
        .replace("%u", "")
        .replace("%U", "")
        .trim()
        .to_string();
    let icon = fields.get("Icon").cloned().unwrap_or_default();
    let categories = fields
        .get("Categories")
        .map(|c| c.split(';').filter(|s| !s.is_empty()).map(String::from).collect())
        .unwrap_or_default();
    let comment = fields.get("Comment").cloned().unwrap_or_default();
    let terminal = fields.get("Terminal").map(|v| v == "true").unwrap_or(false);
    let no_display = fields.get("NoDisplay").map(|v| v == "true").unwrap_or(false);

    Some(DesktopEntry {
        name,
        exec,
        icon,
        categories,
        comment,
        terminal,
        no_display,
        path: path.to_owned(),
    })
}
