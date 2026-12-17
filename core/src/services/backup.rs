//! Backups of the whole store: the database (through `pg_dump`) and the storage folders, in one
//! `.tar.gz` encrypted with `age` under a password the owner chooses. `restore_cli` reads it back.
//!
//! `PG_DUMP` and `PG_RESTORE` override the two programs (the production image ships both).
//! The database password reaches them through the environment, never through their arguments.

use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use age::secrecy::SecretString;
use axum::http::StatusCode;
use chrono::{DateTime, Timelike, Utc};
use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use loco_rs::{controller::ErrorDetail, prelude::*};
use percent_encoding::percent_decode_str;
use sea_orm::{ConnectionTrait, Database, DatabaseBackend, DatabaseConnection, Statement};
use serde::{Deserialize, Serialize};

use crate::{
    plugins::crypto,
    services::{
        audit::{self, AuditActor},
        storage,
    },
};

const BACKUPS_DIR: &str = "backups";
const SUFFIX: &str = ".tar.gz.age";
const MIN_PASSWORD: usize = 10;
const LINK_SECONDS: i64 = 300;

static RUNNING: AtomicBool = AtomicBool::new(false);

type AnyError = Box<dyn std::error::Error + Send + Sync>;

#[derive(Serialize, Deserialize)]
struct Manifest {
    format: u32,
    version: String,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct BackupFile {
    pub name: String,
    pub size: u64,
    pub automatic: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct Overview {
    pub enabled: bool,
    pub hour_utc: i32,
    pub keep: i32,
    pub has_password: bool,
    pub running: bool,
    pub last_error: Option<String>,
    pub files: Vec<BackupFile>,
}

#[derive(Debug, Deserialize)]
pub struct SettingsInput {
    pub enabled: bool,
    pub hour_utc: i32,
    pub keep: i32,
    /// Absent or empty keeps the saved password.
    pub password: Option<String>,
}

struct Settings {
    enabled: bool,
    hour_utc: i32,
    keep: i32,
    password_encrypted: Option<String>,
    last_error: Option<String>,
    failed_recently: bool,
}

fn refuse(status: StatusCode, code: &str, message: &str) -> Error {
    Error::CustomError(status, ErrorDetail::new(code, message))
}

fn statement(sql: &str, values: Vec<sea_orm::Value>) -> Statement {
    Statement::from_sql_and_values(DatabaseBackend::Postgres, sql, values)
}

async fn settings(ctx: &AppContext) -> Result<Settings> {
    let row = ctx
        .db
        .query_one_raw(statement(
            "SELECT enabled, hour_utc, keep, password_encrypted, last_error,
                    COALESCE(last_error_at > now() - interval '1 hour', false) AS failed_recently
             FROM backup_settings WHERE id = 1",
            vec![],
        ))
        .await?
        .ok_or_else(|| Error::string("backup_settings row is missing"))?;
    Ok(Settings {
        enabled: row.try_get("", "enabled")?,
        hour_utc: row.try_get("", "hour_utc")?,
        keep: row.try_get("", "keep")?,
        password_encrypted: row.try_get("", "password_encrypted")?,
        last_error: row.try_get("", "last_error")?,
        failed_recently: row.try_get("", "failed_recently")?,
    })
}

fn dir(ctx: &AppContext) -> PathBuf {
    storage::root(ctx).join(BACKUPS_DIR)
}

fn valid_name(name: &str) -> bool {
    name.starts_with("oxidstore-")
        && name.ends_with(SUFFIX)
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
}

fn files(dir: &Path) -> Vec<BackupFile> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<BackupFile> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let meta = entry.metadata().ok()?;
            (valid_name(&name) && meta.is_file()).then(|| BackupFile {
                automatic: name.ends_with(&format!("-auto{SUFFIX}")),
                size: meta.len(),
                created_at: meta.modified().map(DateTime::<Utc>::from).unwrap_or_default(),
                name,
            })
        })
        .collect();
    found.sort_by(|a, b| b.name.cmp(&a.name));
    found
}

