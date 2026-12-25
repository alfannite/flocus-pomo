#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod notify;
mod player;
mod settings;
mod timer;

use player::{Command, Track};
use settings::Settings;
use std::{
    path::PathBuf,
    sync::{
        mpsc::{self, Receiver, Sender},
        Mutex,
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{
    menu::{Menu, MenuBuilder},
    tray::TrayIconBuilder,
    utils::config::WindowEffectsConfig,
    window::{Effect, EffectState, EffectsBuilder},
    AppHandle, Emitter, LogicalSize, Manager, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent, Wry,
};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_window_state::StateFlags;
use timer::{Phase, Timer, View};

struct App {
    timer: Mutex<Timer>,
    settings: Mutex<Settings>,
    track: Mutex<Option<Track>>,
    path: PathBuf,
    /// Membangunkan `run_spotify` supaya langsung membaca keadaan terbaru.
    wake: Sender<()>,
}

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

// ---------- perintah dari jendela ----------

#[derive(serde::Serialize)]
struct Boot {
    os: &'static str,
    settings: Settings,
    timer: View,
    track: Option<Track>,
}

#[tauri::command]
fn boot(app: State<App>) -> Boot {
    Boot {
        os: std::env::consts::OS,
        settings: app.settings.lock().unwrap().clone(),
        timer: app.timer.lock().unwrap().view(now_ms()),
        track: app.track.lock().unwrap().clone(),
    }
}

#[tauri::command]
fn timer_action(handle: AppHandle, action: &str) {
    with_timer(&handle, |t| match action {
        "toggle" => t.toggle(now_ms()),
        "reset" => t.reset(),
        "skip" => t.skip(),
        _ => {}
    });
}

#[tauri::command]
fn save_settings(handle: AppHandle, settings: Settings) -> Result<(), String> {
    let new = settings.sanitized();
    let app = handle.state::<App>();
    let old = std::mem::replace(&mut *app.settings.lock().unwrap(), new.clone());
    if new.notify && !old.notify {
        notify::init(&handle, true);
    }
    if old.spotify != new.spotify {
        *app.track.lock().unwrap() = None;
        let _ = app.wake.send(());
    }
    with_timer(&handle, |t| t.set_plan(new.plan()));
    let _ = handle.emit("settings", &new);
    if let Some(w) = handle.get_webview_window("widget") {
        style_widget(&w, &old, &new);
    }
    new.save(&app.path).map_err(|e| format!("Pengaturan tidak tersimpan: {e}"))
}

#[tauri::command]
fn show_menu(handle: AppHandle, window: WebviewWindow) -> tauri::Result<()> {
    window.popup_menu(&build_menu(&handle, false)?)
}

#[tauri::command]
fn open_settings(handle: AppHandle) {
    show_settings(&handle);
}

#[tauri::command]
fn spotify(handle: AppHandle, command: &str) {
    if let Some(cmd) = Command::parse(command) {
        send_to_spotify(&handle, cmd);
    }
}

#[tauri::command]
fn open_spotify(handle: AppHandle, target: &str, query: &str) -> Result<(), String> {
    let url = match target {
        "download" => player::DOWNLOAD.to_string(),
        _ => player::page(target, query).ok_or("Halaman tidak dikenal")?,
    };
    handle
        .opener()
        .open_url(url, None::<&str>)
        .map_err(|e| format!("Spotify tidak bisa dibuka: {e}"))
}

// ---------- timer ----------

fn with_timer(handle: &AppHandle, f: impl FnOnce(&mut Timer)) {
    let (was_running, view) = {
        let app = handle.state::<App>();
        let mut t = app.timer.lock().unwrap();
        let was = t.is_running();
        f(&mut t);
        (was, t.view(now_ms()))
    };
    publish(handle, &view);
    if was_running != view.running {
        music_follows(handle, view.running);
    }
}

fn publish(handle: &AppHandle, v: &View) {
    let _ = handle.emit("timer", v);
    if let Some(tray) = handle.tray_by_id("main") {
        // Judul tray hanya tampil di macOS dan Linux; Windows memakai tooltip.
        let text = format!("{:02}:{:02}", v.left_sec / 60, v.left_sec % 60);
        let _ = tray.set_title(v.running.then_some(text.as_str()));
        let _ = tray.set_tooltip(Some(format!("Flocus Pomo {text}")));
    }
}

fn run_timer(handle: AppHandle) {
    let mut last: Option<View> = None;
    loop {
        thread::sleep(Duration::from_millis(200));
        let app = handle.state::<App>();
        let (auto_start, notify) = {
            let s = app.settings.lock().unwrap();
            (s.auto_start, s.notify)
        };
        let (finished, view) = {
            let mut t = app.timer.lock().unwrap();
            let now = now_ms();
            let finished = t.tick(now);
            if finished.is_some() && auto_start {
                t.start(now);
            }
            (finished, t.view(now))
        };
        if last.as_ref() != Some(&view) {
            publish(&handle, &view);
        }
        if let Some(phase) = finished {
            let _ = handle.emit("finished", phase);
            if !view.running {
                music_follows(&handle, false);
            }
            if notify {
                notify_finished(&handle, phase, view.phase);
            }
        }
        last = Some(view);
    }
}

fn notify_finished(handle: &AppHandle, finished: Phase, next: Phase) {
    let (title, body) = match (finished, next) {
        (Phase::Focus, Phase::LongBreak) => ("Fokus selesai", "Waktunya istirahat panjang."),
        (Phase::Focus, _) => ("Fokus selesai", "Waktunya istirahat sebentar."),
        _ => ("Istirahat selesai", "Siap fokus lagi?"),
    };
    notify::show(handle, title, body);
}

// ---------- Spotify ----------

/// `force` mengirim ulang walau tidak berubah, supaya tampilan yang sudah menebak
/// hasil perintah kembali benar bila perintahnya gagal.
fn refresh_track(handle: &AppHandle, force: bool) {
    let track = player::now_playing();
    let app = handle.state::<App>();
    let mut current = app.track.lock().unwrap();
    if force || current.as_ref() != Some(&track) {
        *current = Some(track.clone());
        drop(current);
        let _ = handle.emit("track", track);
    }
}

fn run_spotify(handle: AppHandle, wake: Receiver<()>) {
    let mut force = false;
    loop {
        let on = handle.state::<App>().settings.lock().unwrap().spotify;
        let visible = handle.webview_windows().values().any(|w| w.is_visible().unwrap_or(false));
        if on && visible {
            refresh_track(&handle, force);
        }
        force = wake.recv_timeout(player::POLL).is_ok();
        while wake.try_recv().is_ok() {}
    }
}

/// Di thread sendiri karena AppleScript bisa menunggu izin pengguna.
fn send_to_spotify(handle: &AppHandle, cmd: Command) {
    let wake = handle.state::<App>().wake.clone();
    thread::spawn(move || {
        player::send(cmd);
        thread::sleep(Duration::from_millis(300));
        let _ = wake.send(());
    });
}

fn music_follows(handle: &AppHandle, play: bool) {
    let follow = {
        let app = handle.state::<App>();
        let s = app.settings.lock().unwrap();
        s.spotify && s.music_follows
    };
    if follow {
        send_to_spotify(handle, if play { Command::Play } else { Command::Pause });
    }
}

// ---------- jendela ----------

fn glass(effect: Effect, radius: f64) -> WindowEffectsConfig {
    // Tiap OS mengambil efek pertama yang didukungnya: Liquid Glass (macOS 26+),
    // HudWindow (macOS lama), Acrylic (Windows). Linux memakai kaca dari CSS.
    // Warna kaca digambar CSS, karena macOS mematikan tint bawaan saat jendela tidak aktif.
    EffectsBuilder::new()
        .effects([effect, Effect::HudWindow, Effect::Acrylic])
        .state(EffectState::Active)
        .radius(radius)
        .build()
}

fn style_widget(w: &WebviewWindow, old: &Settings, new: &Settings) {
    let (width, height, radius) = new.layout();
    let effect =
        if new.glass == "clear" { Effect::LiquidGlassClear } else { Effect::LiquidGlassRegular };
    let _ = w.set_effects(glass(effect, radius));
    let _ = w.set_always_on_top(new.on_top);

    let (w0, h0, _) = old.layout();
    if (w0, h0) != (width, height) {
        let w = w.clone();
        thread::spawn(move || {
            // Pegas teredam: sedikit melewati ukuran akhir lalu tenang, seperti tetes air.
            const STEPS: u32 = 32;
            for i in 1..=STEPS {
                let t = f64::from(i) / f64::from(STEPS);
                let k = if i == STEPS { 1.0 } else { 1.0 - (-6.0 * t).exp() * (9.0 * t).cos() };
                let _ = w.set_size(LogicalSize::new(w0 + (width - w0) * k, h0 + (height - h0) * k));
                thread::sleep(Duration::from_millis(16));
            }
        });
    }
}

fn create_widget(handle: &AppHandle, s: &Settings) -> tauri::Result<()> {
    let (w, h, _) = s.layout();
    let win = WebviewWindowBuilder::new(handle, "widget", WebviewUrl::App("index.html".into()))
        .title("Flocus Pomo")
        .inner_size(w, h)
        .decorations(false)
        .transparent(true)
        .resizable(false)
        .maximizable(false)
        .skip_taskbar(true)
        .accept_first_mouse(true)
        .visible(false)
        .build()?;
    style_widget(&win, s, s);
    win.show()
}

fn show_settings(handle: &AppHandle) {
    if let Some(w) = handle.get_webview_window("settings") {
        let _ = w.set_focus();
        return;
    }
    let b = WebviewWindowBuilder::new(handle, "settings", WebviewUrl::App("settings.html".into()))
        .title("Pengaturan Flocus Pomo")
        .inner_size(440.0, 680.0)
        .min_inner_size(400.0, 420.0)
        .maximizable(false);
    let b = match beside_widget(handle, 440.0, 680.0) {
        Some((x, y)) => b.position(x, y),
        None => b.center(),
    };
    #[cfg(target_os = "macos")]
    let b = b
        .transparent(true)
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true)
        .effects(glass(Effect::LiquidGlassRegular, 26.0));
    if let Err(e) = b.build() {
        eprintln!("jendela pengaturan gagal dibuka: {e}");
    }
}

/// Posisi di samping widget supaya perubahan tema langsung terlihat.
fn beside_widget(handle: &AppHandle, w: f64, h: f64) -> Option<(f64, f64)> {
    const GAP: f64 = 16.0;
    let widget = handle.get_webview_window("widget")?;
    let monitor = widget.current_monitor().ok()??;
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let (ax, ay) = (f64::from(area.position.x) / scale, f64::from(area.position.y) / scale);
    let (aw, ah) = (f64::from(area.size.width) / scale, f64::from(area.size.height) / scale);
    let pos = widget.outer_position().ok()?.to_logical::<f64>(scale);

    // Pakai lebar ukuran Besar supaya tidak tertimpa saat ukurannya diganti.
    let right = pos.x + 340.0 + GAP;
    let left = pos.x - GAP - w;
    let x = if right + w <= ax + aw {
        right
    } else if left >= ax {
        left
    } else {
        return None;
    };
    Some((x, pos.y.min(ay + ah - h - GAP).max(ay)))
}

fn show_widget(handle: &AppHandle) {
    if let Some(w) = handle.get_webview_window("widget") {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

// ---------- menu ----------

fn build_menu(handle: &AppHandle, for_tray: bool) -> tauri::Result<Menu<Wry>> {
    let running = handle.state::<App>().timer.lock().unwrap().is_running();
    let toggle = match (for_tray, running) {
        (true, _) => "Mulai / Jeda",
        (_, true) => "Jeda",
        _ => "Mulai",
    };
    let b = MenuBuilder::new(handle)
        .text("toggle", toggle)
        .text("skip", "Lewati Sesi")
        .text("reset", "Ulang dari Awal")
        .separator();
    let b = if for_tray { b.text("show", "Tampilkan Widget") } else { b };
    b.text("hide", "Sembunyikan Widget")
        .text("settings", "Pengaturan…")
        .separator()
        .text("quit", "Tutup Penuh Flocus")
        .build()
}

fn on_menu(handle: &AppHandle, id: &str) {
    match id {
        "toggle" | "skip" | "reset" => timer_action(handle.clone(), id),
        "show" => show_widget(handle),
        "hide" => {
            if let Some(w) = handle.get_webview_window("widget") {
                let _ = w.hide();
            }
        }
        "settings" => show_settings(handle),
        "quit" => handle.exit(0),
        _ => {}
    }
}

fn main() {
    tauri::Builder::default()
        // Membuka aplikasi lagi memunculkan widget yang tersembunyi.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_widget(app)))
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(StateFlags::POSITION)
                .with_denylist(&["settings"])
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            boot,
            timer_action,
            save_settings,
            show_menu,
            open_settings,
            spotify,
            open_spotify
        ])
        .on_menu_event(|app, e| on_menu(app, e.id().as_ref()))
        .on_window_event(|w, e| {
            // Menutup widget (Cmd+W / Alt+F4) hanya menyembunyikannya.
            if let (WindowEvent::CloseRequested { api, .. }, "widget") = (e, w.label()) {
                api.prevent_close();
                let _ = w.hide();
            }
        })
        .setup(|app| {
            let path = app.path().app_config_dir()?.join("settings.json");
            let settings = Settings::load(&path);
            let (wake, woken) = mpsc::channel();
            app.manage(App {
                timer: Mutex::new(Timer::new(settings.plan())),
                settings: Mutex::new(settings.clone()),
                track: Mutex::new(None),
                path,
                wake: wake.clone(),
            });
            #[cfg(target_os = "macos")]
            player::watch(move || {
                let _ = wake.send(());
            });
            let handle = app.handle().clone();
            let tray = TrayIconBuilder::with_id("main");
            // macOS mewarnai ikon hitam mengikuti menu bar; OS lain memakai ikon berwarna.
            #[cfg(target_os = "macos")]
            let tray = tray.icon_templated(tauri::include_image!("icons/tray.png"));
            #[cfg(not(target_os = "macos"))]
            let tray = tray.icon(tauri::include_image!("icons/32x32.png"));
            tray
                .menu(&build_menu(&handle, true)?)
                .show_menu_on_left_click(true)
                .build(app)?;
            create_widget(&handle, &settings)?;
            notify::init(&handle, settings.notify);
            thread::spawn({
                let h = handle.clone();
                move || run_timer(h)
            });
            thread::spawn(move || run_spotify(handle, woken));
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Flocus Pomo gagal dijalankan")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                show_widget(_app);
            }
        });
}
