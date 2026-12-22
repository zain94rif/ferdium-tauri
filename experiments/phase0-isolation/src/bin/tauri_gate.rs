//! Phase 0 gate berbasis Tauri 2 + wry/WebKitGTK.
//!
//! Mode dipilih lewat `PHASE0_MODE`:
//! - `isolation` / `isolation-inspect`: dua webview origin HTTPS sama.
//! - `services`: 3 layanan nyata + kill satu WebKitWebProcess.
//! - `notification`: Web Notification -> org.freedesktop.Notifications.
//! - `bench`: 0..N webview layanan untuk pengukuran startup/RAM.
//!
//! Eksperimen, bukan produk. Tidak ada listener jaringan yang dibuat sendiri.

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use glib::variant::ToVariant;
use tauri::webview::{PageLoadEvent, PermissionKind, PermissionResponse};
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const SERVICES: &[(&str, &str)] = &[
    ("whatsapp", "https://web.whatsapp.com/"),
    ("slack", "https://app.slack.com/client"),
    ("gmail", "https://mail.google.com/"),
];

const BENCH_SERVICES: &[(&str, &str)] = &[
    ("whatsapp", "https://web.whatsapp.com/"),
    ("slack", "https://app.slack.com/client"),
    ("gmail", "https://mail.google.com/"),
    ("telegram", "https://web.telegram.org/"),
    ("discord", "https://discord.com/app"),
];

type Loaded = Arc<Mutex<Vec<String>>>;

fn main() {
    let started = Instant::now();
    let mode = env::var("PHASE0_MODE").unwrap_or_else(|_| "services".to_owned());
    let base = env::var("PHASE0_BASE")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            env::temp_dir().join(format!("ferdium-phase0-tauri-{}", std::process::id()))
        });
    let _ = fs::create_dir_all(&base);

    let result = tauri::Builder::default()
        .setup(move |app| {
            launch(app.handle().clone(), mode, base, started)?;
            Ok(())
        })
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("tauri gagal: {error}");
        std::process::exit(1);
    }
}

fn launch(app: AppHandle, mode: String, base: PathBuf, started: Instant) -> tauri::Result<()> {
    match mode.as_str() {
        "isolation" | "isolation-inspect" => {
            let inspect = mode == "isolation-inspect";
            let url = env::var("PHASE0_ISOLATION_URL")
                .unwrap_or_else(|_| "https://example.com/".to_owned());
            let loaded = Arc::new(Mutex::new(Vec::new()));
            let a = build_window(&app, "account-a", &url, &base, &loaded, false)?;
            let b = build_window(&app, "account-b", &url, &base, &loaded, false)?;
            thread::spawn(move || {
                let code = run_isolation(&app, a, b, inspect, loaded);
                app.exit(code);
            });
        }
        "services" => {
            let loaded = Arc::new(Mutex::new(Vec::new()));
            let mut windows = Vec::new();
            for (label, url) in SERVICES {
                windows.push(build_window(&app, label, url, &base, &loaded, false)?);
            }
            thread::spawn(move || {
                let code = run_services(&app, windows, &base, loaded);
                app.exit(code);
            });
        }
        "notification" => {
            let loaded = Arc::new(Mutex::new(Vec::new()));
            let url =
                env::var("PHASE0_NOTIFY_URL").unwrap_or_else(|_| "https://example.com/".to_owned());
            let received = Arc::new(AtomicBool::new(false));
            let native_ok = Arc::new(AtomicBool::new(false));
            let window = build_window(&app, "notify", &url, &base, &loaded, true)?;
            connect_notification(window.clone(), received.clone(), native_ok.clone());
            thread::spawn(move || {
                let code = run_notification(&app, window, loaded, received, native_ok);
                app.exit(code);
            });
        }
        "media" => {
            let loaded = Arc::new(Mutex::new(Vec::new()));
            let Ok(url) = env::var("PHASE0_MEDIA_URL") else {
                eprintln!("PHASE0_MEDIA_URL wajib untuk mode media");
                app.exit(2);
                return Ok(());
            };
            let window = build_window(&app, "media", &url, &base, &loaded, false)?;
            thread::spawn(move || {
                let code = run_media(&app, window, loaded);
                app.exit(code);
            });
        }
        "bench" => {
            let count: usize = env::var("PHASE0_SERVICES")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(0);
            let loaded = Arc::new(Mutex::new(Vec::new()));
            let mut windows = Vec::new();
            for index in 0..count {
                let (label, url) = BENCH_SERVICES[index % BENCH_SERVICES.len()];
                let label = format!("{label}-{index}");
                windows.push(build_window(&app, &label, url, &base, &loaded, false)?);
            }
            let ready_ms = started.elapsed().as_millis();
            println!("-- ui_ready_ms {ready_ms}");
            thread::spawn(move || {
                let code = run_bench(&app, count, windows, loaded, started);
                app.exit(code);
            });
        }
        other => {
            eprintln!("PHASE0_MODE tidak dikenal: {other}");
            app.exit(2);
        }
    }
    Ok(())
}

