//! Errors the user has to see although there is no window to show them in.
//!
//! Started from the menu or at login, nobody reads standard error, so the
//! message is also sent as a desktop notification.

use std::collections::HashMap;
use std::sync::mpsc;
use std::time::Duration;

use zbus::zvariant::Value;

/// How long to wait for the notification service. A bus that has to start one
/// first, and can not, would otherwise keep a failed start running for minutes.
const TIMEOUT: Duration = Duration::from_secs(5);

/// Print `message` and show it as a notification that stays until dismissed.
pub fn error(message: &str) {
    eprintln!("volume11: {message}");

    let (done, result) = mpsc::channel();
    let body = escape(message);
    std::thread::spawn(move || done.send(notify(&body)));

    match result.recv_timeout(TIMEOUT) {
        Ok(Ok(())) => {}
        Ok(Err(error)) => eprintln!("volume11: could not show a notification: {error}"),
        Err(_) => eprintln!("volume11: the notification service did not answer"),
    }
}

fn notify(body: &str) -> zbus::Result<()> {
    let hints = HashMap::from([
        // Critical: not hidden by "do not disturb" and not timed out.
        ("urgency", Value::U8(2)),
        ("desktop-entry", Value::from("volume11")),
    ]);

    zbus::blocking::Connection::session()?.call_method(
        Some("org.freedesktop.Notifications"),
        "/org/freedesktop/Notifications",
        Some("org.freedesktop.Notifications"),
        "Notify",
        &(
            "Volume11",
            0u32,
            "volume11",
            "Volume11 could not start",
            body,
            Vec::<&str>::new(),
            hints,
            0i32,
        ),
    )?;
    Ok(())
}

/// Notification bodies may be read as markup.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markup_in_a_message_is_shown_literally() {
        assert_eq!(escape("a <b> & c"), "a &lt;b&gt; &amp; c");
    }
}
