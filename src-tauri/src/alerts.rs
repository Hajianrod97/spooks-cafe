#[cfg(desktop)]
use std::process::Command;

use tauri::plugin::PermissionState;
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;
#[cfg(any(mobile, test))]
use tauri_plugin_notification::Schedule;

use crate::timer::Upcoming;

#[cfg(desktop)]
const CHIME: &str = "/System/Library/Sounds/Glass.aiff";
#[cfg(desktop)]
const CHIME_VOLUME: &str = "0.5";

/// The phone's notification channel. Android fixes a channel's sound when it is created, so a
/// different chime later needs a new id.
#[cfg(target_os = "android")]
const CHANNEL: &str = "phase-end";

/// What the user is told when a phase ends on its own.
#[derive(Debug, PartialEq)]
pub enum Alert {
    FocusDone { break_minutes: i64, long: bool },
    BreakOver,
}

fn message(alert: &Alert) -> (&'static str, String) {
    match alert {
        Alert::FocusDone { break_minutes, long } => {
            let kind = if *long { "long break" } else { "break" };
            ("Focus done", format!("{break_minutes} min {kind}"))
        }
        Alert::BreakOver => ("Break over", "Ready when you are".to_string()),
    }
}

/// Fixed ids, so the next `schedule` can cancel what the last one left pending.
#[cfg_attr(desktop, allow(dead_code))]
fn notification_id(alert: &Alert) -> i32 {
    match alert {
        Alert::FocusDone { .. } => 1,
        Alert::BreakOver => 2,
    }
}

/// Posts a notification and plays the chime (if enabled). Call without holding the timer lock.
pub fn fire(app: &AppHandle, alert: Alert) {
    // On the phone the notification was scheduled ahead of time (see `schedule`), so it sounds
    // even if Android killed the app. Posting here as well would alert twice.
    #[cfg(mobile)]
    let _ = (app, alert);
    #[cfg(desktop)]
    {
        let (title, body) = message(&alert);
        // Silent on purpose: macOS mutes notification sounds under Focus modes, so the chime is ours.
        if let Err(e) = app.notification().builder().title(title).body(body).show() {
            eprintln!("notification failed: {e}");
        }
        if crate::settings::chime_enabled(app) {
            chime();
        }
    }
}

/// Plays through `afplay` (ships with macOS) on its own thread, which also reaps the process.
#[cfg(desktop)]
fn chime() {
    std::thread::spawn(|| match Command::new("afplay").args(["-v", CHIME_VOLUME, CHIME]).status() {
        Ok(status) if !status.success() => eprintln!("chime failed: afplay {status}"),
        Err(e) => eprintln!("chime failed: {e}"),
        Ok(_) => {}
    });
}

/// The plugin takes a `time` crate date, which this project doesn't depend on, but the schedule
/// deserializes from JSON, so an ISO-8601 string builds it.
#[cfg(any(mobile, test))]
fn schedule_at(when: chrono::DateTime<chrono::Local>) -> Result<Schedule, serde_json::Error> {
    let date = when.with_timezone(&chrono::Utc).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    // Doze would otherwise hold the alert back until the phone wakes; this is the point of it.
    serde_json::from_value(serde_json::json!({ "at": { "date": date, "allowWhileIdle": true } }))
}

/// The phone: makes the pending alerts exactly `upcoming`, replacing any scheduled before. The OS
/// holds them, so they sound with the screen off or the app killed. The Mac fires alerts live
/// from the ticker instead, so there it does nothing.
pub fn schedule(app: &AppHandle, upcoming: Vec<Upcoming>) {
    #[cfg(desktop)]
    let _ = (app, upcoming);
    #[cfg(mobile)]
    {
        let notifications = app.notification();
        // Every action reschedules from scratch: pause, discard and skip leave nothing pending.
        if let Err(e) = notifications.cancel(vec![
            notification_id(&Alert::FocusDone { break_minutes: 0, long: false }),
            notification_id(&Alert::BreakOver),
        ]) {
            eprintln!("cancelling scheduled alerts failed: {e}");
        }
        for Upcoming { at, alert } in upcoming {
            let (title, body) = message(&alert);
            let scheduled = schedule_at(at).map_err(|e| e.to_string()).and_then(|schedule| {
                let builder = notifications.builder().id(notification_id(&alert)).title(title).body(body);
                #[cfg(target_os = "android")]
                let builder = builder.channel_id(CHANNEL);
                builder.schedule(schedule).show().map_err(|e| e.to_string())
            });
            if let Err(e) = scheduled {
                eprintln!("scheduling an alert for {at} failed: {e}");
            }
        }
    }
}