fn build_window(
    app: &AppHandle,
    label: &str,
    url: &str,
    base: &Path,
    loaded: &Loaded,
    allow_notifications: bool,
) -> tauri::Result<WebviewWindow> {
    let data_dir = base.join("data").join(label);
    let _ = fs::create_dir_all(&data_dir);
    let parsed = Url::parse(url).map_err(tauri::Error::InvalidUrl)?;
    let loaded = loaded.clone();
    let label_owned = label.to_owned();
    let mut builder = WebviewWindowBuilder::new(app, label, WebviewUrl::External(parsed))
        .title(format!("Phase 0 — {label}"))
        .inner_size(900.0, 650.0)
        .data_directory(data_dir)
        .on_page_load(move |_window, payload| {
            if matches!(payload.event(), PageLoadEvent::Finished) {
                if let Ok(mut list) = loaded.lock() {
                    if !list.iter().any(|item| item == &label_owned) {
                        list.push(label_owned.clone());
                    }
                }
            }
        });
    if allow_notifications {
        builder = builder.on_permission_request(|_webview, kind| match kind {
            PermissionKind::Notifications | PermissionKind::Microphone | PermissionKind::Camera => {
                PermissionResponse::Allow
            }
            _ => PermissionResponse::Deny,
        });
    }
    builder.build()
}

fn wait_loaded(loaded: &Loaded, labels: &[&str], timeout: Duration) -> Vec<String> {
    let deadline = Instant::now() + timeout;
    loop {
        let current = loaded.lock().map(|list| list.clone()).unwrap_or_default();
        if labels
            .iter()
            .all(|name| current.iter().any(|item| item == name))
        {
            return current;
        }
        if Instant::now() >= deadline {
            return current;
        }
        thread::sleep(Duration::from_millis(150));
    }
}

#[allow(deprecated)]
fn eval(window: &WebviewWindow, script: &str) -> Result<String, String> {
    let (tx, rx) = mpsc::channel();
    let script = script.to_owned();
    window
        .with_webview(move |platform| {
            #[cfg(target_os = "linux")]
            {
                use webkit2gtk::WebViewExt;
                let view = platform.inner();
                view.run_javascript(&script, None::<&gio::Cancellable>, move |result| {
                    let value = match result {
                        Ok(result) => result
                            .js_value()
                            .map(|value| value.to_string())
                            .unwrap_or_else(|| "null".to_owned()),
                        Err(error) => format!("error:{error}"),
                    };
                    let _ = tx.send(value);
                });
            }
            #[cfg(not(target_os = "linux"))]
            {
                let _ = (script, tx);
                let _ = platform;
            }
        })
        .map_err(|error| format!("with_webview: {error}"))?;
    rx.recv_timeout(Duration::from_secs(15))
        .map_err(|error| format!("eval timeout: {error}"))
}

fn record(pass: &mut u32, fail: &mut u32, ok: bool, label: &str, detail: &str) {
    println!(
        "{}\n    {label}\n    {detail}",
        if ok { "PASS" } else { "FAIL" }
    );
    if ok {
        *pass += 1;
    } else {
        *fail += 1;
    }
}

fn finish(pass: u32, fail: u32) -> i32 {
    println!("-- ringkasan: {pass} pass, {fail} fail");
    if fail == 0 {
        0
    } else {
        1
    }
}

const READ_STATE: &str = "JSON.stringify([document.cookie, localStorage.getItem('phase0_marker')])";

