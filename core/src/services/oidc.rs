//! The pure parts of "sign in with an OpenID Connect provider": PKCE, the `return_to` allowlist,
//! `id_token` validation and the rule that decides which customer a sign-in belongs to. Nothing
//! here touches the network or the database, so every rule can be tested alone.

use std::fmt;

use base64::{
    engine::general_purpose::{URL_SAFE, URL_SAFE_NO_PAD},
    Engine,
};
use rand::RngCore;
use ring::signature::{RsaPublicKeyComponents, RSA_PKCS1_2048_8192_SHA256};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use uuid::Uuid;

/// Clock difference tolerated between this server and the provider.
const LEEWAY_SECONDS: i64 = 60;

/// 32 random bytes as URL-safe text: for `state`, `nonce`, the PKCE verifier and login codes.
pub fn random_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

/// What is stored of a secret token: the token itself never sits in the database.
pub fn hash_token(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub const BINDING_MIN: usize = 32;
pub const BINDING_MAX: usize = 128;

/// The `binding` a theme keeps in the browser: 32 to 128 URL-safe characters.
pub fn valid_binding(binding: &str) -> bool {
    (BINDING_MIN..=BINDING_MAX).contains(&binding.len())
        && binding.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Does `presented` match the hash kept at `start`? The comparison takes the same time wherever
/// the two differ. A missing hash, or a `binding` that is not valid, never matches.
pub fn binding_matches(stored_hash: Option<&str>, presented: Option<&str>) -> bool {
    let (Some(stored), Some(presented)) = (stored_hash, presented) else { return false };
    if !valid_binding(presented) {
        return false;
    }
    let expected = hash_token(presented);
    let (a, b) = (stored.as_bytes(), expected.as_bytes());
    // Every byte is looked at, so the time does not say where the two first differ.
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |diff, (x, y)| diff | (x ^ y)) == 0
}

/// Linking Google to an existing customer: must the old credentials go? Password registration
/// does not prove the mailbox, so whoever registered the address first could still hold the
/// password. When the e-mail was never proven, the password and every session end.
pub fn must_reset_credentials(email_proven_before: bool) -> bool {
    !email_proven_before
}

/// PKCE `code_challenge` with the `S256` method.
pub fn pkce_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// Percent-encoding for a query string value.
pub fn url_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

// --- return_to ------------------------------------------------------------------------------

/// `scheme://host[:port]`, lower case, no trailing slash. `None` when `raw` is not an http(s)
/// address, or has a user name, a backslash, spaces or control characters (tricks to make a
/// browser go somewhere other than the host the check saw).
fn origin_of(raw: &str) -> Option<String> {
    if raw.chars().any(|c| c.is_control() || c.is_whitespace() || c == '\\') {
        return None;
    }
    let (scheme, rest) = raw.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    Some(format!("{scheme}://{}", authority.to_ascii_lowercase()))
}

/// The address the customer returns to, when it belongs to one of `allowed_origins` (the store's
/// own address and the front ends the owner trusts). Any other address, and anything that is not
/// a plain http(s) address, is refused: this is what stops an open redirect. The fragment is
/// dropped, because the `login_code` is added to the query.
pub fn allowed_return_to(raw: &str, allowed_origins: &[String]) -> Option<String> {
    let raw = raw.trim();
    if raw.len() > 2000 {
        return None;
    }
    let origin = origin_of(raw)?;
    let allowed = allowed_origins
        .iter()
        .filter(|candidate| candidate.as_str() != "*")
        .filter_map(|candidate| origin_of(candidate.trim().trim_end_matches('/')))
        .any(|candidate| candidate == origin);
    if !allowed {
        return None;
    }
    Some(raw.split('#').next().unwrap_or(raw).to_string())
}

/// Adds one query parameter to an address that may already have a query.
pub fn with_query(url: &str, key: &str, value: &str) -> String {
    let separator = if url.contains('?') { '&' } else { '?' };
    format!("{url}{separator}{key}={}", url_encode(value))
}

// --- id_token -------------------------------------------------------------------------------

/// A public key of the provider, as published in its JWKS.
#[derive(Clone, Debug, Deserialize)]
pub struct Jwk {
    pub kty: String,
    #[serde(default)]
    pub kid: Option<String>,
    #[serde(default)]
    pub alg: Option<String>,
    #[serde(default, rename = "use")]
    pub usage: Option<String>,
    #[serde(default)]
    pub n: String,
    #[serde(default)]
    pub e: String,
}

/// Reads the `keys` of a JWKS document; keys it cannot use are skipped.
pub fn parse_jwks(document: &Value) -> Vec<Jwk> {
    document
        .get("keys")
        .and_then(Value::as_array)
        .map(|keys| {
            keys.iter()
                .filter_map(|key| serde_json::from_value::<Jwk>(key.clone()).ok())
                .filter(|key| key.kty == "RSA" && key.usage.as_deref() != Some("enc"))
                .collect()
        })
        .unwrap_or_default()
}

/// What the `id_token` must say to be accepted.
pub struct Expect<'a> {
    /// Accepted values of `iss`.
    pub issuers: &'a [String],
    /// Our client id: it must be in `aud`.
    pub client_id: &'a str,
    /// The nonce of this sign-in.
    pub nonce: &'a str,
    /// Now, in seconds since the epoch.
    pub now: i64,
}

