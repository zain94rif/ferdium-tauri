//! Phase 0 gate: apakah dua WebKitGTK webview dalam satu proses bisa memiliki
//! sesi terpisah? Eksperimen ini bukan produk; ia tidak masuk workspace.
//!
//! Jalankan di Xvfb: xvfb-run -a cargo run -p phase0-isolation

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use gtk::prelude::*;
use webkit2gtk::{
    CookieManager, CookieManagerExt, LoadEvent, URISchemeRequestExt, WebContext, WebContextExt,
    WebView, WebViewExt, WebsiteDataManager, WebsiteDataManagerExt,
};

const SCHEME: &str = "ferdium-test";
const PAGE: &str = "<!doctype html><html><body><h1>phase0</h1></body></html>";

struct Fixture {
    view: WebView,
    loaded: Arc<AtomicBool>,
    cookie_manager: CookieManager,
}

fn new_fixture(dir: &std::path::Path, scheme: &str) -> Fixture {
    std::fs::create_dir_all(dir).expect("gagal membuat direktori data uji");

    let manager = WebsiteDataManager::builder()
        .base_data_directory(dir.to_string_lossy())
        .base_cache_directory(dir.join("cache").to_string_lossy())
        .build();
    let context = WebContext::builder().website_data_manager(&manager).build();

    // Skema buatan/file: tidak ada server HTTP dan tidak ada listener jaringan.
    let url = if scheme == "file" {
        let page = dir.join("index.html");
        std::fs::write(&page, PAGE).expect("gagal menulis halaman uji");
        format!("file://{}", page.display())
    } else {
        context.register_uri_scheme(scheme, |request| {
            let bytes = glib::Bytes::from_static(PAGE.as_bytes());
            let stream = gio::MemoryInputStream::from_bytes(&bytes);
            request.finish(&stream, PAGE.len() as i64, Some("text/html"));
        });
        format!("{scheme}://account.local/")
    };

    let view = WebView::builder().web_context(&context).build();
    let loaded = Arc::new(AtomicBool::new(false));
    let flag = loaded.clone();
    view.connect_load_changed(move |_, event| {
        if event == LoadEvent::Finished {
            flag.store(true, Ordering::SeqCst);
        }
    });
    view.load_uri(&url);

    let cookie_manager = manager
        .cookie_manager()
        .expect("WebsiteDataManager harus punya cookie manager");

    Fixture {
        view,
        loaded,
        cookie_manager,
    }
}

async fn ready(fixture: &Fixture) -> bool {
    for _ in 0..200 {
        if fixture.loaded.load(Ordering::SeqCst) {
            return true;
        }
        glib::timeout_future(Duration::from_millis(25)).await;
    }
    false
}

#[allow(deprecated)]
async fn eval(view: &WebView, script: &str) -> String {
    match view.run_javascript_future(script).await {
        Ok(result) => result
            .js_value()
            .map(|value| value.to_string())
            .unwrap_or_else(|| "<null>".to_owned()),
        Err(error) => format!("<error: {error}>"),
    }
}

fn record(results: &mut Vec<bool>, label: &str, ok: bool, detail: &str) {
    println!(
        "{}\n    {label}\n    {detail}",
        if ok { "PASS" } else { "FAIL" }
    );
    results.push(ok);
}

