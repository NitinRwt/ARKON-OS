use gtk4::prelude::*;
use gtk4::glib;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
pub struct MediaState {
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub has_media: bool,
    pub bus_name: String,
}

pub struct MediaWidget {
    pub container: gtk4::Box,
}

impl MediaWidget {
    pub fn new() -> Self {
        let container = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
        container.add_css_class("media-widget");
        container.set_visible(false);

        let art_label = gtk4::Label::new(Some("\u{266b}"));
        art_label.add_css_class("media-icon");
        container.append(&art_label);

        let info_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        info_box.add_css_class("media-info");

        let title_label = gtk4::Label::new(None);
        title_label.add_css_class("media-title");
        title_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        title_label.set_max_width_chars(28);
        title_label.set_xalign(0.0);
        info_box.append(&title_label);

        let artist_label = gtk4::Label::new(None);
        artist_label.add_css_class("media-artist");
        artist_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        artist_label.set_max_width_chars(28);
        artist_label.set_xalign(0.0);
        info_box.append(&artist_label);

        container.append(&info_box);

        let controls = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
        controls.add_css_class("media-controls");

        let prev_btn = gtk4::Button::with_label("\u{23ee}");
        prev_btn.add_css_class("media-btn");
        prev_btn.set_tooltip_text(Some("Previous"));
        controls.append(&prev_btn);

        let play_btn = gtk4::Button::with_label("\u{23ef}");
        play_btn.add_css_class("media-btn");
        play_btn.add_css_class("media-play");
        play_btn.set_tooltip_text(Some("Play / Pause"));
        controls.append(&play_btn);

        let next_btn = gtk4::Button::with_label("\u{23ed}");
        next_btn.add_css_class("media-btn");
        next_btn.set_tooltip_text(Some("Next"));
        controls.append(&next_btn);

        container.append(&controls);

        let shared = Arc::new(Mutex::new(MediaState::default()));
        let (tx, rx) = glib::MainContext::channel(glib::Priority::DEFAULT);

        std::thread::spawn({
            let shared = shared.clone();
            let tx = tx.clone();
            move || {
                if let Err(e) = mpris_watcher(shared, tx) {
                    tracing::warn!("MPRIS watcher exited: {e}");
                }
            }
        });

        let bus_name: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));

        {
            let container = container.clone();
            let title_label = title_label.clone();
            let artist_label = artist_label.clone();
            let play_btn = play_btn.clone();
            let bus_name = bus_name.clone();

            rx.attach(None, move |state: MediaState| {
                container.set_visible(state.has_media);
                title_label.set_text(&state.title);
                artist_label.set_text(&state.artist);
                play_btn.set_label(if state.playing { "\u{23f8}" } else { "\u{25b6}" });
                *bus_name.borrow_mut() = state.bus_name.clone();
                glib::ControlFlow::Continue
            });
        }

        {
            let bus = bus_name.clone();
            prev_btn.connect_clicked(move |_| {
                let name = bus.borrow().clone();
                if !name.is_empty() {
                    mpris_command(&name, "Previous");
                }
            });
        }
        {
            let bus = bus_name.clone();
            play_btn.connect_clicked(move |_| {
                let name = bus.borrow().clone();
                if !name.is_empty() {
                    mpris_command(&name, "PlayPause");
                }
            });
        }
        {
            let bus = bus_name.clone();
            next_btn.connect_clicked(move |_| {
                let name = bus.borrow().clone();
                if !name.is_empty() {
                    mpris_command(&name, "Next");
                }
            });
        }

        Self { container }
    }
}

fn mpris_command(bus_name: &str, method: &str) {
    let bus = bus_name.to_string();
    let method = method.to_string();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build();
        if let Ok(rt) = rt {
            rt.block_on(async {
                let conn = match zbus::Connection::session().await {
                    Ok(c) => c,
                    Err(_) => return,
                };
                let _ = conn
                    .call_method(
                        Some(bus.as_str()),
                        "/org/mpris/MediaPlayer2",
                        Some("org.mpris.MediaPlayer2.Player"),
                        &method,
                        &(),
                    )
                    .await;
            });
        }
    });
}

fn mpris_watcher(
    shared: Arc<Mutex<MediaState>>,
    tx: glib::Sender<MediaState>,
) -> Result<(), Box<dyn std::error::Error>> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;

    rt.block_on(async {
        let conn = zbus::Connection::session().await?;

        loop {
            let state = query_active_player(&conn).await.unwrap_or_default();

            {
                let mut lock = shared.lock().unwrap();
                *lock = state.clone();
            }
            let _ = tx.send(state);

            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        }
    })
}

async fn query_active_player(conn: &zbus::Connection) -> Option<MediaState> {
    let reply = conn
        .call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "ListNames",
            &(),
        )
        .await
        .ok()?;

    let names: Vec<String> = reply.body().deserialize().ok()?;

    let mut best: Option<MediaState> = None;

    for name in &names {
        if !name.starts_with("org.mpris.MediaPlayer2.") {
            continue;
        }
        if let Some(state) = query_player(conn, name).await {
            if state.playing {
                return Some(state);
            }
            if best.is_none() {
                best = Some(state);
            }
        }
    }

    best
}

async fn query_player(conn: &zbus::Connection, bus_name: &str) -> Option<MediaState> {
    let reply = conn
        .call_method(
            Some(bus_name),
            "/org/mpris/MediaPlayer2",
            Some("org.freedesktop.DBus.Properties"),
            "GetAll",
            &("org.mpris.MediaPlayer2.Player",),
        )
        .await
        .ok()?;

    let props: HashMap<String, zbus::zvariant::OwnedValue> =
        reply.body().deserialize().ok()?;

    let status = props.get("PlaybackStatus")
        .and_then(|v| <String>::try_from(v.clone()).ok())
        .unwrap_or_default();

    let playing = status == "Playing";

    let (title, artist) = extract_track_info(&props);

    let has_media = !title.is_empty();

    Some(MediaState {
        title,
        artist,
        playing,
        has_media,
        bus_name: bus_name.to_string(),
    })
}

fn extract_track_info(props: &HashMap<String, zbus::zvariant::OwnedValue>) -> (String, String) {
    let metadata = match props.get("Metadata") {
        Some(v) => v,
        None => return (String::new(), String::new()),
    };

    let dict: HashMap<String, zbus::zvariant::OwnedValue> =
        match metadata.clone().try_into() {
            Ok(d) => d,
            Err(_) => return (String::new(), String::new()),
        };

    let title = dict
        .get("xesam:title")
        .and_then(|v| <String>::try_from(v.clone()).ok())
        .unwrap_or_default();

    let artist = dict
        .get("xesam:artist")
        .and_then(|v| {
            // xesam:artist is as (array of strings)
            let arr: Result<Vec<String>, _> = v.clone().try_into();
            if let Ok(artists) = arr {
                Some(artists.join(", "))
            } else {
                // fallback: single string
                <String>::try_from(v.clone()).ok()
            }
        })
        .unwrap_or_default();

    (title, artist)
}
