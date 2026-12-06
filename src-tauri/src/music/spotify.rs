//! Controls the Spotify desktop app through its AppleScript dictionary: no Spotify developer
//! account or OAuth, and playback (Premium, no ads) stays in Spotify itself. macOS asks once
//! for permission to control Spotify (Privacy & Security → Automation).

use std::path::Path;
use std::process::Command;
use std::sync::Mutex;
use std::time::Duration;

use super::{MusicSnapshot, Service};
use crate::error::{Error, Result};

pub(super) const POLL: Duration = Duration::from_secs(3);

/// The link we last started, so Play resumes it instead of restarting it from the top.
static STARTED: Mutex<Option<String>> = Mutex::new(None);

#[derive(Debug, PartialEq)]
pub(super) struct Status {
    pub playing: bool,
    /// `None` while Spotify isn't running.
    pub volume: Option<u8>,
    pub track: Option<String>,
    /// Only ever an `https://i.scdn.co/` URL: it ends up in an `<img src>`.
    pub artwork_url: Option<String>,
}

/// Sends whatever `next` needs that `prev` didn't have. Only talks to Spotify when it's (or
/// was) the active service, so YouTube users never get Spotify launched on them.
pub(super) fn sync(prev: &MusicSnapshot, next: &MusicSnapshot) -> Result<()> {
    let was_playing = prev.service == Service::Spotify && prev.playing;
    if next.service != Service::Spotify {
        return if was_playing { tell("pause") } else { Ok(()) };
    }
    let set_volume = || tell(&format!("set sound volume to {}", next.volume));
    if next.playing && (!was_playing || prev.spotify_link != next.spotify_link) {
        // Playing may launch Spotify, so the volume goes after it.
        play(next.spotify_link.as_deref())?;
        set_volume()
    } else if !next.playing && was_playing {
        tell("pause")
    } else if (prev.service != Service::Spotify || prev.volume != next.volume) && running() {
        set_volume()
    } else {
        Ok(())
    }
}

fn play(link: Option<&str>) -> Result<()> {
    ensure_installed()?;
    let mut started = STARTED.lock().unwrap();
    match link {
        Some(link) if started.as_deref() != Some(link) => {
            // `link` passed `normalize_link`, so it's only `spotify:kind:base62` — safe to quote.
            tell(&format!("play track \"{link}\""))?;
            *started = Some(link.to_string());
        }
        _ => tell("play")?,
    }
    Ok(())
}

pub(super) fn skip(forward: bool) -> Result<()> {
    tell(if forward { "next track" } else { "previous track" })
}

/// Reads Spotify's state without launching it. `None` if the read itself failed.
pub(super) fn status() -> Option<Status> {
    if !running() {
        return Some(Status { playing: false, volume: None, track: None, artwork_url: None });
    }
    let out = osascript(
        r#"tell application "Spotify"
             set t to ""
             try
               set t to (name of current track) & " — " & (artist of current track)
             end try
             set a to ""
             try
               set a to artwork url of current track
             end try
             return (player state as text) & linefeed & (sound volume as text) & linefeed & t & linefeed & a
           end tell"#,
    )
    .ok()?;
    parse_status(&out)
}

/// Reads the script's output: player state, volume, track and artwork URL, one per line. Pure,
/// so it can be tested without Spotify.
fn parse_status(out: &str) -> Option<Status> {
    let mut lines = out.lines();
    let playing = lines.next()? == "playing";
    let volume = lines.next()?.trim().parse().ok();
    let track = lines.next().map(str::to_string).filter(|t| !t.is_empty());
    // The trailing slash matters: it stops `https://i.scdn.co.evil.com/…` passing.
    let artwork_url = lines.next().filter(|u| u.starts_with("https://i.scdn.co/")).map(str::to_string);
    Some(Status { playing, volume, track, artwork_url })
}

/// Accepts open.spotify.com share links and `spotify:` URIs for playlists and albums.
pub(super) fn normalize_link(input: &str) -> Result<String> {
    const INVALID: Error = Error::InvalidInput("paste a Spotify playlist or album link");
    let parts: Vec<String> = if let Some(uri) = input.strip_prefix("spotify:") {
        uri.split(':').map(str::to_string).collect()
    } else {
        let url: tauri::Url = input.parse().map_err(|_| INVALID)?;
        if url.host_str() != Some("open.spotify.com") {
            return Err(INVALID);
        }
        // Share links can carry a locale segment: /intl-de/playlist/<id>.
        url.path_segments().ok_or(INVALID)?.filter(|s| !s.starts_with("intl-")).map(str::to_string).collect()
    };
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    match parts[..] {
        [kind @ ("playlist" | "album"), id, ..]
            if !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric()) =>
        {
            Ok(format!("spotify:{kind}:{id}"))
        }
        _ => Err(INVALID),
    }
}

