use std::sync::Mutex;

use rusqlite::Connection;
use tauri::{AppHandle, Manager};

use crate::error::Result;

pub struct Db(pub Mutex<Connection>);

/// Dev builds get their own file, so test runs (and `npm run db:clear-sessions`) never touch real history.
const FILE_NAME: &str = if cfg!(debug_assertions) { "lofi-focus-dev.db" } else { "lofi-focus.db" };

// Append-only: never edit a migration that has shipped; add a new one.
const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_init.sql"),
    include_str!("../migrations/002_timer_state.sql"),
    include_str!("../migrations/003_preferences.sql"),
    include_str!("../migrations/004_music.sql"),
    include_str!("../migrations/005_spotify.sql"),
    include_str!("../migrations/006_scene.sql"),
    include_str!("../migrations/007_scene_place.sql"),
    include_str!("../migrations/008_todos.sql"),
    include_str!("../migrations/009_todo_ticks.sql"),
    include_str!("../migrations/010_week_targets.sql"),
    include_str!("../migrations/011_shop.sql"),
    include_str!("../migrations/012_timer_ends_at.sql"),
];

/// Where the database file lives.
#[cfg(desktop)]
fn data_dir(app: &AppHandle) -> Result<std::path::PathBuf> {
    // The app was called Lofi Focus when this folder was created. It keeps that name so a
    // rename never strands existing data.
    // The verify skill isolates its run by pointing `$HOME` elsewhere, which only works while this
    // path follows `$HOME` (the resolver reads it). Change this and `doctor.sh` fails on purpose.
    Ok(app.path().data_dir()?.join("Lofi Focus"))
}

/// Where the database file lives. Android gives each app its own private folder, and it's the
/// only place the app can write.
#[cfg(mobile)]
fn data_dir(app: &AppHandle) -> Result<std::path::PathBuf> {
    Ok(app.path().app_data_dir()?)
}

pub fn open(app: &AppHandle) -> Result<Db> {
    let dir = data_dir(app)?;
    std::fs::create_dir_all(&dir)?;

    let mut conn = Connection::open(dir.join(FILE_NAME))?;
    conn.pragma_update(None, "foreign_keys", true)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    migrate(&mut conn)?;
    Ok(Db(Mutex::new(conn)))
}

pub(crate) fn migrate(conn: &mut Connection) -> Result<()> {
    migrate_to(conn, MIGRATIONS.len())
}

/// Runs the migrations up to and including number `target`; tests use it to stop part-way.
pub(crate) fn migrate_to(conn: &mut Connection, target: usize) -> Result<()> {
    let applied: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    for (i, sql) in MIGRATIONS.iter().enumerate().take(target).skip(applied as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", i as i64 + 1)?;
        tx.commit()?;
    }
    Ok(())
}
