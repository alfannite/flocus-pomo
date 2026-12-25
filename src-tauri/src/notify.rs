//! Notifikasi akhir sesi. Plugin Tauri di macOS masih memakai NSUserNotification yang
//! sudah usang dan tidak muncul di macOS 26, jadi di sana dipakai UNUserNotificationCenter.
//! macOS menolak notifikasi dari aplikasi tanpa sertifikat Apple; dalam keadaan itu widget
//! dimunculkan, bunyi "Glass" diputar, dan ikon Dock memantul.

pub use imp::{init, show};

#[cfg(target_os = "macos")]
mod imp {
    use block2::{DynBlock, RcBlock};
    use objc2::{
        define_class, msg_send,
        rc::Retained,
        runtime::{Bool, NSObject, NSObjectProtocol, ProtocolObject},
        AnyThread,
    };
    use objc2_foundation::{NSBundle, NSError, NSString};
    use objc2_user_notifications::{
        UNAuthorizationOptions, UNMutableNotificationContent, UNNotification,
        UNNotificationPresentationOptions, UNNotificationRequest, UNNotificationSound,
        UNUserNotificationCenter, UNUserNotificationCenterDelegate,
    };
    use std::sync::atomic::{AtomicBool, Ordering};
    use tauri::{AppHandle, Manager, UserAttentionType};

    /// macOS tidak melaporkan kesalahan saat membuang notifikasi tanpa izin,
    /// jadi hasil permintaan izinnya diingat di sini.
    static ALLOWED: AtomicBool = AtomicBool::new(false);

    define_class!(
        // SAFETY: NSObject tidak punya syarat subclass, dan kelas ini tidak punya Drop.
        #[unsafe(super(NSObject))]
        struct Delegate;

        unsafe impl NSObjectProtocol for Delegate {}

        unsafe impl UNUserNotificationCenterDelegate for Delegate {
            // Tanpa ini macOS menyembunyikan notifikasi selama aplikasi sedang aktif.
            #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
            fn will_present(
                &self,
                _center: &UNUserNotificationCenter,
                _notification: &UNNotification,
                done: &DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
            ) {
                done.call((UNNotificationPresentationOptions::Banner
                    | UNNotificationPresentationOptions::Sound,));
            }
        }
    );

    /// API ini menghentikan proses bila dipanggil di luar bundle .app (mis. `tauri dev`).
    fn center() -> Option<Retained<UNUserNotificationCenter>> {
        NSBundle::mainBundle().bundleIdentifier()?;
        Some(UNUserNotificationCenter::currentNotificationCenter())
    }

    pub fn init(_handle: &AppHandle, ask: bool) {
        let Some(center) = center() else { return };
        let delegate: Retained<Delegate> = unsafe { msg_send![Delegate::alloc(), init] };
        center.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        // `delegate` adalah properti weak dan harus hidup selama aplikasi berjalan.
        std::mem::forget(delegate);
        if ask {
            let done = RcBlock::new(|granted: Bool, error: *mut NSError| {
                ALLOWED.store(granted.as_bool(), Ordering::Relaxed);
                if let Some(e) = unsafe { error.as_ref() } {
                    eprintln!("izin notifikasi ditolak: {e}");
                }
            });
            center.requestAuthorizationWithOptions_completionHandler(
                UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
                &done,
            );
        }
    }

    fn fallback(handle: &AppHandle) {
        if let Some(w) = handle.get_webview_window("widget") {
            let _ = w.show();
            let _ = w.request_user_attention(Some(UserAttentionType::Informational));
        }
        std::thread::spawn(|| {
            let _ = std::process::Command::new("/usr/bin/afplay")
                .arg("/System/Library/Sounds/Glass.aiff")
                .status();
        });
    }

    pub fn show(handle: &AppHandle, title: &str, body: &str) {
        if !ALLOWED.load(Ordering::Relaxed) {
            return fallback(handle);
        }
        let Some(center) = center() else { return };
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(title));
        content.setBody(&NSString::from_str(body));
        content.setSound(Some(&UNNotificationSound::defaultSound()));
        let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
            &NSString::from_str("session"),
            &content,
            None,
        );
        center.addNotificationRequest_withCompletionHandler(&request, None);
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use tauri::AppHandle;
    use tauri_plugin_notification::NotificationExt;

    pub fn init(handle: &AppHandle, _ask: bool) {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            let _ = handle.plugin(tauri_plugin_notification::init());
        });
    }

    pub fn show(handle: &AppHandle, title: &str, body: &str) {
        if let Err(e) = handle.notification().builder().title(title).body(body).show() {
            eprintln!("notifikasi gagal: {e}");
        }
    }
}
