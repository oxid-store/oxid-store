//! Manifest e histórico dos temas do storefront.
//! O histórico fica em `{storefront}/.oxid-versions/`, no mesmo volume do tema ativo.

use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    time::SystemTime,
};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::services::versioning::{self, KEEP_VERSIONS};

pub const HISTORY_DIR: &str = ".oxid-versions";
pub const THEME_FILE: &str = "theme.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThemeManifest {
    pub slug: String,
    pub name: String,
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_oxidstore_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

const MAX_PAGES: usize = 50;
const RESERVED_PATHS: &[&str] = &[
    "account", "admin", "api", "assets", "c", "cart", "checkout", "media", "orders", "p",
    "privacy", "terms",
];

/// Página própria do tema, declarada em `theme.json` para o core descrevê-la aos buscadores.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ThemePage {
    pub path: String,
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    /// Texto simples: parágrafos, `## ` para títulos e `- ` para listas.
    #[serde(default)]
    pub content: String,
}

impl ThemePage {
    fn is_valid(&self) -> bool {
        let Some(rest) = self.path.strip_prefix('/') else {
            return false;
        };
        let segments: Vec<&str> = rest.split('/').collect();
        segments.len() <= 3
            && segments.iter().all(|s| valid_slug(s))
            && !RESERVED_PATHS.contains(&segments[0])
            && !self.title.trim().is_empty()
            && self.title.chars().count() <= 120
            && self.description.as_ref().is_none_or(|d| d.chars().count() <= 300)
            && self.content.chars().count() <= 20_000
    }
}

/// As páginas válidas do `theme.json`. Uma entrada errada é ignorada: a loja continua abrindo.
pub fn parse_pages(raw: &[u8]) -> Vec<ThemePage> {
    let Ok(manifest) = serde_json::from_slice::<serde_json::Value>(raw) else {
        return Vec::new();
    };
    let mut pages: Vec<ThemePage> = Vec::new();
    for entry in manifest["pages"].as_array().into_iter().flatten() {
        let Ok(page) = serde_json::from_value::<ThemePage>(entry.clone()) else {
            continue;
        };
        if page.is_valid() && !pages.iter().any(|p| p.path == page.path) {
            pages.push(page);
        }
        if pages.len() == MAX_PAGES {
            break;
        }
    }
    pages
}

#[derive(Serialize)]
pub struct ThemeVersion {
    pub slug: String,
    pub name: String,
    pub version: String,
    pub installed_at: DateTime<Utc>,
    pub is_current: bool,
    pub incompatible: Option<String>,
}

fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 64
        && slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

pub fn parse_manifest(raw: &[u8]) -> std::result::Result<ThemeManifest, String> {
    let manifest: ThemeManifest =
        serde_json::from_slice(raw).map_err(|e| format!("invalid {THEME_FILE}: {e}"))?;
    if !valid_slug(&manifest.slug) {
        return Err(format!("invalid theme slug '{}' (use a-z, 0-9 and '-')", manifest.slug));
    }
    if manifest.name.trim().is_empty() {
        return Err("theme name is required".to_string());
    }
    versioning::parse("version", &manifest.version).map_err(|e| e.to_string())?;
    if let Some(min) = &manifest.min_oxidstore_version {
        versioning::parse("min_oxidstore_version", min).map_err(|e| e.to_string())?;
    }
    Ok(manifest)
}

pub fn read_manifest(dir: &Path) -> Option<ThemeManifest> {
    parse_manifest(&fs::read(dir.join(THEME_FILE)).ok()?).ok()
}

fn history_path(root: &Path, slug: &str, version: &str, ext: &str) -> PathBuf {
    root.join(HISTORY_DIR).join(format!("{slug}@{version}.{ext}"))
}

/// Guarda o ZIP para rollback. A mesma versão com conteúdo diferente é recusada.
pub fn remember(
    root: &Path,
    manifest: &ThemeManifest,
    content_hash: &str,
    zip: &[u8],
) -> std::result::Result<(), String> {
    let hash_path = history_path(root, &manifest.slug, &manifest.version, "sha256");
    if let Ok(known) = fs::read_to_string(&hash_path) {
        if known != content_hash {
            return Err(format!(
                "theme {} {} already exists with different content; bump the version",
                manifest.slug, manifest.version
            ));
        }
        return Ok(());
    }
    fs::create_dir_all(root.join(HISTORY_DIR)).map_err(|e| format!("failed creating theme history: {e}"))?;
    fs::write(history_path(root, &manifest.slug, &manifest.version, "zip"), zip)
        .map_err(|e| format!("failed storing theme version: {e}"))?;
    fs::write(hash_path, content_hash).map_err(|e| format!("failed storing theme version: {e}"))
}

pub fn hash_files<'a>(files: impl Iterator<Item = (&'a str, &'a [u8])>) -> String {
    let mut items: Vec<_> = files.collect();
    items.sort_by(|a, b| a.0.cmp(b.0));
    let mut hasher = Sha256::new();
    for (name, data) in items {
        hasher.update((name.len() as u64).to_le_bytes());
        hasher.update(name.as_bytes());
        hasher.update((data.len() as u64).to_le_bytes());
        hasher.update(data);
    }
    format!("{:x}", hasher.finalize())
}

