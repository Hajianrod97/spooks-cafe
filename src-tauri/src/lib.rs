mod alerts;
mod app_nap;
mod db;
mod error;
// Mac only: see the export buttons in SessionsDialog.tsx for why the phone has none.
#[cfg(desktop)]
mod export;
mod music;
mod progress;
mod report;
mod scene;
mod sessions;
mod settings;
mod shop;
mod tasks;
mod timer;
mod todos;
// A phone has no menu bar, so it gets a stand-in with the same surface (see tray_mobile.rs).
#[cfg(desktop)]
mod tray;
#[cfg(mobile)]
#[path = "tray_mobile.rs"]
mod tray;

#[cfg(desktop)]
use tauri::{AppHandle, Emitter, WindowEvent};
use tauri::{Manager, RunEvent};
#[cfg(desktop)]
use tauri_plugin_window_state::StateFlags;

pub const MAIN_WINDOW: &str = "main";

// The three window helpers below hide and show the window from the menu bar, which a phone
// doesn't have: Android shows the one window itself and reports visibility to the page.

/// Tells the page whether its window is on screen, so the scene can stop animating while
/// hidden. `show_main_window` and the close handler are the only places it's shown or hidden.
#[cfg(desktop)]
fn announce_visible(app: &AppHandle, visible: bool) {
    let _ = app.emit_to(MAIN_WINDOW, "window-visible", visible);
}

/// Menu-bar-only while the window is hidden; a regular app (Dock icon, ⌘-Tab) while it's open.
#[cfg(desktop)]
fn set_dock_visible(app: &AppHandle, visible: bool) {
    #[cfg(target_os = "macos")]
    {
        let policy = if visible { tauri::ActivationPolicy::Regular } else { tauri::ActivationPolicy::Accessory };
        let _ = app.set_activation_policy(policy);
    }
}

#[cfg(desktop)]
pub fn show_main_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    set_dock_visible(app, true);
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
    announce_visible(app, true);
}

// The plugin serves WebDriver with no authentication: never in a release, and never on Android,
// where it listens on every network interface and the phone dev session runs on shared Wi-Fi.
#[cfg(all(feature = "webdriver", any(not(debug_assertions), target_os = "android")))]
compile_error!(
    "the `webdriver` feature is for desktop debug builds only (it serves an unauthenticated automation port)"
);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default().plugin(tauri_plugin_notification::init());

    // The login item, remembered window geometry and close-to-hide are desktop ideas: on a phone
    // the OS owns the one window.
    #[cfg(desktop)]
    let builder = builder
        // Only export uses it, to show the file in Finder.
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![settings::HIDDEN_ARG]),
        ))
        // Remembers the main window's size and position across launches. Not its visibility:
        // `setup` decides whether to show it (hidden when launched at login).
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION)
                .with_filter(|label| label == MAIN_WINDOW)
                .build(),
        )
        // Closing the window only hides it; the timer keeps running in the menu bar.
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == MAIN_WINDOW {
                    api.prevent_close();
                    let _ = window.hide();
                    set_dock_visible(window.app_handle(), false);
                    announce_visible(window.app_handle(), false);
                }
            }
        });

    // A feature, not `cfg(debug_assertions)`: cargo resolves target-cfg dependencies without the
    // profile, and a feature keeps the user's own `tauri dev` free of an open port. Only the
    // verify-lofi-focus skill turns it on.
    #[cfg(feature = "webdriver")]
    let builder = builder.plugin(tauri_plugin_webdriver::init());

    builder
        .setup(|app| {
            let db = db::open(app.handle())?;
            let timer = timer::restore(&db)?;
            app.manage(db);
            app.manage(timer);
            #[cfg(target_os = "android")]
            alerts::create_channel(app.handle());
            timer::schedule_alerts(app.handle());
            app.manage(music::restore(app.state::<db::Db>().inner())?);
            app.manage(tray::TrayState::default());
            tray::create(app.handle())?;
            timer::spawn_ticker(app.handle().clone());
            music::spawn_watcher(app.handle().clone());
            settings::apply_saved(app.handle())?;
            // The desktop window starts hidden (tauri.conf.json), so a login launch never flashes
            // it. The phone's window is visible from the start (tauri.android.conf.json).
            #[cfg(desktop)]
            {
                if std::env::args().any(|a| a == settings::HIDDEN_ARG) {
                    set_dock_visible(app.handle(), false);
                } else {
                    show_main_window(app.handle());
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            alerts::notification_permission,
            alerts::request_notification_permission,
            tasks::list_tasks,
            tasks::create_task,
            tasks::update_task,
            tasks::archive_task,
            progress::weekly_progress,
            report::report_week,
            report::trends::report_trends,
            #[cfg(desktop)]
            export::export_data,
            music::get_music,
            music::set_music_playing,
            music::set_music_volume,
            music::set_music_source,
            music::set_music_service,
            music::set_spotify_link,
            music::music_skip,
            music::youtube_sign_in,
            music::youtube_signed_in,
            music::youtube_thumbnail,
            scene::get_scene,
            scene::set_scene,
            sessions::week_sessions,
            sessions::latest_session,
            sessions::update_session,
            sessions::delete_session,
            shop::get_shop,
            shop::buy_item,
            shop::wear_hat,
            shop::place_item,
            settings::get_settings,
            settings::update_settings,
            timer::get_timer,
            timer::start_focus,
            timer::pause,
            timer::resume,
            timer::discard,
            timer::skip_break,
            todos::list_todos,
            todos::add_todo,
            todos::set_todo_done,
            todos::delete_todo,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| match event {
            RunEvent::Exit => timer::save_on_exit(app),
            // Clicking the Dock icon while the window is hidden brings it back.
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => show_main_window(app),
            _ => {}
        });
}
