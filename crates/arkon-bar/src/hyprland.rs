use gtk4::glib;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

fn socket_dir() -> Option<PathBuf> {
    let runtime = std::env::var("XDG_RUNTIME_DIR").ok()?;
    let instance = std::env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;
    Some(PathBuf::from(runtime).join("hypr").join(instance))
}

fn command_socket() -> Option<PathBuf> {
    socket_dir().map(|d| d.join(".socket.sock"))
}

fn event_socket() -> Option<PathBuf> {
    socket_dir().map(|d| d.join(".socket2.sock"))
}

pub fn dispatch(cmd: &str) {
    let Some(path) = command_socket() else {
        tracing::warn!("hyprland socket not found");
        return;
    };
    let full = format!("/dispatch {}", cmd);
    if let Ok(mut sock) = UnixStream::connect(&path) {
        let _ = sock.write_all(full.as_bytes());
        let mut buf = String::new();
        let _ = sock.read_to_string(&mut buf);
    }
}

fn query_json(cmd: &str) -> Option<String> {
    let path = command_socket()?;
    let mut sock = UnixStream::connect(&path).ok()?;
    sock.write_all(format!("j/{}", cmd).as_bytes()).ok()?;
    let mut buf = String::new();
    sock.read_to_string(&mut buf).ok()?;
    Some(buf)
}

fn parse_workspace_state() -> crate::workspaces::WorkspaceState {
    let active = query_json("activeworkspace")
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v["id"].as_u64())
        .unwrap_or(1) as usize;

    let occupied = query_json("workspaces")
        .and_then(|s| serde_json::from_str::<Vec<serde_json::Value>>(&s).ok())
        .map(|ws| {
            ws.iter()
                .filter_map(|w| w["id"].as_u64().map(|id| id as usize))
                .filter(|&id| id >= 1 && id <= 10)
                .collect()
        })
        .unwrap_or_default();

    crate::workspaces::WorkspaceState { active, occupied }
}

pub fn listen_workspaces(tx: glib::Sender<crate::workspaces::WorkspaceState>) {
    let _ = tx.send(parse_workspace_state());

    let Some(path) = event_socket() else {
        tracing::warn!("hyprland event socket not found");
        return;
    };

    loop {
        let sock = match UnixStream::connect(&path) {
            Ok(s) => s,
            Err(e) => {
                tracing::warn!(error = %e, "failed to connect to event socket, retrying");
                std::thread::sleep(std::time::Duration::from_secs(2));
                continue;
            }
        };

        let reader = BufReader::new(sock);
        for line in reader.lines() {
            let Ok(line) = line else { break };
            if line.starts_with("workspace>>")
                || line.starts_with("createworkspace>>")
                || line.starts_with("destroyworkspace>>")
                || line.starts_with("moveworkspace>>")
            {
                let state = parse_workspace_state();
                if tx.send(state).is_err() {
                    return;
                }
            }
        }

        tracing::info!("event socket disconnected, reconnecting");
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
}