fn run_isolation(
    app: &AppHandle,
    a: WebviewWindow,
    b: WebviewWindow,
    inspect: bool,
    loaded: Loaded,
) -> i32 {
    let current = wait_loaded(
        &loaded,
        &["account-a", "account-b"],
        Duration::from_secs(60),
    );
    if !current.iter().any(|item| item == "account-a")
        || !current.iter().any(|item| item == "account-b")
    {
        println!("FAIL halaman HTTPS gagal dimuat");
        return 1;
    }
    let _ = app; // keep handle alive while worker runs
    let mut pass = 0;
    let mut fail = 0;

    if inspect {
        let a_state = eval(&a, READ_STATE).unwrap_or_else(|e| e);
        let b_state = eval(&b, READ_STATE).unwrap_or_else(|e| e);
        println!("-- restart A: {a_state}\n-- restart B: {b_state}");
        record(
            &mut pass,
            &mut fail,
            a_state.contains("phase0_session=alpha") && a_state.contains("\"alpha\""),
            "cookie + localStorage A bertahan setelah restart",
            &format!("A = {a_state}"),
        );
        record(
            &mut pass,
            &mut fail,
            b_state.contains("phase0_session=beta") && b_state.contains("\"beta\""),
            "cookie + localStorage B bertahan setelah restart",
            &format!("B = {b_state}"),
        );
        return finish(pass, fail);
    }

    let seed_a =
        "document.cookie = 'phase0_session=alpha; path=/; Max-Age=3600; Secure; SameSite=Lax'; \
                  localStorage.setItem('phase0_marker', 'alpha'); 'ok'";
    let seed_b =
        "document.cookie = 'phase0_session=beta; path=/; Max-Age=3600; Secure; SameSite=Lax'; \
                  localStorage.setItem('phase0_marker', 'beta'); 'ok'";
    let _ = eval(&a, seed_a);
    let _ = eval(&b, seed_b);
    let a_state = eval(&a, READ_STATE).unwrap_or_else(|e| e);
    let b_state = eval(&b, READ_STATE).unwrap_or_else(|e| e);
    println!("-- state A: {a_state}\n-- state B: {b_state}");

    record(
        &mut pass,
        &mut fail,
        a_state.contains("alpha") && !a_state.contains("beta"),
        "cookie/localStorage A tidak terlihat di B",
        &format!("B = {b_state}"),
    );
    record(
        &mut pass,
        &mut fail,
        b_state.contains("beta") && !b_state.contains("alpha"),
        "cookie/localStorage B tidak terlihat di A",
        &format!("A = {a_state}"),
    );

    let logout_a = "document.cookie = 'phase0_session=; Max-Age=0; path=/; Secure; SameSite=Lax'; \
                    localStorage.removeItem('phase0_marker'); 'ok'";
    let _ = eval(&a, logout_a);
    let after_a = eval(&a, READ_STATE).unwrap_or_else(|e| e);
    let after_b = eval(&b, READ_STATE).unwrap_or_else(|e| e);
    record(
        &mut pass,
        &mut fail,
        !after_a.contains("phase0_session=alpha") && after_a.contains("null"),
        "logout A menghapus sesi A",
        &format!("A = {after_a}"),
    );
    record(
        &mut pass,
        &mut fail,
        after_b.contains("phase0_session=beta") && after_b.contains("\"beta\""),
        "logout A tidak memengaruhi B",
        &format!("B = {after_b}"),
    );

    // Isi ulang A agar uji restart membuktikan persistensi kedua sesi.
    // WebKitGTK menulis cookie persisten secara berkala; beri waktu flush.
    let _ = eval(&a, seed_a);
    thread::sleep(Duration::from_secs(3));
    println!(
        "-- direktori data: {}\n-- base: lihat PHASE0_BASE",
        app.path()
            .app_local_data_dir()
            .unwrap_or_default()
            .display()
    );
    finish(pass, fail)
}

fn webkit_pids() -> Vec<i32> {
    let mut pids = Vec::new();
    let Ok(entries) = fs::read_dir("/proc") else {
        return pids;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        let Ok(pid) = name.parse::<i32>() else {
            continue;
        };
        let Ok(cmdline) = fs::read(path.join("cmdline")) else {
            continue;
        };
        if cmdline
            .windows(b"WebKitWebProcess".len())
            .any(|window| window == b"WebKitWebProcess")
        {
            pids.push(pid);
        }
    }
    pids.sort_unstable();
    pids
}