fn tell(command: &str) -> Result<()> {
    ensure_installed()?;
    osascript(&format!("tell application \"Spotify\" to {command}")).map(|_| ())
}

/// `is running` doesn't launch the app, unlike any `tell`.
fn running() -> bool {
    osascript(r#"application "Spotify" is running"#).is_ok_and(|out| out.trim() == "true")
}

/// Checked up front: AppleScript can't compile a `tell` for an app that isn't installed.
fn ensure_installed() -> Result<()> {
    let home = std::env::var_os("HOME").map(|h| Path::new(&h).join("Applications/Spotify.app"));
    let installed = Path::new("/Applications/Spotify.app").exists() || home.is_some_and(|p| p.exists());
    if installed {
        Ok(())
    } else {
        Err(Error::External("Spotify isn't installed".into()))
    }
}

fn osascript(script: &str) -> Result<String> {
    let out = Command::new("osascript").arg("-e").arg(script).output()?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).trim_end_matches('\n').to_string());
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    // -1743: the user (or nobody yet) hasn't allowed us to control Spotify.
    Err(Error::External(if stderr.contains("-1743") {
        "Allow Spook's Cafe to control Spotify in System Settings → Privacy & Security → Automation".into()
    } else {
        format!("Spotify: {}", stderr.trim())
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_player_state_volume_and_track() {
        let status = |playing, volume| Status {
            playing,
            volume: Some(volume),
            track: Some("Song — Artist".into()),
            artwork_url: None,
        };
        assert_eq!(parse_status("playing\n42\nSong — Artist"), Some(status(true, 42)));
        assert_eq!(parse_status("paused\n7\nSong — Artist"), Some(status(false, 7)));
    }

    #[test]
    fn reads_the_artwork_line() {
        let art = "https://i.scdn.co/image/ab67616d0000b273b13b72e91604860dadaceba1";
        let status = parse_status(&format!("playing\n42\nSong — Artist\n{art}")).unwrap();
        assert_eq!(status.artwork_url.as_deref(), Some(art));
        assert_eq!(status.track.as_deref(), Some("Song — Artist"), "the track line is unaffected");
    }

    #[test]
    fn only_trusts_the_spotify_image_host() {
        for bad in [
            "http://i.scdn.co/image/abc",
            "https://evil.com/image/abc",
            "https://i.scdn.co.evil.com/image/abc",
            "https://i.scdn.co",
            "javascript:alert(1)",
            "",
        ] {
            let status = parse_status(&format!("playing\n42\nSong — Artist\n{bad}")).unwrap();
            assert_eq!(status.artwork_url, None, "{bad:?}");
            assert_eq!(status.track.as_deref(), Some("Song — Artist"), "{bad:?}");
        }
    }

    #[test]
    fn three_lines_still_parse_without_artwork() {
        assert_eq!(parse_status("playing\n42\nSong — Artist").unwrap().artwork_url, None);
    }

    #[test]
    fn no_track_loaded_leaves_the_track_empty() {
        let track = |out: &str| parse_status(out).unwrap().track;
        assert_eq!(track("paused\n50\n"), None, "empty third line");
        assert_eq!(track("paused\n50"), None, "no third line");
    }

    #[test]
    fn unreadable_output_is_no_status() {
        assert_eq!(parse_status(""), None);
        assert_eq!(parse_status("playing"), None, "volume line missing");
        // A volume we can't read doesn't discard the rest: the watcher keeps its own.
        assert_eq!(parse_status("playing\nabc\nx").unwrap().volume, None);
    }

    #[test]
    fn normalizes_spotify_links() {
        let n = |s: &str| normalize_link(s).unwrap();
        let id = "37i9dQZF1DWWQRwui0ExPn";
        assert_eq!(n(&format!("https://open.spotify.com/playlist/{id}?si=abc")), format!("spotify:playlist:{id}"));
        assert_eq!(n(&format!("https://open.spotify.com/intl-de/album/{id}")), format!("spotify:album:{id}"));
        assert_eq!(n(&format!("spotify:playlist:{id}")), format!("spotify:playlist:{id}"));
        for bad in [
            "https://open.spotify.com/track/abc",
            "https://evil.com/playlist/abc",
            "spotify:playlist:abc\" & do shell script \"x",
            "nonsense",
        ] {
            assert!(normalize_link(bad).is_err(), "{bad}");
        }
    }
}
