//! Logika notifikasi murni: DND, dedupe, dan keputusan kirim.
//!
//! Tidak memanggil API OS; app yang menerjemahkan `Decision::Deliver`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Notification {
    pub service_id: String,
    pub title: String,
    pub body: String,
    pub tag: Option<String>,
    pub at_ms: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Deliver,
    SuppressedDnd,
    Duplicate,
}

pub struct NotificationHub {
    dnd: bool,
    window_ms: i64,
    recent: HashMap<(String, String), i64>,
}

impl NotificationHub {
    pub fn new(window_ms: i64) -> Self {
        Self {
            dnd: false,
            window_ms: window_ms.max(0),
            recent: HashMap::new(),
        }
    }

    pub fn dnd(&self) -> bool {
        self.dnd
    }

    pub fn set_dnd(&mut self, enabled: bool) {
        self.dnd = enabled;
    }

    pub fn submit(&mut self, notification: &Notification) -> Decision {
        if self.dnd {
            return Decision::SuppressedDnd;
        }

        let key = dedupe_key(notification);
        let now = notification.at_ms;
        self.recent
            .retain(|_, at| now.saturating_sub(*at) < self.window_ms);

        if let Some(previous) = self.recent.get(&key) {
            if now.saturating_sub(*previous) < self.window_ms {
                return Decision::Duplicate;
            }
        }

        self.recent.insert(key, now);
        Decision::Deliver
    }
}

fn dedupe_key(notification: &Notification) -> (String, String) {
    let discriminator = notification
        .tag
        .clone()
        .unwrap_or_else(|| format!("{}\u{1f}{}", notification.title, notification.body));
    (notification.service_id.clone(), discriminator)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notification(at_ms: i64, tag: Option<&str>) -> Notification {
        Notification {
            service_id: "whatsapp".into(),
            title: "Pesan baru".into(),
            body: "Halo".into(),
            tag: tag.map(str::to_owned),
            at_ms,
        }
    }

    #[test]
    fn delivers_when_dnd_off() {
        let mut hub = NotificationHub::new(2_000);
        assert_eq!(hub.submit(&notification(1_000, None)), Decision::Deliver);
    }

    #[test]
    fn suppresses_when_dnd_on() {
        let mut hub = NotificationHub::new(2_000);
        hub.set_dnd(true);
        assert_eq!(
            hub.submit(&notification(1_000, None)),
            Decision::SuppressedDnd
        );
    }

    #[test]
    fn dedupes_within_window() {
        let mut hub = NotificationHub::new(2_000);
        assert_eq!(
            hub.submit(&notification(1_000, Some("msg-1"))),
            Decision::Deliver
        );
        assert_eq!(
            hub.submit(&notification(1_500, Some("msg-1"))),
            Decision::Duplicate
        );
    }

    #[test]
    fn delivers_again_after_window() {
        let mut hub = NotificationHub::new(2_000);
        assert_eq!(
            hub.submit(&notification(1_000, Some("msg-1"))),
            Decision::Deliver
        );
        assert_eq!(
            hub.submit(&notification(3_100, Some("msg-1"))),
            Decision::Deliver
        );
    }

    #[test]
    fn different_services_do_not_dedupe() {
        let mut hub = NotificationHub::new(2_000);
        let mut other = notification(1_100, Some("msg-1"));
        other.service_id = "slack".into();
        assert_eq!(
            hub.submit(&notification(1_000, Some("msg-1"))),
            Decision::Deliver
        );
        assert_eq!(hub.submit(&other), Decision::Deliver);
    }
}