fn run_services(app: &AppHandle, windows: Vec<WebviewWindow>, base: &Path, loaded: Loaded) -> i32 {
    let _ = app;
    let labels: Vec<&str> = SERVICES.iter().map(|(label, _)| *label).collect();
    let current = wait_loaded(&loaded, &labels, Duration::from_secs(60));
    let mut pass = 0;
    let mut fail = 0;
    for label in &labels {
        let ok = current.iter().any(|item| item == label);
        record(
            &mut pass,
            &mut fail,
            ok,
            &format!("webview {label} selesai memuat"),
            label,
        );
    }
    for (index, window) in windows.iter().enumerate() {
        let label = labels[index];
        let state = eval(
            window,
            "JSON.stringify([document.readyState, typeof window.Notification])",
        )
        .unwrap_or_else(|e| e);
        let dir = base.join("data").join(label);
        let populated = fs::read_dir(&dir)
            .map(|mut it| it.next().is_some())
            .unwrap_or(false);
        record(
            &mut pass,
            &mut fail,
            populated,
            &format!("direktori data {label} terisi"),
            &format!("{state}; dir={}", dir.display()),
        );
    }

    let pids = webkit_pids();
    println!("-- WebKitWebProcess: {pids:?}");
    record(
        &mut pass,
        &mut fail,
        pids.len() >= 2,
        "minimal dua proses web terpisah aktif",
        &format!("{} proses", pids.len()),
    );
    if let Some(pid) = pids.last() {
        let killed = unsafe { libc::kill(*pid, libc::SIGKILL) } == 0;
        println!("-- membunuh WebKitWebProcess {pid}: {killed}");
        thread::sleep(Duration::from_secs(2));
        let mut alive = 0;
        for window in &windows {
            let value = eval(window, "1 + 1").unwrap_or_else(|e| e);
            if value.trim() == "2" {
                alive += 1;
            }
        }
        record(
            &mut pass,
            &mut fail,
            alive >= 2,
            "inti dan webview lain tetap hidup setelah satu proses web dimatikan",
            &format!("{alive}/{} webview merespons", windows.len()),
        );
    }
    finish(pass, fail)
}

fn connect_notification(
    window: WebviewWindow,
    received: Arc<AtomicBool>,
    native_ok: Arc<AtomicBool>,
) {
    let _ = window.with_webview(move |platform| {
        #[cfg(target_os = "linux")]
        {
            use webkit2gtk::{NotificationExt, WebViewExt};
            let view = platform.inner();
            view.connect_show_notification(move |_view, notification| {
                let title = notification
                    .title()
                    .map(|v| v.to_string())
                    .unwrap_or_default();
                let body = notification
                    .body()
                    .map(|v| v.to_string())
                    .unwrap_or_default();
                println!("-- web-notification: {title} | {body}");
                let ok = send_native(&title, &body);
                native_ok.store(ok, Ordering::SeqCst);
                received.store(true, Ordering::SeqCst);
                true
            });
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (platform, received, native_ok);
        }
    });
}

fn send_native(title: &str, body: &str) -> bool {
    let Ok(connection) = gio::bus_get_sync(gio::BusType::Session, None::<&gio::Cancellable>) else {
        return false;
    };
    let hints: HashMap<String, glib::Variant> = HashMap::new();
    let actions: Vec<String> = Vec::new();
    let params = (
        "Ferdium Phase 0",
        0u32,
        "dialog-information",
        title,
        body,
        actions,
        hints,
        5000i32,
    )
        .to_variant();
    let Some(reply_type) = glib::VariantTy::new("(u)").ok() else {
        return false;
    };
    let reply = connection.call_sync(
        Some("org.freedesktop.Notifications"),
        "/org/freedesktop/Notifications",
        "org.freedesktop.Notifications",
        "Notify",
        Some(&params),
        Some(reply_type),
        gio::DBusCallFlags::NONE,
        5000,
        None::<&gio::Cancellable>,
    );
    println!("-- native-notify dbus: {}", reply.is_ok());
    reply.is_ok()
}

