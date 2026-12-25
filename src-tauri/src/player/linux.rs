use super::{Command, Status, Track};
use std::{collections::HashMap, env, path::PathBuf};
use zbus::{
    blocking::{Connection, Proxy},
    zvariant::OwnedValue,
};

fn with_player<T>(f: impl FnOnce(&Proxy) -> zbus::Result<T>) -> zbus::Result<T> {
    let conn = Connection::session()?;
    let proxy = Proxy::new(
        &conn,
        "org.mpris.MediaPlayer2.spotify",
        "/org/mpris/MediaPlayer2",
        "org.mpris.MediaPlayer2.Player",
    )?;
    f(&proxy)
}

/// Mencari berkas menu Spotify: paket .deb/AUR, spotify-launcher, Snap, dan Flatpak.
pub fn installed() -> bool {
    let var = |k: &str| env::var(k).unwrap_or_default();
    let home = PathBuf::from(var("HOME")).join(".local/share");
    let system = var("XDG_DATA_DIRS");
    let dirs = [home.clone(), home.join("flatpak/exports/share")]
        .into_iter()
        .chain(system.split(':').filter(|d| !d.is_empty()).map(PathBuf::from))
        .chain(
            [
                "/usr/share",
                "/usr/local/share",
                "/var/lib/snapd/desktop",
                "/var/lib/flatpak/exports/share",
            ]
            .map(PathBuf::from),
        );
    has_spotify(dirs)
}

fn has_spotify(dirs: impl IntoIterator<Item = PathBuf>) -> bool {
    const NAMES: [&str; 4] =
        ["spotify", "spotify-launcher", "spotify_spotify", "com.spotify.Client"];
    dirs.into_iter()
        .any(|d| NAMES.iter().any(|n| d.join(format!("applications/{n}.desktop")).exists()))
}

/// Sebagian versi Spotify memberi alamat sampul lama yang sudah tidak berfungsi.
fn cover(url: String) -> String {
    url.replace("https://open.spotify.com/image/", "https://i.scdn.co/image/")
}

pub fn now_playing() -> Track {
    with_player(|p| {
        let status = match p.get_property::<String>("PlaybackStatus")?.as_str() {
            "Playing" => Status::Playing,
            "Paused" => Status::Paused,
            _ => return Ok(Track::empty(Status::Closed)),
        };
        let mut meta = p.get_property::<HashMap<String, OwnedValue>>("Metadata")?;
        let mut text = |k: &str| {
            meta.remove(k).and_then(|v| String::try_from(v).ok()).unwrap_or_default()
        };
        let (title, art) = (text("xesam:title"), cover(text("mpris:artUrl")));
        let artist = meta
            .remove("xesam:artist")
            .and_then(|v| Vec::<String>::try_from(v).ok())
            .unwrap_or_default()
            .join(", ");
        Ok(Track { status, title, artist, art })
    })
    .unwrap_or_else(|_| Track::absent())
}

pub fn send(cmd: Command) {
    let method = match cmd {
        Command::Play => "Play",
        Command::Pause => "Pause",
        Command::Previous => "Previous",
        Command::Next => "Next",
    };
    let _ = with_player(|p| p.call_method(method, &()).map(|_| ()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spotify_terpasang_dikenali() {
        let dir = env::temp_dir().join(format!("flocus-pomo-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("applications")).unwrap();
        assert!(!has_spotify([dir.clone()]));
        std::fs::write(dir.join("applications/com.spotify.Client.desktop"), "").unwrap();
        assert!(has_spotify([dir.clone()]));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
