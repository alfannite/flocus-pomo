use super::{Command, Status, Track};
use block2::RcBlock;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSDistributedNotificationCenter, NSNotification, NSString};
use std::{process::Command as Process, ptr::NonNull};

// `is running` tidak membuka Spotify dan tidak butuh izin.
const NOW: &str = r#"
if application "Spotify" is not running then return "closed"
tell application "Spotify"
    if player state is stopped then return "closed"
    if player state is playing then
        set s to "playing"
    else
        set s to "paused"
    end if
    return s & linefeed & (name of current track) & linefeed & (artist of current track) & linefeed & (artwork url of current track)
end tell"#;

/// Err(true) berarti izin Automation ditolak.
fn run(script: &str) -> Result<String, bool> {
    let out = Process::new("/usr/bin/osascript").args(["-e", script]).output().map_err(|_| false)?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).contains("-1743"))
    }
}

pub fn installed() -> bool {
    app_exists("com.spotify.client")
}

fn app_exists(bundle_id: &str) -> bool {
    NSWorkspace::sharedWorkspace()
        .URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle_id))
        .and_then(|url| url.path())
        // Aplikasi yang baru dibuang ke Tong Sampah masih bisa tercatat.
        .is_some_and(|p| !p.to_string().contains("/.Trash/"))
}

pub fn now_playing() -> Track {
    // Tanpa Spotify, AppleScript bisa memunculkan dialog "Di mana Spotify?".
    if !installed() {
        return Track::absent();
    }
    match run(NOW) {
        Ok(out) => parse(&out),
        Err(true) => Track::empty(Status::Denied),
        Err(false) => Track::empty(Status::Closed),
    }
}

fn parse(out: &str) -> Track {
    let mut lines = out.lines();
    let status = match lines.next() {
        Some("playing") => Status::Playing,
        Some("paused") => Status::Paused,
        _ => return Track::empty(Status::Closed),
    };
    let mut next = || lines.next().unwrap_or_default().to_string();
    let (title, artist, art) = (next(), next(), next());
    let art = if art.starts_with("https://") { art } else { String::new() };
    Track { status, title, artist, art }
}

pub fn send(cmd: Command) {
    if !installed() {
        return;
    }
    let verb = match cmd {
        Command::Play => "play",
        Command::Pause => "pause",
        Command::Previous => "previous track",
        Command::Next => "next track",
    };
    let _ = run(&format!(
        "if application \"Spotify\" is running then tell application \"Spotify\" to {verb}"
    ));
}

/// Spotify menyiarkan pemberitahuan ini tiap kali lagu atau status putar berubah.
/// Mendengarkannya tidak butuh izin.
pub fn watch(changed: impl Fn() + 'static) {
    let block = RcBlock::new(move |_: NonNull<NSNotification>| changed());
    // SAFETY: dipanggil dari thread utama dan `block` hanya dijalankan di sana.
    let observer = unsafe {
        NSDistributedNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(&NSString::from_str("com.spotify.client.PlaybackStateChanged")),
            None,
            None,
            &block,
        )
    };
    // Didengarkan selama aplikasi berjalan.
    std::mem::forget(observer);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aplikasi_terpasang_dikenali() {
        assert!(app_exists("com.apple.finder"));
        assert!(!app_exists("com.flocuspomo.tidak-ada"));
    }

    #[test]
    fn keluaran_applescript_dibaca() {
        let t = parse("playing\nBesties\nBlack Country, New Road\nhttps://i.scdn.co/image/x");
        assert_eq!(t.status, Status::Playing);
        assert_eq!((t.title.as_str(), t.artist.as_str()), ("Besties", "Black Country, New Road"));
        assert_eq!(parse("closed"), Track::empty(Status::Closed));
        assert_eq!(parse("paused\nIklan\n\nmissing value").art, "");
    }
}
