use crate::timer::Plan;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// "timer" | "clock"
    pub mode: String,
    /// "small" | "medium" | "large"
    pub size: String,
    /// "clear" | "frosted"
    pub glass: String,
    pub tint: String,
    /// 0..=100
    pub tint_strength: u8,
    pub ink: String,
    /// "sans" | "rounded" | "serif" | "mono"
    pub font: String,
    pub weight: u16,
    pub show_seconds: bool,
    pub hour12: bool,
    pub water: bool,
    pub on_top: bool,
    pub notify: bool,
    pub auto_start: bool,
    pub focus_min: u32,
    pub short_min: u32,
    pub long_min: u32,
    pub long_every: u32,
    pub spotify: bool,
    /// Musik diputar dan dijeda bersama timer.
    pub music_follows: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: "timer".into(),
            size: "medium".into(),
            glass: "clear".into(),
            tint: "#0a4bd6".into(),
            tint_strength: 40,
            ink: "#ffffff".into(),
            font: "sans".into(),
            weight: 600,
            show_seconds: true,
            hour12: false,
            water: true,
            on_top: true,
            notify: true,
            auto_start: false,
            focus_min: 25,
            short_min: 5,
            long_min: 15,
            long_every: 4,
            spotify: true,
            music_follows: true,
        }
    }
}

impl Settings {
    /// File yang hilang atau rusak kembali ke bawaan, bukan membuat aplikasi gagal dibuka.
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<Self>(&s).ok())
            .unwrap_or_default()
            .sanitized()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, path)
    }

    pub fn sanitized(mut self) -> Self {
        let d = Self::default();
        let one_of = |v: &mut String, allowed: &[&str], fallback: String| {
            if !allowed.contains(&v.as_str()) {
                *v = fallback;
            }
        };
        one_of(&mut self.mode, &["timer", "clock"], d.mode);
        one_of(&mut self.size, &["small", "medium", "large"], d.size);
        one_of(&mut self.glass, &["clear", "frosted"], d.glass);
        one_of(&mut self.font, &["sans", "rounded", "serif", "mono"], d.font);
        if !is_hex(&self.tint) {
            self.tint = d.tint;
        }
        if !is_hex(&self.ink) {
            self.ink = d.ink;
        }
        self.tint_strength = self.tint_strength.min(100);
        self.weight = self.weight.clamp(200, 800);
        self.focus_min = self.focus_min.clamp(1, 180);
        self.short_min = self.short_min.clamp(1, 60);
        self.long_min = self.long_min.clamp(1, 120);
        self.long_every = self.long_every.clamp(2, 10);
        self
    }

    pub fn plan(&self) -> Plan {
        Plan {
            focus_min: self.focus_min,
            short_min: self.short_min,
            long_min: self.long_min,
            long_every: self.long_every,
        }
    }

    /// Lebar, tinggi, dan radius sudut widget dalam piksel logis.
    pub fn layout(&self) -> (f64, f64, f64) {
        let (w, h, r) = match self.size.as_str() {
            "small" => (190.0, 72.0, 36.0),
            "large" => (340.0, 196.0, 36.0),
            _ => (300.0, 108.0, 30.0),
        };
        let music = if self.spotify && self.size != "small" { 70.0 } else { 0.0 };
        (w, h + music, r)
    }
}

/// Warna berbentuk "#rrggbb".
fn is_hex(s: &str) -> bool {
    s.strip_prefix('#').is_some_and(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nilai_ngawur_dirapikan() {
        let s: Settings = serde_json::from_str(
            r##"{"size":"raksasa","tint":"merah","ink":"#12é45","focusMin":0,"longEvery":99}"##,
        )
        .unwrap();
        let s = s.sanitized();
        assert_eq!((s.size.as_str(), s.focus_min, s.long_every), ("medium", 1, 10));
        assert_eq!(s.tint, Settings::default().tint);
        assert_eq!(s.ink, "#ffffff");
    }

    #[test]
    fn simpan_lalu_muat_kembali() {
        let path = std::env::temp_dir().join(format!("flocus-test-{}/s.json", std::process::id()));
        let s = Settings { font: "mono".into(), focus_min: 40, ..Default::default() };
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path), s);
        fs::write(&path, "{rusak").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
