//! Locks the screen when the device in control goes, when that is turned on
//! here. Watched from the controller, so that every way a connection ends
//! counts, also a page that just vanishes.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::listener::Web;

/// How long it has to come back, after a network that was lost for a moment.
const GRACE: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct Leave {
    pub on: AtomicBool,
    /// A connection the person here ended: they are there.
    excused: Mutex<Option<String>>,
}

impl Leave {
    pub(super) fn excuse(&self, conn: Option<String>) {
        if conn.is_some() {
            *self.excused.lock().unwrap() = conn;
        }
    }

    #[cfg(test)]
    pub(super) fn excused(&self) -> Option<String> {
        self.excused.lock().unwrap().clone()
    }
}

/// What was seen of the control, one look after the other.
#[derive(Default)]
struct Seen {
    conn: Option<String>,
    gone: Option<Instant>,
}

impl Seen {
    /// `acting`: the connection that has control, not one that only looks.
    /// True: lock now.
    fn step(&mut self, acting: Option<String>, leave: &Leave, now: Instant) -> bool {
        if let Some(conn) = acting {
            (self.conn, self.gone) = (Some(conn), None);
            return false;
        }
        let Some(conn) = &self.conn else { return false };
        if leave.excused.lock().unwrap().as_ref() == Some(conn) {
            (self.conn, self.gone) = (None, None);
            return false;
        }
        if now.saturating_duration_since(*self.gone.get_or_insert(now)) < GRACE {
            return false;
        }
        (self.conn, self.gone) = (None, None);
        leave.on.load(Ordering::Relaxed)
    }
}

pub fn supported() -> bool {
    cfg!(target_os = "linux")
}

pub async fn run(web: Arc<Web>) {
    let mut seen = Seen::default();
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if seen.step(web.controller.acting_conn(), &web.leave, Instant::now()) {
            lock().await;
        }
    }
}

/// The desktop's own lock screen, asked for through logind: GNOME and KDE
/// answer it.
#[cfg(target_os = "linux")]
async fn lock() {
    // (A user service is in no session: the one with the screen is asked for.)
    let uid = unsafe { libc::geteuid() }.to_string();
    let display = loginctl(&["show-user", &uid, "--property=Display", "--value"]).await;
    let done = match display {
        Ok(session) if !session.is_empty() => loginctl(&["lock-session", &session]).await,
        Ok(_) => Err("no graphical session".into()),
        Err(e) => Err(e),
    };
    match done {
        Ok(_) => tracing::info!("Web: the device in control is gone: the screen was asked to lock"),
        Err(e) => tracing::warn!("Web: the screen could not be locked: {e}"),
    }
}

#[cfg(target_os = "linux")]
async fn loginctl(args: &[&str]) -> Result<String, String> {
    let run = tokio::process::Command::new("loginctl").args(args).stdin(std::process::Stdio::null()).kill_on_drop(true).output();
    let out = tokio::time::timeout(Duration::from_secs(10), run).await.map_err(|_| "loginctl did not answer".to_string())?.map_err(|e| format!("loginctl: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(not(target_os = "linux"))]
async fn lock() {}

#[cfg(test)]
mod tests {
    use super::*;

    fn on() -> Leave {
        let leave = Leave::default();
        leave.on.store(true, Ordering::Relaxed);
        leave
    }

    fn a() -> Option<String> {
        Some("a".into())
    }

    #[test]
    fn locks_once_after_the_device_in_control_is_gone() {
        let (leave, mut seen, t) = (on(), Seen::default(), Instant::now());
        let at = |s: u64| t + Duration::from_secs(s);
        assert!(!seen.step(None, &leave, at(0)), "nobody was there");
        assert!(!seen.step(None, &leave, at(60)));
        assert!(!seen.step(a(), &leave, at(61)));
        assert!(!seen.step(None, &leave, at(62)));
        assert!(!seen.step(None, &leave, at(71)), "it may come back");
        assert!(seen.step(None, &leave, at(72)));
        assert!(!seen.step(None, &leave, at(200)), "once");
    }

    #[test]
    fn coming_back_in_time_locks_nothing() {
        let (leave, mut seen, t) = (on(), Seen::default(), Instant::now());
        let at = |s: u64| t + Duration::from_secs(s);
        seen.step(a(), &leave, at(0));
        seen.step(None, &leave, at(1));
        seen.step(Some("b".into()), &leave, at(5));
        assert!(!seen.step(None, &leave, at(30)), "gone only now");
        assert!(seen.step(None, &leave, at(40)));
    }

    #[test]
    fn off_or_ended_by_the_person_here_locks_nothing() {
        let t = Instant::now();
        let later = t + Duration::from_secs(60);
        let (off, mut seen) = (Leave::default(), Seen::default());
        seen.step(a(), &off, t);
        seen.step(None, &off, t);
        assert!(!seen.step(None, &off, later));

        let (leave, mut seen) = (on(), Seen::default());
        seen.step(a(), &leave, t);
        leave.excuse(a());
        leave.excuse(None);
        assert!(!seen.step(None, &leave, t) && !seen.step(None, &leave, later));
        // The next one is not excused with it.
        seen.step(Some("b".into()), &leave, later);
        seen.step(None, &leave, later);
        assert!(seen.step(None, &leave, later + GRACE));
    }
}