/// The three answers the page cares about. Android's "ask again with a reason" is still a question.
fn permission_name(state: PermissionState) -> &'static str {
    match state {
        PermissionState::Granted => "granted",
        PermissionState::Denied => "denied",
        PermissionState::Prompt | PermissionState::PromptWithRationale => "prompt",
    }
}

/// Whether alerts may be shown, without asking. The Mac never needs the answer, so only the
/// phone's page calls this.
#[tauri::command]
pub fn notification_permission(app: AppHandle) -> crate::error::Result<&'static str> {
    let state = app.notification().permission_state().map_err(|e| crate::error::Error::External(e.to_string()))?;
    Ok(permission_name(state))
}

/// Shows Android's permission dialog and waits for the answer. `async` so it runs off the main
/// thread: the dialog needs that thread free to appear, and this call blocks until it's answered.
#[tauri::command]
pub async fn request_notification_permission(app: AppHandle) -> crate::error::Result<&'static str> {
    let state = app.notification().request_permission().map_err(|e| crate::error::Error::External(e.to_string()))?;
    Ok(permission_name(state))
}

/// Android only: creates the channel the scheduled alerts post to, with the app's own chime and
/// vibration. Creating it again is harmless, so it runs at every launch.
#[cfg(target_os = "android")]
pub fn create_channel(app: &AppHandle) {
    use tauri_plugin_notification::{Channel, Importance};

    let channel = Channel::builder(CHANNEL, "Focus and break endings")
        .description("Rings when a focus block or a break ends")
        .importance(Importance::High)
        .vibration(true)
        // res/raw/chime.wav, written by design/chime/build.mjs.
        .sound("chime")
        .build();
    if let Err(e) = app.notification().create_channel(channel) {
        eprintln!("creating the alert channel failed: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_done_names_the_break_that_follows() {
        let short = message(&Alert::FocusDone { break_minutes: 5, long: false });
        assert_eq!(short, ("Focus done", "5 min break".to_string()));
        let long = message(&Alert::FocusDone { break_minutes: 15, long: true });
        assert_eq!(long, ("Focus done", "15 min long break".to_string()));
    }

    #[test]
    fn break_over_invites_the_next_block() {
        assert_eq!(message(&Alert::BreakOver), ("Break over", "Ready when you are".to_string()));
    }

    #[test]
    fn a_local_time_becomes_an_at_schedule_that_may_fire_while_idle() {
        use chrono::TimeZone;
        let when = chrono::Local.with_ymd_and_hms(2026, 12, 10, 10, 25, 0).unwrap();
        let schedule = schedule_at(when).unwrap();
        let Schedule::At { date, allow_while_idle, repeating } = schedule else {
            panic!("expected an At schedule");
        };
        assert_eq!(date.unix_timestamp(), when.timestamp());
        assert!(allow_while_idle && !repeating);
    }

    #[test]
    fn ask_again_with_a_reason_still_counts_as_a_question() {
        assert_eq!(permission_name(PermissionState::Granted), "granted");
        assert_eq!(permission_name(PermissionState::Denied), "denied");
        assert_eq!(permission_name(PermissionState::Prompt), "prompt");
        assert_eq!(permission_name(PermissionState::PromptWithRationale), "prompt");
    }

    #[test]
    fn each_alert_has_its_own_notification_id() {
        let focus = notification_id(&Alert::FocusDone { break_minutes: 5, long: false });
        assert_ne!(focus, notification_id(&Alert::BreakOver));
        // The id doesn't depend on the break's details, so a reschedule replaces the old one.
        assert_eq!(focus, notification_id(&Alert::FocusDone { break_minutes: 15, long: true }));
    }
}