pub async fn overview(ctx: &AppContext) -> Result<Overview> {
    let s = settings(ctx).await?;
    Ok(Overview {
        enabled: s.enabled,
        hour_utc: s.hour_utc,
        keep: s.keep,
        has_password: s.password_encrypted.is_some(),
        running: RUNNING.load(Ordering::SeqCst),
        last_error: s.last_error,
        files: files(&dir(ctx)),
    })
}

pub async fn update_settings(
    ctx: &AppContext,
    input: SettingsInput,
    actor: &AuditActor,
) -> Result<Overview> {
    if !(0..24).contains(&input.hour_utc) || !(1..=365).contains(&input.keep) {
        return Err(refuse(
            StatusCode::BAD_REQUEST,
            "invalid_backup_settings",
            "hour_utc must be 0-23 and keep must be 1-365",
        ));
    }
    let password = input.password.filter(|p| !p.is_empty());
    if password.as_ref().is_some_and(|p| p.chars().count() < MIN_PASSWORD) {
        return Err(refuse(
            StatusCode::BAD_REQUEST,
            "weak_backup_password",
            "the backup password needs at least 10 characters",
        ));
    }
    let encrypted = password.as_deref().map(crypto::encrypt_secret).transpose()?;
    if input.enabled && encrypted.is_none() && settings(ctx).await?.password_encrypted.is_none() {
        return Err(refuse(
            StatusCode::BAD_REQUEST,
            "backup_password_required",
            "set a backup password first",
        ));
    }
    ctx.db
        .execute_raw(statement(
            "UPDATE backup_settings
             SET enabled = $1, hour_utc = $2, keep = $3,
                 password_encrypted = COALESCE($4, password_encrypted),
                 last_error = NULL, last_error_at = NULL
             WHERE id = 1",
            vec![
                input.enabled.into(),
                input.hour_utc.into(),
                input.keep.into(),
                encrypted.into(),
            ],
        ))
        .await?;
    audit::record(
        &ctx.db,
        actor,
        "backup.settings_updated",
        "backup",
        "settings",
        serde_json::json!({
            "enabled": input.enabled,
            "hour_utc": input.hour_utc,
            "keep": input.keep,
            "password_changed": password.is_some(),
        }),
    )
    .await?;
    overview(ctx).await
}

/// Starts a backup in the background. The result shows up in `overview`.
pub async fn start(ctx: &AppContext, automatic: bool) -> Result<()> {
    let Some(encrypted) = settings(ctx).await?.password_encrypted else {
        return Err(refuse(
            StatusCode::BAD_REQUEST,
            "backup_password_required",
            "set a backup password first",
        ));
    };
    let password = crypto::decrypt_secret(&encrypted)?;
    if RUNNING.swap(true, Ordering::SeqCst) {
        return Err(refuse(
            StatusCode::CONFLICT,
            "backup_running",
            "a backup is already running",
        ));
    }
    let ctx = ctx.clone();
    tokio::spawn(async move {
        let (uri, folders, target) = (ctx.config.database.uri.clone(), folders(&ctx), dir(&ctx));
        let result = tokio::task::spawn_blocking(move || {
            create(&uri, &folders, &target, &password, automatic)
        })
        .await
        .unwrap_or_else(|e| Err(e.to_string().into()));

        let error = match result {
            Ok(name) => {
                tracing::info!(file = %name, "backup finished");
                if automatic {
                    prune(&ctx).await;
                }
                None
            }
            Err(e) => {
                tracing::error!(error = %e, "backup failed");
                Some(e.to_string())
            }
        };
        let saved = ctx
            .db
            .execute_raw(statement(
                "UPDATE backup_settings
                 SET last_error = $1, last_error_at = CASE WHEN $1::text IS NULL THEN NULL ELSE now() END
                 WHERE id = 1",
                vec![error.into()],
            ))
            .await;
        if let Err(e) = saved {
            tracing::error!(error = %e, "could not record the backup result");
        }
        RUNNING.store(false, Ordering::SeqCst);
    });
    Ok(())
}