/// What a valid `id_token` tells us about the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    pub subject: String,
    pub email: String,
    pub name: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdTokenError {
    Malformed,
    UnsupportedAlgorithm,
    UnknownKey,
    BadSignature,
    WrongIssuer,
    WrongAudience,
    Expired,
    BadNonce,
    MissingSubject,
    MissingEmail,
    EmailNotVerified,
}

impl IdTokenError {
    /// The short code a theme can show a message for.
    pub fn public_code(self) -> &'static str {
        match self {
            Self::MissingEmail | Self::EmailNotVerified => "email_not_verified",
            _ => "login_failed",
        }
    }
}

impl fmt::Display for IdTokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Malformed => "malformed id_token",
            Self::UnsupportedAlgorithm => "id_token algorithm is not RS256",
            Self::UnknownKey => "id_token key is not in the provider's key set",
            Self::BadSignature => "id_token signature is invalid",
            Self::WrongIssuer => "id_token issuer is wrong",
            Self::WrongAudience => "id_token audience is wrong",
            Self::Expired => "id_token expired",
            Self::BadNonce => "id_token nonce does not match",
            Self::MissingSubject => "id_token has no subject",
            Self::MissingEmail => "id_token has no e-mail",
            Self::EmailNotVerified => "the provider did not verify the e-mail",
        })
    }
}

fn decode_part(part: &str) -> Result<Vec<u8>, IdTokenError> {
    URL_SAFE_NO_PAD
        .decode(part.trim_end_matches('='))
        .or_else(|_| URL_SAFE.decode(part))
        .map_err(|_| IdTokenError::Malformed)
}

fn decode_json(part: &str) -> Result<Value, IdTokenError> {
    serde_json::from_slice(&decode_part(part)?).map_err(|_| IdTokenError::Malformed)
}

