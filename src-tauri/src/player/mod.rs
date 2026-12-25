//! Mengendalikan aplikasi Spotify yang terpasang di komputer ini lewat jalur resmi
//! tiap OS. Tidak ada login, token, atau panggilan ke server Spotify.

use serde::Serialize;
use std::time::Duration;

#[cfg_attr(target_os = "macos", path = "macos.rs")]
#[cfg_attr(target_os = "linux", path = "linux.rs")]
#[cfg_attr(windows, path = "windows.rs")]
mod imp;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Playing,
    Paused,
    /// Spotify terpasang, tetapi belum dibuka atau belum memutar apa pun.
    Closed,
    /// Aplikasi Spotify tidak ada di komputer ini.
    Missing,
    /// Pengguna menolak izin Automation (macOS).
    Denied,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub status: Status,
    pub title: String,
    pub artist: String,
    /// URL sampul album, kosong bila tidak tersedia.
    pub art: String,
}

impl Track {
    fn empty(status: Status) -> Self {
        Self { status, title: String::new(), artist: String::new(), art: String::new() }
    }

    /// Spotify tidak menjawab: belum dibuka, atau memang tidak terpasang.
    fn absent() -> Self {
        Self::empty(if imp::installed() { Status::Closed } else { Status::Missing })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Play,
    Pause,
    Previous,
    Next,
}

impl Command {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "play" => Some(Self::Play),
            "pause" => Some(Self::Pause),
            "previous" => Some(Self::Previous),
            "next" => Some(Self::Next),
            _ => None,
        }
    }
}

pub fn now_playing() -> Track {
    imp::now_playing()
}

pub fn send(cmd: Command) {
    imp::send(cmd)
}

/// Selang pengecekan keadaan Spotify. macOS mengabari tiap perubahan lewat `watch`,
/// jadi di sana pengecekan berkala hanya cadangan (mis. saat Spotify ditutup).
pub const POLL: Duration = Duration::from_secs(if cfg!(target_os = "macos") { 5 } else { 1 });

/// Memanggil `changed` begitu lagu atau status putar berubah di aplikasi Spotify.
#[cfg(target_os = "macos")]
pub fn watch(changed: impl Fn() + 'static) {
    imp::watch(changed)
}

pub const DOWNLOAD: &str = "https://www.spotify.com/download/";

/// URI halaman Spotify yang bisa dibuka dari Pengaturan.
/// Playlist dan album pengguna tidak punya halaman sendiri; keduanya ada di bilah sisi Spotify.
pub fn page(target: &str, query: &str) -> Option<String> {
    Some(match target {
        "liked" => "spotify:collection:tracks".into(),
        "history" => "spotify:app:history".into(),
        "queue" => "spotify:app:queue".into(),
        "home" => "spotify:app:home".into(),
        // Spotify mengubah spasi biasa di tautan menjadi "+" lalu menampilkannya apa adanya
        // ("bruno+mars"). Spasi non-breaking tidak diubah dan hasil pencariannya sama.
        "search" => {
            let words: Vec<_> = query.split_whitespace().collect();
            format!("spotify:search:{}", encode(&words.join("\u{a0}")))
        }
        _ => return None,
    })
}

fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halaman_spotify() {
        assert_eq!(page("search", " bruno  mars ").unwrap(), "spotify:search:bruno%C2%A0mars");
        assert_eq!(page("search", "a+b/é").unwrap(), "spotify:search:a%2Bb%2F%C3%A9");
        assert_eq!(page("file:///etc", ""), None);
    }
}