async fn prune(ctx: &AppContext) {
    let Ok(s) = settings(ctx).await else { return };
    let dir = dir(ctx);
    for old in files(&dir)
        .into_iter()
        .filter(|f| f.automatic)
        .skip(s.keep.max(1) as usize)
    {
        if let Err(e) = fs::remove_file(dir.join(&old.name)) {
            tracing::warn!(file = %old.name, error = %e, "could not remove an old backup");
        }
    }
}

/// Makes the day's automatic backup once its hour has arrived.
async fn tick(ctx: &AppContext) -> Result<()> {
    let s = settings(ctx).await?;
    let now = Utc::now();
    if !s.enabled || s.failed_recently || (now.hour() as i32) < s.hour_utc {
        return Ok(());
    }
    let today = format!("oxidstore-{}", now.format("%Y-%m-%d"));
    let done = files(&dir(ctx))
        .iter()
        .any(|f| f.automatic && f.name.starts_with(&today));
    if done || RUNNING.load(Ordering::SeqCst) {
        return Ok(());
    }
    start(ctx, true).await
}

/// Starts the loop that makes the automatic backups.
pub fn spawn_scheduler(ctx: AppContext) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(300));
        loop {
            interval.tick().await;
            if let Err(e) = tick(&ctx).await {
                tracing::error!(error = %e, "automatic backup pass failed");
            }
        }
    });
}

pub async fn delete(ctx: &AppContext, name: &str, actor: &AuditActor) -> Result<()> {
    let path = dir(ctx).join(name);
    if !valid_name(name) || !path.is_file() {
        return Err(Error::NotFound);
    }
    fs::remove_file(path).map_err(|e| Error::string(&e.to_string()))?;
    audit::record(
        &ctx.db,
        actor,
        "backup.deleted",
        "backup",
        name,
        serde_json::json!({ "file": name }),
    )
    .await?;
    Ok(())
}

fn signing_key() -> Result<ring::hmac::Key> {
    Ok(ring::hmac::Key::new(
        ring::hmac::HMAC_SHA256,
        &crypto::signing_key()?,
    ))
}

fn link_message(name: &str, expires: i64) -> Vec<u8> {
    format!("backup-download\n{name}\n{expires}").into_bytes()
}

/// A download address that works for a few minutes, so the browser can stream the file itself.
pub async fn download_link(ctx: &AppContext, name: &str, actor: &AuditActor) -> Result<String> {
    if !valid_name(name) || !dir(ctx).join(name).is_file() {
        return Err(Error::NotFound);
    }
    let expires = Utc::now().timestamp() + LINK_SECONDS;
    let tag = ring::hmac::sign(&signing_key()?, &link_message(name, expires));
    let signature: String = tag.as_ref().iter().map(|b| format!("{b:02x}")).collect();
    audit::record(
        &ctx.db,
        actor,
        "backup.download_link",
        "backup",
        name,
        serde_json::json!({ "file": name }),
    )
    .await?;
    Ok(format!(
        "/api/v1/admin/backups/download?name={name}&expires={expires}&signature={signature}"
    ))
}

/// The file behind a valid, unexpired download address.
pub fn verified_path(ctx: &AppContext, name: &str, expires: i64, signature: &str) -> Result<PathBuf> {
    let bytes: Option<Vec<u8>> = if signature.len() == 64 && signature.is_ascii() {
        (0..64)
            .step_by(2)
            .map(|i| u8::from_str_radix(&signature[i..i + 2], 16).ok())
            .collect()
    } else {
        None
    };
    let key = signing_key()?;
    let valid = valid_name(name)
        && expires >= Utc::now().timestamp()
        && bytes.is_some_and(|sig| {
            ring::hmac::verify(&key, &link_message(name, expires), &sig).is_ok()
        });
    if !valid {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "invalid_link",
            "this download link is invalid or has expired",
        ));
    }
    let path = dir(ctx).join(name);
    if !path.is_file() {
        return Err(Error::NotFound);
    }
    Ok(path)
}

/// The folders that go into a backup, by their name inside the archive.
fn folders(ctx: &AppContext) -> Vec<(&'static str, PathBuf)> {
    vec![
        ("media", storage::media_dir(ctx)),
        ("private", storage::private_dir(ctx)),
        ("plugins", storage::plugins_dir(ctx)),
        ("themes", storage::themes_dir()),
    ]
}

