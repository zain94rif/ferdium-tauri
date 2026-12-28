//! CLI headless `ferdiumctl` (FR-15).
//!
//! Memakai crate domain/storage/recipes yang sama dengan aplikasi Tauri.
//! Tidak membuka jendela, tidak memuat webview, dan tidak menjalankan server.

use std::path::Path;
use std::process::ExitCode;

use ferdium_domain::{NewService, RecipeId, ServiceId};
use ferdium_recipes::Manifest;
use ferdium_storage::Database;

type CliResult<T> = Result<T, String>;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match execute(&args) {
        Ok(output) => {
            if !output.is_empty() {
                println!("{output}");
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn execute(args: &[String]) -> CliResult<String> {
    let parsed = Parsed::parse(args)?;
    match parsed.command.as_str() {
        "list" => {
            parsed.reject_positionals()?;
            let db = open_database(&parsed)?;
            to_json(&db.list_services().map_err(storage_text)?)
        }
        "add" => {
            parsed.reject_positionals()?;
            let recipe_id = parsed.require("--recipe")?;
            let name = parsed.require("--name")?;
            let team = parsed.value("--team");
            if ferdium_recipes::find(&recipe_id)
                .map_err(recipe_text)?
                .is_none()
            {
                return Err(format!(
                    "validation.recipe_unknown: resep '{recipe_id}' tidak ada"
                ));
            }
            let new = NewService::new(
                RecipeId::new(recipe_id),
                &name,
                team.as_deref(),
                serde_json::json!({}),
            )
            .map_err(domain_text)?;
            let mut db = open_database(&parsed)?;
            let service = db.create_service(new, now_ms()).map_err(storage_text)?;
            to_json(&service)
        }
        "delete" => {
            parsed.require_positionals(1)?;
            let id = ServiceId::new(parsed.positionals[0].clone());
            let mut db = open_database(&parsed)?;
            db.delete_service(&id).map_err(storage_text)?;
            Ok(serde_json::json!({ "deleted": id.as_str() }).to_string())
        }
        "reorder" => {
            parsed.require_positionals_at_least(1)?;
            let ids: Vec<ServiceId> = parsed
                .positionals
                .iter()
                .cloned()
                .map(ServiceId::new)
                .collect();
            let mut db = open_database(&parsed)?;
            db.reorder_services(&ids, now_ms()).map_err(storage_text)?;
            Ok(serde_json::json!({ "reordered": ids.len() }).to_string())
        }
        "validate-recipe" => {
            parsed.require_positionals(1)?;
            let raw = std::fs::read_to_string(&parsed.positionals[0])
                .map_err(|error| format!("gagal membaca resep: {error}"))?;
            let manifest = Manifest::parse(&raw).map_err(recipe_text)?;
            to_json(&manifest.summary())
        }
        "smoke" => {
            parsed.reject_positionals()?;
            to_json(&smoke()?)
        }
        other => Err(format!("perintah tidak dikenal: {other}")),
    }
}

fn smoke() -> CliResult<serde_json::Value> {
    let mut db = Database::open_in_memory().map_err(storage_text)?;
    db.migrate().map_err(storage_text)?;
    let recipes = ferdium_recipes::builtin().map_err(recipe_text)?;
    let first = recipes
        .first()
        .ok_or_else(|| "katalog resep kosong".to_owned())?;
    let new = NewService::new(
        RecipeId::new(first.id.clone()),
        "Smoke",
        None,
        serde_json::json!({}),
    )
    .map_err(domain_text)?;
    let service = db.create_service(new, 1).map_err(storage_text)?;
    let listed = db.list_services().map_err(storage_text)?;
    if listed.len() != 1 || listed[0].id != service.id {
        return Err("layanan smoke tidak tersimpan".to_owned());
    }
    db.delete_service(&service.id).map_err(storage_text)?;
    if !db.list_services().map_err(storage_text)?.is_empty() {
        return Err("layanan smoke tidak terhapus".to_owned());
    }
    Ok(serde_json::json!({
        "migrated": true,
        "recipes": recipes.len(),
        "lifecycle": "ok",
    }))
}

fn open_database(parsed: &Parsed) -> CliResult<Database> {
    let path = parsed
        .value("--db")
        .or_else(|| {
            std::env::var("FERDIUM_DB")
                .ok()
                .filter(|value| !value.is_empty())
        })
        .ok_or_else(|| "path database wajib: --db <path> atau FERDIUM_DB".to_owned())?;
    let mut db = Database::open(Path::new(&path)).map_err(storage_text)?;
    db.migrate().map_err(storage_text)?;
    Ok(db)
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

fn to_json<T: serde::Serialize>(value: &T) -> CliResult<String> {
    serde_json::to_string_pretty(value).map_err(error_text)
}

fn error_text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn domain_text(error: ferdium_domain::DomainError) -> String {
    format!("{}: {error}", error.code())
}

fn storage_text(error: ferdium_storage::StorageError) -> String {
    format!("{}: {error}", error.code())
}

fn recipe_text(error: ferdium_recipes::ManifestError) -> String {
    format!("{}: {error}", error.code())
}

struct Parsed {
    command: String,
    positionals: Vec<String>,
    values: Vec<(String, String)>,
}

impl Parsed {
    fn parse(args: &[String]) -> CliResult<Self> {
        let Some((command, rest)) = args.split_first() else {
            return Err(
                "pakai: ferdiumctl <list|add|delete|reorder|validate-recipe|smoke> [opsi]".into(),
            );
        };
        let mut positionals = Vec::new();
        let mut values = Vec::new();
        let mut index = 0;
        while index < rest.len() {
            let arg = &rest[index];
            if let Some((flag, value)) = arg.split_once('=') {
                if flag.starts_with("--") {
                    values.push((flag.to_owned(), value.to_owned()));
                    index += 1;
                    continue;
                }
            }
            if matches!(arg.as_str(), "--db" | "--recipe" | "--name" | "--team") {
                let value = rest
                    .get(index + 1)
                    .ok_or_else(|| format!("nilai untuk {arg} tidak ada"))?;
                values.push((arg.clone(), value.clone()));
                index += 2;
                continue;
            }
            if arg.starts_with("--") {
                return Err(format!("opsi tidak dikenal: {arg}"));
            }
            positionals.push(arg.clone());
            index += 1;
        }
        Ok(Self {
            command: command.clone(),
            positionals,
            values,
        })
    }

    fn value(&self, name: &str) -> Option<String> {
        self.values
            .iter()
            .rev()
            .find(|(flag, _)| flag == name)
            .map(|(_, value)| value.clone())
    }

    fn require(&self, name: &str) -> CliResult<String> {
        self.value(name)
            .ok_or_else(|| format!("opsi {name} wajib diisi"))
    }

    fn reject_positionals(&self) -> CliResult<()> {
        if self.positionals.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "argumen posisi tidak diharapkan: {}",
                self.positionals.join(" ")
            ))
        }
    }

    fn require_positionals(&self, count: usize) -> CliResult<()> {
        if self.positionals.len() == count {
            Ok(())
        } else {
            Err(format!("butuh {count} argumen posisi"))
        }
    }

    fn require_positionals_at_least(&self, count: usize) -> CliResult<()> {
        if self.positionals.len() >= count {
            Ok(())
        } else {
            Err(format!("butuh minimal {count} argumen posisi"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn list_add_reorder_delete_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("ctl.sqlite3");
        let db_arg = db.to_str().unwrap();

        let added = execute(&args(&[
            "add", "--db", db_arg, "--recipe", "whatsapp", "--name", "Kerja", "--team", "Tim",
        ]))
        .unwrap();
        let service: serde_json::Value = serde_json::from_str(&added).unwrap();
        let id = service["id"].as_str().unwrap().to_owned();

        let second = execute(&args(&[
            "add",
            "--db",
            db_arg,
            "--recipe",
            "slack",
            "--name",
            "Komunitas",
        ]))
        .unwrap();
        let second: serde_json::Value = serde_json::from_str(&second).unwrap();
        let second_id = second["id"].as_str().unwrap().to_owned();

        let listed = execute(&args(&["list", "--db", db_arg])).unwrap();
        let services: serde_json::Value = serde_json::from_str(&listed).unwrap();
        assert_eq!(services.as_array().unwrap().len(), 2);

        execute(&args(&["reorder", "--db", db_arg, &second_id, &id])).unwrap();
        let listed = execute(&args(&["list", "--db", db_arg])).unwrap();
        let services: serde_json::Value = serde_json::from_str(&listed).unwrap();
        assert_eq!(services[0]["id"], second_id);

        execute(&args(&["delete", "--db", db_arg, &id])).unwrap();
        let listed = execute(&args(&["list", "--db", db_arg])).unwrap();
        let services: serde_json::Value = serde_json::from_str(&listed).unwrap();
        assert_eq!(services.as_array().unwrap().len(), 1);
    }

    #[test]
    fn rejects_unknown_recipe_and_invalid_name() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("ctl.sqlite3");
        let db_arg = db.to_str().unwrap();

        let error = execute(&args(&[
            "add",
            "--db",
            db_arg,
            "--recipe",
            "tidak-ada",
            "--name",
            "X",
        ]))
        .unwrap_err();
        assert!(error.contains("validation.recipe_unknown"));

        let error = execute(&args(&[
            "add", "--db", db_arg, "--recipe", "whatsapp", "--name", "   ",
        ]))
        .unwrap_err();
        assert!(error.contains("validation.service_name"));
    }

    #[test]
    fn validates_recipe_without_executing_code() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("recipe.toml");
        std::fs::write(
            &path,
            "id = \"contoh\"\nname = \"Contoh\"\nversion = \"1.0.0\"\n\
             service_url = \"https://example.com\"\n",
        )
        .unwrap();
        let output = execute(&args(&["validate-recipe", path.to_str().unwrap()])).unwrap();
        let summary: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(summary["id"], "contoh");
    }

    #[test]
    fn smoke_checks_shared_layer_without_gui() {
        let output = execute(&args(&["smoke"])).unwrap();
        let value: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(value["lifecycle"], "ok");
        assert_eq!(value["recipes"], 4);
    }

    #[test]
    fn requires_database_path() {
        let error = execute(&args(&["list"])).unwrap_err();
        assert!(error.contains("--db"));
    }
}