fn kill_one_web_process() -> usize {
    let mut pids = Vec::new();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return 0;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        let Ok(pid) = name.parse::<i32>() else {
            continue;
        };
        let Ok(cmdline) = std::fs::read(path.join("cmdline")) else {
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
    let Some(pid) = pids.first() else {
        return 0;
    };
    if unsafe { libc::kill(*pid, libc::SIGKILL) } == 0 {
        1
    } else {
        0
    }
}

fn main() {
    gtk::init().expect("GTK gagal diinit (butuh DISPLAY / Xvfb)");

    let scheme = std::env::var("PHASE0_SCHEME").unwrap_or_else(|_| SCHEME.to_owned());
    println!("-- skema uji: {scheme}");
    let base = std::env::temp_dir().join(format!("ferdium-phase0-{}", std::process::id()));
    let a = new_fixture(&base.join("account-a"), &scheme);
    let b = new_fixture(&base.join("account-b"), &scheme);

    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("Phase 0 — isolasi sesi");
    window.set_default_size(720, 360);
    let layout = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    layout.pack_start(&a.view, true, true, 0);
    layout.pack_start(&b.view, true, true, 0);
    window.add(&layout.clone());
    let window = window.clone();
    window.connect_destroy(|_| gtk::main_quit());
    window.show_all();

    let loop_main = glib::MainLoop::new(None, false);
    let loop_guard = loop_main.clone();
    let exit_code = Arc::new(AtomicI32::new(0));
    let code_guard = exit_code.clone();
    glib::spawn_future_local(async move {
        let mut results = Vec::new();

        if let Ok(dir) = std::env::var("PHASE0_INSPECT") {
            let fixture = new_fixture(std::path::Path::new(&dir), &scheme);
            layout.pack_start(&fixture.view, true, true, 0);
            window.show_all();
            let read = "JSON.stringify([document.cookie, localStorage.getItem('account')])";
            let value = if ready(&fixture).await {
                eval(&fixture.view, read).await
            } else {
                "<timeout>".to_owned()
            };
            println!("-- inspect {dir}: {value}");
            loop_guard.quit();
            return;
        }

        if !ready(&a).await || !ready(&b).await {
            println!("FAIL halaman uji gagal dimuat pada skema {scheme}");
            code_guard.store(1, Ordering::SeqCst);
            loop_guard.quit();
            return;
        }

        let seed = "document.cookie = 'session=A; path=/; SameSite=Lax'; \
                    localStorage.setItem('account', 'A'); 'ok'";
        let seed_b = "document.cookie = 'session=B; path=/; SameSite=Lax'; \
                      localStorage.setItem('account', 'B'); 'ok'";
        let _ = eval(&a.view, seed).await;
        let _ = eval(&b.view, seed_b).await;

        for (fixture, value) in [(&a, "A"), (&b, "B")] {
            let mut cookie = soup::Cookie::new("session", value, "account.local", "/", 3600);
            let added = fixture.cookie_manager.add_cookie_future(&mut cookie).await;
            println!("-- cookie {value} ditambahkan: {}", added.is_ok());
        }

        let read = "JSON.stringify([document.cookie, localStorage.getItem('account')])";
        let value_a = eval(&a.view, read).await;
        let value_b = eval(&b.view, read).await;
        println!("-- state A: {value_a}\n-- state B: {value_b}");

        let cookies_tersedia = value_a.contains("session=") && value_b.contains("session=");
        if cookies_tersedia {
            record(
                &mut results,
                "cookie A tidak terlihat di B",
                !value_b.contains("session=A"),
                &format!("B = {value_b}"),
            );
            record(
                &mut results,
                "cookie B tidak terlihat di A",
                !value_a.contains("session=B"),
                &format!("A = {value_a}"),
            );
        } else {
            println!(
                "INFO cookie tidak tersedia untuk skema {scheme}; isolasi diuji via localStorage"
            );
        }
        record(
            &mut results,
            "localStorage A tidak terlihat di B",
            !value_b.contains("\"A\""),
            &format!("B = {value_b}"),
        );
        record(
            &mut results,
            "localStorage B tidak terlihat di A",
            !value_a.contains("\"B\""),
            &format!("A = {value_a}"),
        );

        let logout = "document.cookie = 'session=; Max-Age=0; path=/'; \
                      localStorage.removeItem('account'); 'ok'";
        let _ = eval(&a.view, logout).await;
        #[allow(deprecated)]
        a.cookie_manager.delete_all_cookies();
        let after_logout_a = eval(&a.view, read).await;
        let after_logout_b = eval(&b.view, read).await;
        record(
            &mut results,
            "logout A menghapus sesi A",
            after_logout_a.contains("null"),
            &format!("A = {after_logout_a}"),
        );
        record(
            &mut results,
            "logout A tidak memengaruhi B",
            after_logout_b.contains("\"B\""),
            &format!("B = {after_logout_b}"),
        );

        let killed = kill_one_web_process();
        println!("-- WebKitWebProcess dihentikan paksa: {killed}");
        glib::timeout_future(Duration::from_secs(2)).await;
        let after_crash_a = eval(&a.view, "JSON.stringify(1 + 1)").await;
        let after_crash_b = eval(&b.view, "JSON.stringify(2 + 2)").await;
        let survivor = ["2", "\"2\""].contains(&after_crash_a.as_str())
            || ["4", "\"4\""].contains(&after_crash_b.as_str());
        record(
            &mut results,
            "inti dan webview lain tetap hidup setelah 1 web process dimatikan",
            survivor,
            &format!("eval A = {after_crash_a}, eval B = {after_crash_b}"),
        );

        println!("-- direktori data: {}", base.display());
        let failed = results.iter().filter(|ok| !**ok).count();
        println!(
            "-- ringkasan: {} pass, {} fail",
            results.len() - failed,
            failed
        );
        code_guard.store(if failed == 0 { 0 } else { 1 }, Ordering::SeqCst);
        loop_guard.quit();
    });

    loop_main.run();
    std::process::exit(exit_code.load(Ordering::SeqCst));
}