fn pg_command(variable: &str, default: &str, uri: &str) -> std::result::Result<Command, AnyError> {
    let url = url::Url::parse(uri).map_err(|_| "the database address could not be read")?;
    let decode = |s: &str| percent_decode_str(s).decode_utf8_lossy().into_owned();
    let program = std::env::var(variable).unwrap_or_else(|_| default.to_string());
    let mut command = Command::new(program);
    command
        .env("PGHOST", url.host_str().unwrap_or("localhost"))
        .env("PGPORT", url.port().unwrap_or(5432).to_string())
        .env("PGUSER", decode(url.username()))
        .env("PGPASSWORD", decode(url.password().unwrap_or_default()))
        .env("PGDATABASE", decode(url.path().trim_start_matches('/')));
    for (key, value) in url.query_pairs() {
        if key == "sslmode" {
            command.env("PGSSLMODE", value.as_ref());
        }
    }
    Ok(command)
}

fn run(mut command: Command, what: &str) -> std::result::Result<(), AnyError> {
    let output = command
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{what} could not start: {e}"))?
        .wait_with_output()?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        let short: String = message.trim().chars().take(600).collect();
        return Err(format!("{what} failed: {short}").into());
    }
    Ok(())
}

/// Removes a file or folder when it goes out of scope, so a failure leaves nothing behind.
struct Temp(PathBuf);

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = if self.0.is_dir() {
            fs::remove_dir_all(&self.0)
        } else {
            fs::remove_file(&self.0)
        };
    }
}

fn private_file(path: &Path) -> io::Result<File> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

/// scrypt cost of the backup password, as a power of two. By default age tunes it to about a second
/// on the machine, and scrypt needs 1 KiB of memory per unit: 512 MiB or more on a fast CPU, which a
/// 512 MiB container cannot give. 2^17 takes 128 MiB, the minimum OWASP recommends for scrypt.
const SCRYPT_LOG_N: u8 = 17;

fn create(
    uri: &str,
    folders: &[(&str, PathBuf)],
    target: &Path,
    password: &str,
    automatic: bool,
) -> std::result::Result<String, AnyError> {
    fs::create_dir_all(target)?;
    let id = uuid::Uuid::new_v4();

    let dump = Temp(target.join(format!(".{id}.dump")));
    let mut command = pg_command("PG_DUMP", "pg_dump", uri)?;
    command
        .args(["--format=custom", "--no-owner", "--no-privileges"])
        .stdout(Stdio::from(private_file(&dump.0)?));
    run(command, "pg_dump")?;

    let partial = Temp(target.join(format!(".{id}.partial")));
    let mut recipient = age::scrypt::Recipient::new(SecretString::from(password.to_owned()));
    recipient.set_work_factor(SCRYPT_LOG_N);
    let encryptor = age::Encryptor::with_recipients(std::iter::once(&recipient as &dyn age::Recipient))?;
    let encrypted = encryptor.wrap_output(private_file(&partial.0)?)?;
    let mut tar = tar::Builder::new(GzEncoder::new(encrypted, Compression::fast()));
    tar.follow_symlinks(false);

    let now = Utc::now();
    let manifest = serde_json::to_vec(&Manifest {
        format: 1,
        version: env!("CARGO_PKG_VERSION").to_string(),
        created_at: now,
    })?;
    let mut header = tar::Header::new_gnu();
    header.set_size(manifest.len() as u64);
    header.set_mode(0o600);
    header.set_cksum();
    tar.append_data(&mut header, "manifest.json", manifest.as_slice())?;
    tar.append_path_with_name(&dump.0, "database.dump")?;
    for (name, path) in folders {
        if path.is_dir() {
            tar.append_dir_all(format!("files/{name}"), path)?;
        }
    }
    let file = tar.into_inner()?.finish()?.finish()?;
    file.sync_all()?;

    let kind = if automatic { "auto" } else { "manual" };
    let name = format!("oxidstore-{}-{kind}{SUFFIX}", now.format("%Y-%m-%d-%H%M%S"));
    fs::rename(&partial.0, target.join(&name))?;
    Ok(name)
}

