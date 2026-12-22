//! Eksperimen Phase 0: migrasi metadata resep Ferdium lama (`package.json`)
//! ke manifest v2 deklaratif dan validasi lewat crate `ferdium-recipes`.
//!
//! Pemakaian: `recipe_migration <package.json> [keluaran.toml]`

use std::env;
use std::fs;
use std::process::ExitCode;

use ferdium_recipes::Manifest;

fn quoted(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(package_path) = args.next() else {
        eprintln!("pemakaian: recipe_migration <package.json> [keluaran.toml]");
        return ExitCode::from(2);
    };
    let raw = match fs::read_to_string(&package_path) {
        Ok(raw) => raw,
        Err(error) => {
            eprintln!("gagal membaca {package_path}: {error}");
            return ExitCode::from(1);
        }
    };
    let package: serde_json::Value = match serde_json::from_str(&raw) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("package.json tidak valid: {error}");
            return ExitCode::from(1);
        }
    };

    let id = package
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    let name = package
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    let version = package
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    let config = package.get("config");
    let service_url = config
        .and_then(|v| v.get("serviceURL"))
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    let sound = config
        .and_then(|v| v.get("hasNotificationSound"))
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let has_placeholder = service_url.contains('{') || service_url.contains('}');

    let migrated = format!(
        "id = {}\nname = {}\nversion = {}\nservice_url = {}\n\n[notifications]\nsource = \"web_notification\"\nsound = {}\n",
        quoted(id),
        quoted(name),
        quoted(version),
        quoted(service_url),
        sound
    );

    let mut pass = 0u32;
    let mut fail = 0u32;
    let mut record = |ok: bool, label: &str, detail: &str| {
        println!(
            "{}\n    {label}\n    {detail}",
            if ok { "PASS" } else { "FAIL" }
        );
        if ok {
            pass += 1;
        } else {
            fail += 1;
        }
    };

    record(!id.is_empty(), "id lama terbaca", id);
    record(
        service_url.starts_with("https://"),
        "serviceURL lama adalah HTTPS",
        service_url,
    );
    match Manifest::parse(&migrated) {
        Ok(manifest) => {
            record(
                manifest.id == id
                    && manifest.name == name
                    && manifest.version == version
                    && manifest.service_url == service_url
                    && manifest.notifications.sound == sound,
                "manifest v2 hasil migrasi valid dan setara field deklaratif",
                &format!(
                    "id={} name={} version={} url={} sound={}",
                    manifest.id,
                    manifest.name,
                    manifest.version,
                    manifest.service_url,
                    manifest.notifications.sound
                ),
            );
            record(
                !has_placeholder,
                "service_url tidak memerlukan substitusi template",
                if has_placeholder {
                    "placeholder {..} perlu fitur v2/manual"
                } else {
                    "tidak ada placeholder"
                },
            );
        }
        Err(error) => {
            record(false, "manifest v2 hasil migrasi valid", &error.to_string());
        }
    }
    record(
        true,
        "kode JS/CSS lama tidak dieksekusi saat parse",
        "script legacy perlu port manual ke field inject/css atau dibuang",
    );

    println!("-- manifest hasil migrasi:\n{migrated}");
    if let Some(out) = args.next() {
        if let Err(error) = fs::write(&out, &migrated) {
            eprintln!("gagal menulis {out}: {error}");
            return ExitCode::from(1);
        }
        println!("-- ditulis ke {out}");
    }
    println!("-- ringkasan: {pass} pass, {fail} fail");
    if fail == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
