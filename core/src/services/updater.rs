use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub release_url: Option<String>,
    pub release_notes: Option<String>,
    pub github_repo: Option<String>,
    pub can_auto_update: bool,
    pub message: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct UpdateTriggerResult {
    pub triggered: bool,
    pub message: String,
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
    body: Option<String>,
}

fn parse_semver_tuple(raw: &str) -> Option<(u64, u64, u64)> {
    let clean = raw.trim().trim_start_matches('v').split('-').next()?;
    let mut parts = clean.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

fn is_newer(current: &str, latest: &str) -> bool {
    match (parse_semver_tuple(current), parse_semver_tuple(latest)) {
        (Some(c), Some(l)) => l > c,
        _ => false,
    }
}

pub async fn check_for_updates() -> Result<UpdateCheckResult> {
    let current_version = env!("CARGO_PKG_VERSION").to_string();
    let github_repo = std::env::var("GITHUB_REPO")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let can_auto_update = std::env::var("UPDATE_WEBHOOK_URL")
        .ok()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);

    let Some(repo) = github_repo.clone() else {
        return Ok(UpdateCheckResult {
            current_version,
            latest_version: None,
            update_available: false,
            release_url: None,
            release_notes: None,
            github_repo: None,
            can_auto_update,
            message: Some("Defina GITHUB_REPO (ex.: usuario/oxid-store) no .env para checar releases.".to_string()),
        });
    };

    let latest_url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let list_url = format!("https://api.github.com/repos/{repo}/releases?per_page=1");
    let fetch_res = tokio::task::spawn_blocking(move || -> std::result::Result<GithubRelease, String> {
        let attempt = ureq::get(&latest_url)
            .header("User-Agent", "OxidStore-Updater")
            .header("Accept", "application/vnd.github+json")
            .call();

        if let Ok(mut resp) = attempt {
            if let Ok(rel) = resp.body_mut().read_json::<GithubRelease>() {
                return Ok(rel);
            }
        }

        // Fallback para repositórios que só possuem pre-releases (ex.: v0.0.1-alpha)
        let mut resp = ureq::get(&list_url)
            .header("User-Agent", "OxidStore-Updater")
            .header("Accept", "application/vnd.github+json")
            .call()
            .map_err(|e| format!("GitHub API error: {e}"))?;

        let list = resp
            .body_mut()
            .read_json::<Vec<GithubRelease>>()
            .map_err(|e| format!("Failed to parse GitHub releases JSON: {e}"))?;

        list.into_iter()
            .next()
            .ok_or_else(|| "Nenhuma release publicada ainda neste repositório.".to_string())
    })
    .await
    .map_err(|e| Error::string(&format!("update check task failed: {e}")))?;

    match fetch_res {
        Ok(rel) => {
            let latest = rel.tag_name.trim_start_matches('v').to_string();
            let update_available = is_newer(&current_version, &latest);
            Ok(UpdateCheckResult {
                current_version,
                latest_version: Some(latest),
                update_available,
                release_url: Some(rel.html_url),
                release_notes: rel.body.map(|b| b.chars().take(600).collect()),
                github_repo,
                can_auto_update,
                message: None,
            })
        }
        Err(msg) => Ok(UpdateCheckResult {
            current_version,
            latest_version: None,
            update_available: false,
            release_url: Some(format!("https://github.com/{repo}/releases")),
            release_notes: None,
            github_repo,
            can_auto_update,
            message: Some(msg),
        }),
    }
}

pub async fn trigger_auto_update() -> Result<UpdateTriggerResult> {
    let webhook_url = std::env::var("UPDATE_WEBHOOK_URL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            Error::BadRequest(
                "UPDATE_WEBHOOK_URL não configurado. Ative o profile auto-update (Watchtower) ou configure um webhook de redeploy.".to_string(),
            )
        })?;

    let token = std::env::var("UPDATE_WEBHOOK_TOKEN")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let res = tokio::task::spawn_blocking(move || -> std::result::Result<u16, String> {
        let mut req = ureq::post(&webhook_url).header("User-Agent", "OxidStore-Updater");
        if let Some(tok) = token {
            req = req.header("Authorization", &format!("Bearer {tok}"));
        }
        let resp = req
            .send_empty()
            .map_err(|e| format!("Falha ao chamar updater webhook: {e}"))?;
        Ok(resp.status().as_u16())
    })
    .await
    .map_err(|e| Error::string(&format!("updater task panicked: {e}")))?;

    match res {
        Ok(status) if status < 300 => Ok(UpdateTriggerResult {
            triggered: true,
            message: "Atualização disparada! O container será recriado com a nova imagem em instantes.".to_string(),
        }),
        Ok(status) => Err(Error::BadRequest(format!(
            "Updater respondeu com HTTP {status}"
        ))),
        Err(msg) => Err(Error::BadRequest(msg)),
    }
}
