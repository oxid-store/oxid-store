//! Layout of the store's persistent files. Everything lives under `STORAGE_PATH`:
//!
//! ```text
//! storage/
//! ├── media/    uploads kept locally (served at `/media`)
//! ├── private/  files sold with digital products. Never served directly
//! ├── plugins/  installed Wasm plugins
//! ├── themes/   uploaded storefront theme and its previous versions
//! ├── backups/  encrypted backups made from the Admin
//! └── logs/     application log files
//! ```
//!
//! `PLUGINS_PATH` and `STOREFRONT_PATH` still override their folder.

use std::{
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
};

use loco_rs::app::AppContext;

const DEFAULT_ROOT: &str = "/data/storage";
const MEDIA_DIR: &str = "media";
const PRIVATE_DIR: &str = "private";
const PLUGINS_DIR: &str = "plugins";
const THEMES_DIR: &str = "themes";
const LOGS_DIR: &str = "logs";

/// Folders used before everything moved under the storage root.
const LEGACY_PLUGINS: &str = "/data/plugins";
const LEGACY_THEMES: &str = "/data/storefront";

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .map(PathBuf::from)
}

fn setting_path(ctx: &AppContext, key: &str) -> Option<PathBuf> {
    ctx.config
        .settings
        .as_ref()
        .and_then(|settings| settings.get(key))
        .and_then(|value| value.as_str())
        .filter(|value| !value.trim().is_empty())
        .map(PathBuf::from)
}

fn env_root() -> PathBuf {
    env_path("STORAGE_PATH").unwrap_or_else(|| PathBuf::from(DEFAULT_ROOT))
}

pub fn root(ctx: &AppContext) -> PathBuf {
    setting_path(ctx, "storage_path").unwrap_or_else(env_root)
}

pub fn media_dir(ctx: &AppContext) -> PathBuf {
    root(ctx).join(MEDIA_DIR)
}

/// Files that must never be reachable by URL, such as the files of digital products.
pub fn private_dir(ctx: &AppContext) -> PathBuf {
    root(ctx).join(PRIVATE_DIR)
}

pub fn plugins_dir(ctx: &AppContext) -> PathBuf {
    setting_path(ctx, "plugins_path")
        .or_else(|| env_path("PLUGINS_PATH"))
        .unwrap_or_else(|| root(ctx).join(PLUGINS_DIR))
}

pub fn themes_dir() -> PathBuf {
    env_path("STOREFRONT_PATH").unwrap_or_else(|| env_root().join(THEMES_DIR))
}

/// Creates the folders and brings files from the previous layout, without deleting the source.
pub fn prepare(ctx: &AppContext) -> io::Result<()> {
    let root = root(ctx);
    let (media, plugins, themes) = (media_dir(ctx), plugins_dir(ctx), themes_dir());
    for dir in [&root, &media, &plugins, &themes, &root.join(LOGS_DIR), &private_dir(ctx)] {
        fs::create_dir_all(dir)?;
    }

    // Media used to sit directly in the storage root.
    migrate(
        &root,
        &media,
        &root.join(".migrated-media"),
        &[MEDIA_DIR, PLUGINS_DIR, THEMES_DIR, LOGS_DIR, PRIVATE_DIR, "backups", "lost+found"],
    )?;
    migrate(
        Path::new(LEGACY_PLUGINS),
        &plugins,
        &root.join(".migrated-plugins"),
        &[],
    )?;
    migrate(
        Path::new(LEGACY_THEMES),
        &themes,
        &root.join(".migrated-themes"),
        &[],
    )?;
    Ok(())
}

/// Copies `source` into `target` once. A `target` that already has files is left alone, unless a
/// previous copy into it was interrupted.
fn migrate(source: &Path, target: &Path, marker: &Path, skip: &[&str]) -> io::Result<()> {
    if marker.exists() || !source.is_dir() || same_dir(source, target) {
        return Ok(());
    }

    let mut entries = Vec::new();
    for entry in fs::read_dir(source)? {
        let name = entry?.file_name();
        let text = name.to_string_lossy();
        if !skip.contains(&text.as_ref()) && !text.starts_with(".migrat") {
            entries.push(name);
        }
    }
    if entries.is_empty() {
        return Ok(());
    }

    let pending = PathBuf::from(format!("{}.pending", marker.display()));
    if !pending.exists() && fs::read_dir(target)?.next().is_some() {
        tracing::warn!(
            source = %source.display(),
            target = %target.display(),
            "old files were not copied because the new folder is not empty"
        );
        return Ok(());
    }

    fs::write(&pending, b"")?;
    for name in &entries {
        copy_missing(&source.join(name), &target.join(name))?;
    }
    fs::rename(&pending, marker)?;
    tracing::info!(
        source = %source.display(),
        target = %target.display(),
        "old files copied to the new storage layout; the source was kept"
    );
    Ok(())
}

fn same_dir(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Recursive copy that never overwrites. Symbolic links are ignored.
fn copy_missing(source: &Path, target: &Path) -> io::Result<()> {
    let kind = fs::symlink_metadata(source)?.file_type();
    if kind.is_dir() {
        fs::create_dir_all(target)?;
        for entry in fs::read_dir(source)? {
            let name = entry?.file_name();
            copy_missing(&source.join(&name), &target.join(&name))?;
        }
    } else if kind.is_file() && !target.exists() {
        // Copy to a temporary name first, so an interrupted copy is never taken as complete.
        let mut temp = target
            .file_name()
            .map(OsStr::to_os_string)
            .unwrap_or_default();
        temp.push(".partial");
        let temp = target.with_file_name(temp);
        fs::copy(source, &temp)?;
        fs::rename(&temp, target)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oxid-storage-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn moves_root_media_once_and_keeps_the_source() {
        let root = scratch();
        let media = root.join(MEDIA_DIR);
        fs::create_dir_all(&media).unwrap();
        write(&root.join("products/1/a.png"), "a");
        write(&root.join("logs/app.log"), "log");
        let marker = root.join(".migrated-media");
        let skip = [MEDIA_DIR, LOGS_DIR];

        migrate(&root, &media, &marker, &skip).unwrap();

        assert_eq!(
            fs::read_to_string(media.join("products/1/a.png")).unwrap(),
            "a"
        );
        assert!(root.join("products/1/a.png").exists());
        assert!(!media.join("logs").exists());

        // A file deleted afterwards is not brought back.
        fs::remove_file(media.join("products/1/a.png")).unwrap();
        migrate(&root, &media, &marker, &skip).unwrap();
        assert!(!media.join("products/1/a.png").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn leaves_a_folder_in_use_alone_and_resumes_an_interrupted_copy() {
        let base = scratch();
        let (source, target) = (base.join("old"), base.join("new"));
        write(&source.join("a/plugin.wasm"), "old");
        write(&target.join("b/plugin.wasm"), "new");
        let marker = base.join(".migrated-plugins");

        migrate(&source, &target, &marker, &[]).unwrap();
        assert!(!target.join("a").exists());
        assert!(!marker.exists());

        write(&base.join(".migrated-plugins.pending"), "");
        migrate(&source, &target, &marker, &[]).unwrap();
        assert!(target.join("a/plugin.wasm").exists());
        assert!(marker.exists());
        fs::remove_dir_all(base).unwrap();
    }
}