/// Verifies an `id_token` (RS256 only) against the provider's keys and returns who it is about.
/// Checks, in this order: the signature, `iss`, `aud` (and `azp` when there are several),
/// `exp`, `nonce`, `sub`, `email` and `email_verified`.
pub fn verify_id_token(
    token: &str,
    keys: &[Jwk],
    expect: &Expect<'_>,
) -> Result<Identity, IdTokenError> {
    let mut parts = token.split('.');
    let (Some(head), Some(body), Some(signature), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(IdTokenError::Malformed);
    };

    let header = decode_json(head)?;
    if header.get("alg").and_then(Value::as_str) != Some("RS256") {
        return Err(IdTokenError::UnsupportedAlgorithm);
    }
    let kid = header.get("kid").and_then(Value::as_str);
    let key = match kid {
        Some(kid) => keys.iter().find(|key| key.kid.as_deref() == Some(kid)),
        None if keys.len() == 1 => keys.first(),
        None => None,
    }
    .filter(|key| key.alg.as_deref().is_none_or(|alg| alg == "RS256"))
    .ok_or(IdTokenError::UnknownKey)?;

    let n = decode_part(&key.n).map_err(|_| IdTokenError::UnknownKey)?;
    let e = decode_part(&key.e).map_err(|_| IdTokenError::UnknownKey)?;
    let signed = format!("{head}.{body}");
    RsaPublicKeyComponents { n, e }
        .verify(&RSA_PKCS1_2048_8192_SHA256, signed.as_bytes(), &decode_part(signature)?)
        .map_err(|_| IdTokenError::BadSignature)?;

    let claims = decode_json(body)?;
    let text = |name: &str| claims.get(name).and_then(Value::as_str);

    if !text("iss").is_some_and(|iss| expect.issuers.iter().any(|accepted| accepted == iss)) {
        return Err(IdTokenError::WrongIssuer);
    }
    let audiences: Vec<&str> = match claims.get("aud") {
        Some(Value::String(one)) => vec![one.as_str()],
        Some(Value::Array(many)) => many.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };
    if !audiences.contains(&expect.client_id)
        || (audiences.len() > 1 && text("azp") != Some(expect.client_id))
    {
        return Err(IdTokenError::WrongAudience);
    }
    let expires = claims.get("exp").and_then(Value::as_i64).ok_or(IdTokenError::Expired)?;
    if expires + LEEWAY_SECONDS <= expect.now {
        return Err(IdTokenError::Expired);
    }
    if text("nonce") != Some(expect.nonce) {
        return Err(IdTokenError::BadNonce);
    }
    let subject = text("sub")
        .map(str::trim)
        .filter(|sub| !sub.is_empty() && sub.len() <= 255)
        .ok_or(IdTokenError::MissingSubject)?;
    let email = text("email")
        .map(|email| email.trim().to_lowercase())
        .filter(|email| !email.is_empty() && email.len() <= 254 && email.contains('@'))
        .ok_or(IdTokenError::MissingEmail)?;
    // Google sends a boolean; some providers send the text "true".
    let verified = match claims.get("email_verified") {
        Some(Value::Bool(flag)) => *flag,
        Some(Value::String(flag)) => flag == "true",
        _ => false,
    };
    if !verified {
        return Err(IdTokenError::EmailNotVerified);
    }

    Ok(Identity {
        subject: subject.to_string(),
        email,
        name: text("name").map(str::trim).filter(|name| !name.is_empty()).map(str::to_string),
    })
}

// --- which customer ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// The provider account is already linked: that customer, whatever the e-mail says now.
    Identity(Uuid),
    /// A customer with the same verified e-mail: attach the provider account to it.
    LinkToEmail(Uuid),
    /// Nobody yet: create a customer.
    CreateCustomer,
}

/// Decides which customer a sign-in is. A linked identity always wins over the e-mail; the e-mail
/// of an existing customer is trusted only when the provider verified it.
pub fn resolve(
    linked: Option<Uuid>,
    customer_with_email: Option<Uuid>,
    email_verified: bool,
) -> Result<Resolution, IdTokenError> {
    if let Some(customer) = linked {
        return Ok(Resolution::Identity(customer));
    }
    if !email_verified {
        return Err(IdTokenError::EmailNotVerified);
    }
    Ok(match customer_with_email {
        Some(customer) => Resolution::LinkToEmail(customer),
        None => Resolution::CreateCustomer,
    })
}

#[cfg(test)]
mod tests;