fn run_notification(
    app: &AppHandle,
    window: WebviewWindow,
    loaded: Loaded,
    received: Arc<AtomicBool>,
    native_ok: Arc<AtomicBool>,
) -> i32 {
    let _ = app;
    let current = wait_loaded(&loaded, &["notify"], Duration::from_secs(30));
    if !current.iter().any(|item| item == "notify") {
        println!("FAIL halaman notifikasi gagal dimuat");
        return 1;
    }
    let _ = eval(
        &window,
        "Notification.requestPermission().then(p => { window.__phase0_perm = p; })",
    );
    thread::sleep(Duration::from_millis(800));
    let permission = eval(&window, "Notification.permission").unwrap_or_else(|e| e);
    let _ = eval(
        &window,
        "new Notification('Phase 0', { body: 'notifikasi web ke native' }); 'ok'",
    );
    let deadline = Instant::now() + Duration::from_secs(5);
    while !received.load(Ordering::SeqCst) && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(100));
    }
    let mut pass = 0;
    let mut fail = 0;
    record(
        &mut pass,
        &mut fail,
        permission.contains("granted"),
        "izin Web Notification diberikan",
        &permission,
    );
    record(
        &mut pass,
        &mut fail,
        received.load(Ordering::SeqCst),
        "sinyal show-notification WebKit diterima",
        &format!("received={}", received.load(Ordering::SeqCst)),
    );
    record(
        &mut pass,
        &mut fail,
        native_ok.load(Ordering::SeqCst),
        "notifikasi native D-Bus terkirim",
        &format!("native_ok={}", native_ok.load(Ordering::SeqCst)),
    );
    finish(pass, fail)
}

fn run_media(app: &AppHandle, window: WebviewWindow, loaded: Loaded) -> i32 {
    let _ = app;
    let current = wait_loaded(&loaded, &["media"], Duration::from_secs(20));
    if !current.iter().any(|item| item == "media") {
        println!("FAIL halaman media gagal dimuat");
        return 1;
    }
    let _ = eval(
        &window,
        "setTimeout(() => window.__runMedia(), 0); 'scheduled'",
    );
    let deadline = Instant::now() + Duration::from_secs(25);
    let mut raw = String::new();
    while Instant::now() < deadline {
        let value = eval(&window, "window.__mediaResult || 'pending'").unwrap_or_else(|e| e);
        if value == "pending" || value.starts_with("error:") {
            thread::sleep(Duration::from_millis(250));
            continue;
        }
        if !value.is_empty() {
            raw = value;
            break;
        }
        thread::sleep(Duration::from_millis(250));
    }
    println!("-- media result: {raw}");
    let mut pass = 0;
    let mut fail = 0;
    let parsed: Option<serde_json::Value> = serde_json::from_str(raw.trim_matches('"')).ok();
    let Some(value) = parsed else {
        record(
            &mut pass,
            &mut fail,
            false,
            "hasil media dapat diparse",
            &raw,
        );
        return finish(pass, fail);
    };
    for name in ["mp4-h264-aac", "webm-vp8-opus"] {
        let item = value.get(name);
        let can_play = item
            .and_then(|v| v.get("canPlay"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let loaded_ok = item
            .and_then(|v| v.get("loaded"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let width = item
            .and_then(|v| v.get("width"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let played = item
            .and_then(|v| v.get("played"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let error = item
            .and_then(|v| v.get("error"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        record(
            &mut pass,
            &mut fail,
            loaded_ok && width > 0 && played && error.is_empty(),
            &format!("{name} decode + render"),
            &format!(
                "canPlay={can_play:?}, loaded={loaded_ok}, width={width}, played={played}, error={error:?}"
            ),
        );
    }
    finish(pass, fail)
}

fn run_bench(
    app: &AppHandle,
    count: usize,
    windows: Vec<WebviewWindow>,
    loaded: Loaded,
    started: Instant,
) -> i32 {
    let _ = app;
    let labels: Vec<String> = (0..count)
        .map(|index| format!("{}-{index}", BENCH_SERVICES[index % BENCH_SERVICES.len()].0))
        .collect();
    let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
    if count > 0 {
        let _ = wait_loaded(&loaded, &refs, Duration::from_secs(45));
    }
    println!("-- all_loaded_ms {}", started.elapsed().as_millis());
    println!(
        "-- windows {} loaded {}",
        windows.len(),
        loaded.lock().map(|v| v.len()).unwrap_or(0)
    );
    let hold: u64 = env::var("PHASE0_HOLD_SECS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(2);
    thread::sleep(Duration::from_secs(hold));
    0
}