fn manifest_from_zip(path: &Path) -> Option<ThemeManifest> {
    let mut archive = zip::ZipArchive::new(fs::File::open(path).ok()?).ok()?;
    let name = archive
        .file_names()
        .filter_map(|n| n.ok())
        .filter(|n| *n == THEME_FILE || n.ends_with("/theme.json"))
        .min_by_key(|n| n.len())?
        .to_string();
    let mut raw = Vec::new();
    archive.by_name(&name).ok()?.take(2 * 1024 * 1024).read_to_end(&mut raw).ok()?;
    parse_manifest(&raw).ok()
}

pub fn list(root: &Path) -> Vec<ThemeVersion> {
    let current = read_manifest(root);
    let Ok(entries) = fs::read_dir(root.join(HISTORY_DIR)) else {
        return Vec::new();
    };
    let mut versions: Vec<ThemeVersion> = entries
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "zip"))
        .filter_map(|e| {
            let manifest = manifest_from_zip(&e.path())?;
            let modified = e.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
            Some(ThemeVersion {
                is_current: current
                    .as_ref()
                    .is_some_and(|c| c.slug == manifest.slug && c.version == manifest.version),
                incompatible: versioning::incompatibility(manifest.min_oxidstore_version.as_deref()),
                installed_at: modified.into(),
                slug: manifest.slug,
                name: manifest.name,
                version: manifest.version,
            })
        })
        .collect();
    versions.sort_by(|a, b| b.installed_at.cmp(&a.installed_at));
    versions
}

pub fn stored_zip(root: &Path, slug: &str, version: &str) -> Option<Vec<u8>> {
    if !valid_slug(slug) || versioning::parse("version", version).is_err() {
        return None;
    }
    fs::read(history_path(root, slug, version, "zip")).ok()
}

/// Mantém as últimas versões de cada tema; a ativa nunca é apagada.
pub fn prune(root: &Path) {
    let mut kept: std::collections::HashMap<String, usize> = Default::default();
    let all = list(root);
    for item in all.iter().filter(|v| v.is_current) {
        kept.insert(item.slug.clone(), 1);
    }
    for item in all.iter().filter(|v| !v.is_current) {
        let count = kept.entry(item.slug.clone()).or_default();
        *count += 1;
        if *count > KEEP_VERSIONS {
            let _ = fs::remove_file(history_path(root, &item.slug, &item.version, "zip"));
            let _ = fs::remove_file(history_path(root, &item.slug, &item.version, "sha256"));
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn theme_pages_skip_reserved_and_broken_entries() {
        let raw = br#"{"pages":[
            {"path":"/nossa-historia","title":"Story"},
            {"path":"/nossa-historia","title":"Twice"},
            {"path":"/checkout","title":"Taken"},
            {"path":"/p/x","title":"Taken"},
            {"path":"/../etc","title":"Bad"},
            {"path":"no-slash","title":"Bad"},
            {"path":"/ok/sub","title":""},
            {"title":"No path"}
        ]}"#;
        let pages = super::parse_pages(raw);
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0].title, "Story");
        assert!(super::parse_pages(b"not json").is_empty());
    }

    use super::*;

    #[test]
    fn validates_theme_manifest() {
        assert!(parse_manifest(br#"{"slug":"a","name":"A","version":"1.0.0"}"#).is_ok());
        assert!(parse_manifest(br#"{"slug":"a","name":"A","version":"1"}"#).is_err());
        assert!(parse_manifest(br#"{"slug":"../a","name":"A","version":"1.0.0"}"#).is_err());
        assert!(parse_manifest(br#"{"slug":"a","name":"A"}"#).is_err());
    }

    #[test]
    fn rejects_same_version_with_new_content() {
        let root = std::env::temp_dir().join(format!("oxid-theme-{}", uuid::Uuid::new_v4()));
        let manifest = parse_manifest(br#"{"slug":"a","name":"A","version":"1.0.0"}"#).unwrap();
        let one = hash_files([("index.html", b"1".as_slice())].into_iter());
        let two = hash_files([("index.html", b"2".as_slice())].into_iter());
        remember(&root, &manifest, &one, b"zip").unwrap();
        assert!(remember(&root, &manifest, &one, b"zip").is_ok());
        assert!(remember(&root, &manifest, &two, b"zip").is_err());
        let _ = std::fs::remove_dir_all(root);
    }
    /// 1.x contract (docs/COMPATIBILITY.md): a theme.json that uses every documented field keeps opening,
    /// fields the core does not know are ignored, and no path a theme could use becomes reserved.
    #[test]
    fn documented_theme_json_keeps_opening() {
        let raw = include_bytes!("../../tests/fixtures/themes/theme.json");
        let manifest = parse_manifest(raw).unwrap();
        assert_eq!(manifest.slug, "contract-theme");
        assert_eq!(manifest.min_oxidstore_version.as_deref(), Some("0.0.20-beta"));
        assert!(manifest.description.is_some());
        let pages = parse_pages(raw);
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0].path, "/our-story");
        assert_eq!(pages[1].path, "/help/shipping");
        assert_eq!(
            RESERVED_PATHS,
            [
                "account", "admin", "api", "assets", "c", "cart", "checkout", "media", "orders", "p",
                "privacy", "terms"
            ],
            "a reserved path may not be added in 1.x: a theme that uses it would stop working"
        );
    }
}
