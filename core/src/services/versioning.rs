//! Regras de versão compartilhadas por plugins e temas.

use loco_rs::{Error, Result};
use semver::Version;

/// Quantas versões anteriores ficam guardadas para rollback.
pub const KEEP_VERSIONS: usize = 5;

pub fn parse(field: &str, raw: &str) -> Result<Version> {
    // Também protege os caminhos em disco: SemVer só admite letras, números, '.', '-' e '+'.
    if raw.len() > 64 {
        return Err(Error::BadRequest(format!("{field} is longer than 64 characters")));
    }
    Version::parse(raw).map_err(|e| {
        Error::BadRequest(format!("invalid {field} '{raw}': use SemVer such as 1.2.0 ({e})"))
    })
}

/// Motivo pelo qual este core não aceita o pacote, se houver.
pub fn incompatibility(min: Option<&str>) -> Option<String> {
    incompatibility_with(env!("CARGO_PKG_VERSION"), min)
}

fn incompatibility_with(core: &str, min: Option<&str>) -> Option<String> {
    let min = min?;
    match (Version::parse(core), Version::parse(min)) {
        (Ok(core), Ok(required)) if core >= required => None,
        _ => Some(format!("requires OxidStore {min} or newer (this is {core})")),
    }
}

/// Classifica a instalação de `next` sobre `current`.
/// `same_content` é `Some` quando `next` já existe no histórico ou é a versão atual.
pub fn change(current: Option<&str>, next: &str, same_content: Option<bool>) -> &'static str {
    let Some(current) = current else {
        return "new";
    };
    if same_content == Some(false) {
        return "conflict";
    }
    if current == next {
        return "reinstall";
    }
    match (Version::parse(current), Version::parse(next)) {
        (Ok(a), Ok(b)) if b < a => "downgrade",
        _ => "update",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_minimum_core_version() {
        assert!(incompatibility_with("0.0.3-alpha", Some("0.0.3-alpha")).is_none());
        assert!(incompatibility_with("0.0.4-alpha", Some("0.0.3-alpha")).is_none());
        assert!(incompatibility_with("0.0.3-alpha", Some("0.0.3")).is_some());
        assert!(incompatibility_with("0.0.3-alpha", None).is_none());
    }

    #[test]
    fn classifies_changes() {
        assert_eq!(change(None, "1.0.0", None), "new");
        assert_eq!(change(Some("1.0.0"), "1.1.0", None), "update");
        assert_eq!(change(Some("1.1.0"), "1.0.0", Some(true)), "downgrade");
        assert_eq!(change(Some("1.0.0"), "1.0.0", Some(true)), "reinstall");
        assert_eq!(change(Some("1.0.0"), "1.0.0", Some(false)), "conflict");
        assert!(parse("version", "1.0").is_err());
        assert!(parse("version", "../1.0.0").is_err());
    }
}