/// What keeps a copy of a live store from e-mailing, charging or notifying anyone.
const LOCAL_COPY_SQL: &str = "
    UPDATE plugins SET is_active = false;
    UPDATE webhook_subscriptions SET is_active = false;
    DELETE FROM webhook_deliveries WHERE delivered_at IS NULL;
    UPDATE email_settings SET enabled = false;
    DELETE FROM email_outbox WHERE sent_at IS NULL;
    DO $$ BEGIN
        IF to_regclass('social_logins') IS NOT NULL THEN UPDATE social_logins SET enabled = false; END IF;
        IF to_regclass('backup_settings') IS NOT NULL THEN UPDATE backup_settings SET enabled = false; END IF;
    END $$;
";

const RESTORE_USAGE: &str = "usage: oxidstore restore <file.tar.gz.age> [--local] [--force]

  Stop the store first. The database comes from DATABASE_URL and the files go to STORAGE_PATH.
  The password is asked for, or read from BACKUP_PASSWORD.

  --local  for a copy on your own machine: plugins, webhooks, e-mail and social login start off
  --force  replace a database that already has data";

/// `oxidstore restore ...`. Runs before the app boots, so no worker touches the data meanwhile.
pub async fn restore_cli(args: &[String]) -> std::result::Result<(), AnyError> {
    let mut file = None;
    let (mut local, mut force) = (false, false);
    for arg in args {
        match arg.as_str() {
            "--local" => local = true,
            "--force" => force = true,
            other if !other.starts_with('-') && file.is_none() => file = Some(PathBuf::from(other)),
            _ => return Err(RESTORE_USAGE.into()),
        }
    }
    let file = file.ok_or(RESTORE_USAGE)?;
    let uri = std::env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is not set")?;
    let root = PathBuf::from(
        std::env::var("STORAGE_PATH").unwrap_or_else(|_| "/data/storage".to_string()),
    );
    let password = match std::env::var("BACKUP_PASSWORD") {
        Ok(p) if !p.is_empty() => p,
        _ => rpassword::prompt_password("Backup password: ")?,
    };

    let db = Database::connect(&uri)
        .await
        .map_err(|_| "could not connect to the database")?;
    if !force && has_data(&db).await? {
        return Err("the database already has a store in it. Nothing was changed.\n\
                    Run again with --force to replace it with the backup."
            .into());
    }

    println!("Opening the backup...");
    fs::create_dir_all(&root)?;
    let work = Temp(root.join(format!(".restore-{}", uuid::Uuid::new_v4())));
    fs::create_dir(&work.0)?;
    let manifest = unpack(&file, &password, &work.0)?;
    let theirs = semver::Version::parse(&manifest.version)?;
    let ours = semver::Version::parse(env!("CARGO_PKG_VERSION"))?;
    if manifest.format != 1 || theirs > ours {
        return Err(format!(
            "this backup was made by OxidStore {theirs} and this is {ours}. Use {theirs} or newer."
        )
        .into());
    }

    println!(
        "Restoring the database (backup of {}, OxidStore {theirs})...",
        manifest.created_at.format("%Y-%m-%d %H:%M UTC")
    );
    let mut command = pg_command("PG_RESTORE", "pg_restore", &uri)?;
    let database = url::Url::parse(&uri)?.path().trim_start_matches('/').to_string();
    command
        .args(["--clean", "--if-exists", "--no-owner", "--no-privileges", "--single-transaction"])
        .arg(format!("--dbname={}", percent_decode_str(&database).decode_utf8_lossy()))
        .stdin(Stdio::from(File::open(work.0.join("database.dump"))?));
    run(command, "pg_restore")?;

    if local {
        println!("Turning off plugins, webhooks, e-mail and social login...");
        db.execute_unprepared(LOCAL_COPY_SQL).await.map_err(|e| {
            format!("the data was restored but it could NOT be made safe for a local copy: {e}\nDo not start the store.")
        })?;
    }

    println!("Restoring the files...");
    let env_dir = |name: &str, default: PathBuf| {
        std::env::var(name)
            .ok()
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or(default)
    };
    for (name, target) in [
        ("media", root.join("media")),
        ("private", root.join("private")),
        ("plugins", env_dir("PLUGINS_PATH", root.join("plugins"))),
        ("themes", env_dir("STOREFRONT_PATH", root.join("themes"))),
    ] {
        let source = work.0.join("files").join(name);
        if source.is_dir() {
            replace_contents(&source, &target)?;
        }
    }

    println!("Done. Saved plugin and e-mail keys only open with the ENCRYPTION_KEY of the original store.");
    Ok(())
}

