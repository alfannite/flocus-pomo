use super::{Command, Status, Track};
use base64::{prelude::BASE64_STANDARD, Engine};
use std::sync::Mutex;
use windows::{
    core::{w, Result, PCWSTR, PWSTR},
    Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session,
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionMediaProperties as Properties,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Playback,
    },
    Storage::Streams::DataReader,
    Win32::UI::Shell::{
        AssocQueryStringW, ASSOCF_IS_PROTOCOL, ASSOCSTR_APPID, ASSOCSTR_COMMAND,
        ASSOCSTR_FRIENDLYAPPNAME,
    },
};

fn session() -> Result<Option<Session>> {
    for s in Manager::RequestAsync()?.join()?.GetSessions()? {
        if s.SourceAppUserModelId()?.to_string().to_lowercase().contains("spotify") {
            return Ok(Some(s));
        }
    }
    Ok(None)
}

/// Installer biasa dan versi Microsoft Store sama-sama mendaftarkan tautan `spotify:`.
/// Namanya ikut diperiksa karena Windows bisa menjawab dengan aplikasi lain.
pub fn installed() -> bool {
    [ASSOCSTR_FRIENDLYAPPNAME, ASSOCSTR_APPID, ASSOCSTR_COMMAND].into_iter().any(|kind| {
        let mut text = [0u16; 1024];
        let mut len = text.len() as u32;
        // SAFETY: `len` adalah ukuran `text` dalam karakter, dan keduanya hidup selama panggilan.
        let found = unsafe {
            AssocQueryStringW(
                ASSOCF_IS_PROTOCOL,
                kind,
                w!("spotify"),
                PCWSTR::null(),
                Some(PWSTR(text.as_mut_ptr())),
                &mut len,
            )
        };
        let end = text.iter().position(|c| *c == 0).unwrap_or(text.len());
        found.is_ok() && String::from_utf16_lossy(&text[..end]).to_lowercase().contains("spotify")
    })
}

/// Sampul lagu sebagai data URI. Windows memberi gambarnya, bukan alamatnya.
fn read_cover(p: &Properties) -> Result<String> {
    let stream = p.Thumbnail()?.OpenReadAsync()?.join()?;
    let size = stream.Size()? as u32;
    let reader = DataReader::CreateDataReader(&stream)?;
    reader.LoadAsync(size)?.join()?;
    let mut bytes = vec![0; size as usize];
    reader.ReadBytes(&mut bytes)?;
    Ok(format!("data:{};base64,{}", stream.ContentType()?, BASE64_STANDARD.encode(bytes)))
}

/// Sampul bisa menyusul sesaat setelah judulnya berganti, jadi dibaca beberapa kali
/// di awal lagu, lalu disimpan sampai lagunya berganti.
fn cover(p: &Properties, song: &str) -> String {
    static LAST: Mutex<(String, u8, String)> = Mutex::new((String::new(), 0, String::new()));
    let mut last = LAST.lock().unwrap();
    if last.0 != song {
        *last = (song.to_string(), 0, String::new());
    }
    if last.1 < 4 {
        last.1 += 1;
        if let Ok(art) = read_cover(p) {
            last.2 = art;
        }
    }
    last.2.clone()
}

pub fn now_playing() -> Track {
    let read = || -> Result<Track> {
        let Some(s) = session()? else {
            return Ok(Track::absent());
        };
        let status = match s.GetPlaybackInfo()?.PlaybackStatus()? {
            Playback::Playing => Status::Playing,
            Playback::Paused => Status::Paused,
            _ => return Ok(Track::empty(Status::Closed)),
        };
        let p = s.TryGetMediaPropertiesAsync()?.join()?;
        let (title, artist) = (p.Title()?.to_string(), p.Artist()?.to_string());
        let art = cover(&p, &format!("{title}\n{artist}"));
        Ok(Track { status, title, artist, art })
    };
    read().unwrap_or_else(|_| Track::absent())
}

pub fn send(cmd: Command) {
    let _ = (|| -> Result<()> {
        if let Some(s) = session()? {
            let op = match cmd {
                Command::Play => s.TryPlayAsync()?,
                Command::Pause => s.TryPauseAsync()?,
                Command::Previous => s.TrySkipPreviousAsync()?,
                Command::Next => s.TrySkipNextAsync()?,
            };
            op.join()?;
        }
        Ok(())
    })();
}
