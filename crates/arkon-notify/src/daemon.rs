use gtk4::glib;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use zbus::{interface, ConnectionBuilder};

static NEXT_ID: AtomicU32 = AtomicU32::new(1);

#[derive(Clone, Debug)]
pub struct Notification {
    pub id: u32,
    pub app_name: String,
    pub summary: String,
    pub body: String,
    pub app_icon: String,
    pub actions: Vec<String>,
    pub urgency: Urgency,
    pub timeout: i32,
    pub category: Option<String>,
    pub desktop_entry: Option<String>,
    pub image_path: Option<String>,
    pub progress: Option<i32>,
    pub is_media: bool,
}

#[derive(Clone, Debug)]
pub enum Urgency {
    Low,
    Normal,
    Critical,
}

struct NotificationServer {
    tx: glib::Sender<Notification>,
}

#[interface(name = "org.freedesktop.Notifications")]
impl NotificationServer {
    fn get_capabilities(&self) -> Vec<String> {
        vec![
            "body".into(),
            "body-markup".into(),
            "actions".into(),
            "icon-static".into(),
            "persistence".into(),
        ]
    }

    #[allow(clippy::too_many_arguments)]
    fn notify(
        &self,
        app_name: &str,
        replaces_id: u32,
        app_icon: &str,
        summary: &str,
        body: &str,
        actions: Vec<String>,
        hints: HashMap<String, zbus::zvariant::OwnedValue>,
        expire_timeout: i32,
    ) -> u32 {
        let id = if replaces_id > 0 {
            replaces_id
        } else {
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        };

        let urgency = hints
            .get("urgency")
            .and_then(|v| <u8>::try_from(v).ok())
            .map(|u| match u {
                0 => Urgency::Low,
                2 => Urgency::Critical,
                _ => Urgency::Normal,
            })
            .unwrap_or(Urgency::Normal);

        let category = hints
            .get("category")
            .and_then(|v| String::try_from(v.clone()).ok());

        let desktop_entry = hints
            .get("desktop-entry")
            .and_then(|v| String::try_from(v.clone()).ok());

        let image_path = hints
            .get("image-path")
            .and_then(|v| String::try_from(v.clone()).ok());

        let progress = hints
            .get("value")
            .and_then(|v| <i32>::try_from(v).ok());

        let is_media = category.as_deref() == Some("x-gnome.music")
            || category.as_deref() == Some("music")
            || desktop_entry.as_deref().map(|e| {
                e.contains("spotify") || e.contains("firefox") || e.contains("chromium")
                    || e.contains("vlc") || e.contains("rhythmbox") || e.contains("lollypop")
                    || e.contains("amberol") || e.contains("elisa")
            }).unwrap_or(false)
            || app_name.to_lowercase().contains("spotify")
            || app_name.to_lowercase().contains("music");

        let notif = Notification {
            id,
            app_name: app_name.into(),
            summary: summary.into(),
            body: body.into(),
            app_icon: app_icon.into(),
            actions,
            urgency,
            timeout: expire_timeout,
            category,
            desktop_entry,
            image_path,
            progress,
            is_media,
        };

        tracing::info!(
            id,
            app = %notif.app_name,
            summary = %notif.summary,
            "notification received"
        );

        let _ = self.tx.send(notif);
        id
    }

    fn close_notification(&self, _id: u32) {}

    fn get_server_information(&self) -> (String, String, String, String) {
        (
            "arkon-notify".into(),
            "ARKON".into(),
            env!("CARGO_PKG_VERSION").into(),
            "1.2".into(),
        )
    }
}

pub async fn run_server(tx: glib::Sender<Notification>) {
    let server = NotificationServer { tx };

    let conn = ConnectionBuilder::session()
        .expect("D-Bus session connection")
        .name("org.freedesktop.Notifications")
        .expect("claim notification bus name")
        .serve_at("/org/freedesktop/Notifications", server)
        .expect("serve notification interface")
        .build()
        .await
        .expect("build D-Bus connection");

    tracing::info!("notification D-Bus server running");

    std::future::pending::<()>().await;
    drop(conn);
}