async fn has_data(db: &DatabaseConnection) -> std::result::Result<bool, AnyError> {
    let exists = db
        .query_one_raw(statement("SELECT to_regclass('users') IS NOT NULL AS found", vec![]))
        .await?
        .map(|row| row.try_get::<bool>("", "found"))
        .transpose()?
        .unwrap_or(false);
    if !exists {
        return Ok(false);
    }
    let row = db
        .query_one_raw(statement("SELECT EXISTS (SELECT 1 FROM users) AS found", vec![]))
        .await?;
    Ok(row.map(|r| r.try_get::<bool>("", "found")).transpose()?.unwrap_or(false))
}

fn unpack(file: &Path, password: &str, into: &Path) -> std::result::Result<Manifest, AnyError> {
    let decryptor = age::Decryptor::new(io::BufReader::new(File::open(file)?))
        .map_err(|_| "this file is not an OxidStore backup")?;
    let mut identity = age::scrypt::Identity::new(SecretString::from(password.to_owned()));
    // Backups from 0.0.22-beta were tuned by age to the machine, up to 2^20 or so.
    identity.set_max_work_factor(22);
    let reader = decryptor
        .decrypt(std::iter::once(&identity as &dyn age::Identity))
        .map_err(|_| "wrong password")?;
    let mut archive = tar::Archive::new(GzDecoder::new(reader));
    for entry in archive.entries()? {
        let mut entry = entry?;
        let kind = entry.header().entry_type();
        // Only plain files and folders: a link could point outside the store.
        if !(kind.is_file() || kind.is_dir()) {
            continue;
        }
        if !entry.unpack_in(into)? {
            return Err("the backup contains a path outside the store".into());
        }
    }
    // Read to the end, so a truncated or altered file is refused before anything is replaced.
    io::copy(&mut archive.into_inner(), &mut io::sink())?;
    let mut text = String::new();
    File::open(into.join("manifest.json"))?.read_to_string(&mut text)?;
    if !into.join("database.dump").is_file() {
        return Err("the backup has no database in it".into());
    }
    Ok(serde_json::from_str(&text)?)
}

/// Makes `target` hold exactly what `source` holds. `target` itself stays (it may be a mount).
fn replace_contents(source: &Path, target: &Path) -> io::Result<()> {
    fs::create_dir_all(target)?;
    for entry in fs::read_dir(target)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    copy_tree(source, target)
}

fn copy_tree(source: &Path, target: &Path) -> io::Result<()> {
    fs::create_dir_all(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let to = target.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &to)?;
        } else {
            fs::copy(entry.path(), &to)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch() -> Temp {
        let dir = std::env::temp_dir().join(format!("oxid-backup-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        Temp(dir)
    }

    #[test]
    fn only_backup_file_names_are_accepted() {
        assert!(valid_name("oxidstore-2026-12-17-060000-auto.tar.gz.age"));
        assert!(!valid_name("../oxidstore-x.tar.gz.age"));
        assert!(!valid_name("oxidstore-/etc.tar.gz.age"));
        assert!(!valid_name("other.tar.gz.age"));
    }

    #[test]
    fn replacing_a_folder_drops_what_the_backup_does_not_have() {
        let base = scratch();
        let (source, target) = (base.0.join("from"), base.0.join("to"));
        fs::create_dir_all(source.join("a")).unwrap();
        fs::write(source.join("a/new.txt"), "new").unwrap();
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("stale.txt"), "stale").unwrap();
        replace_contents(&source, &target).unwrap();
        assert_eq!(fs::read_to_string(target.join("a/new.txt")).unwrap(), "new");
        assert!(!target.join("stale.txt").exists());
    }
}
