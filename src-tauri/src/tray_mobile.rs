//! Stands in for `tray.rs` on a phone, which has no menu bar. It keeps the same surface, so the
//! callers (`timer`, `tasks`, `music`, `lib`) don't need a `cfg` each. Phase-end alerts on Android
//! come from a scheduled notification instead (v0.8, step 8b).

use tauri::AppHandle;

use crate::timer::Snapshot;

#[derive(Default)]
pub struct TrayState;

pub fn create(_app: &AppHandle) -> tauri::Result<()> {
    Ok(())
}

pub fn update(_app: &AppHandle, _snapshot: &Snapshot) {}

pub fn refresh(_app: &AppHandle) {}
