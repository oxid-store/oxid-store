use base64::{engine::general_purpose::STANDARD, Engine};
use ring::{
    rand::SystemRandom,
    signature::{RsaKeyPair, RSA_PKCS1_SHA256},
};
use serde_json::{json, Value};

use super::*;

// Two throwaway RSA keys made for these tests only. They protect nothing.
const KEY_A: &str = "MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQCyWM3St1ofONHpPTVekjf5xUV4ChosHGQ8MG/cN5ivpKhYZmzevZr4fjf1VombEZxv3ExGKgVSxBhuKNbqFKCKSX0TLlWLBi+WZw1v/wMFY2TBAQepcr5gJa7hCKCwmu+X9S6Bmpvayxp7OVqCVM7xnXZxajsDa8ehNVb8vuzvVKoBm3ETu6ogub2mlnESEOXVOna5MZwWWpcCnwxdjFaAyoWtNbXEEZBSblI3iblZnAIzbX6kQNbxcpYjNSJg4t7/NJamZLN/Lybwvl4KIimFP7KV2TEzNcXpykYYRR/d3RwDUcIJUy4JWeYX+2DtF7V5ZgQvqo4VEXJISguOhaINAgMBAAECggEAFdvlijSX0qjTrYsnfepc+vuPSqmuUIbAUFI9e5fC2pBLY95V7Kz/kAJkWGkdX4i2jE1LefQPh/fp6KKPyMvza0+biVzN9kaxUXVbA8WVOLVYdYFrT3z1UXJ87y7wBwVOZWkTJKZvAM+Q9NZwPfYoERwUFs2G4yH0K1GO0laSUrjwkiE5wS1QPjLz+HZ7+waeb1a71DLaEjEWV/ROREYweOU0az4JkksdtWDIjBjTj3Y8nTIZNADQUC04LsSgNte929GRo46iSrXMZVm1TlgGl20Rr1QSY1X7EfveRmX4eDKWcF7b7f55A32e8Wj61Ab5X3AK6OYiGj71xsmy49sZAQKBgQDvA92b4Nu9P7Sn3xImZ6qxAZrP7BeEqniKsKznEfE3pWq0Axyjm+8jyI7uQhnJlqB9Jh9KpISg5CehEK3uNlJGkV6k43g2FdEo6QXNCd2HH7XP6AsaSHbEcIzStE0mTI8Of4s/ZrhlTOsHsWaXNt4AWvs43xY/1K2h7Rqy2INpgQKBgQC/BUT7w+IoptmTjx+RETnwf2JsRerVuAxrOqz2srVfvhyL1nqh7huzASX4WgpkXeE1TFKavw2tlSfjZouBwY2HiSasfJ/o6nSyWU5igBMDllvwyO9ChM/61GhbLSS9wdeFnsKg4o5Sj7LRnqDDfzD6aHypmPzfcQnLfO/GbGuGjQKBgQC2k89e2V9Bqz5G1cG5kIr093LYzVIRx16ZIuiRAkWu6i8eHxpraBw+y19TZS7prKQftVVF4XJmrKIRCPqz8s7alQUlE5WqSvQhOg9yVszgATsS/AAvLZd76zXHZm9giC7nNkqaPc8xopYOpFbnv8PJpbYt9Uu7qqyP+tzgLUAFAQKBgQCIvXruRwDkXNwvtyq/q/cv4+BO5ZX/u6qYL/6U8sTHbs38hGJw/IQzlcTajYoW4uVOQ/517AIcmkNdk5CWKDnqJhHbM7M9BmjXKvrjpA74aHAUY6JymaRQSDET47MDa3mem1Fz3fpHu7okOEuY5rnm51kmBvAt+zspwZvbDM3EGQKBgHZBnqcEDX1mFD0yTxe1mViyEtLOqLc1wYGgfXk8pjhQzLy1COx1i9Elwmq1t8hbp4mQ+AqIH9R2+PWkMbibNsSK2XBKBXCryaDy0FmRTfk8ZkT+WiFrDBN9RMgZ7O8eKg4hqcBfT4NsdPh/i61csUzOCHEo066ZrI+hKR0rMWKI";
const N_A: &str = "sljN0rdaHzjR6T01XpI3-cVFeAoaLBxkPDBv3DeYr6SoWGZs3r2a-H439VaJmxGcb9xMRioFUsQYbijW6hSgikl9Ey5ViwYvlmcNb_8DBWNkwQEHqXK-YCWu4QigsJrvl_UugZqb2ssaezlaglTO8Z12cWo7A2vHoTVW_L7s71SqAZtxE7uqILm9ppZxEhDl1Tp2uTGcFlqXAp8MXYxWgMqFrTW1xBGQUm5SN4m5WZwCM21-pEDW8XKWIzUiYOLe_zSWpmSzfy8m8L5eCiIphT-yldkxMzXF6cpGGEUf3d0cA1HCCVMuCVnmF_tg7Re1eWYEL6qOFRFySEoLjoWiDQ";
const KEY_B: &str = "MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQC/gzQOEc6i5W1HcBopxuc0BGYnndWLa9ICgn2l0gEYlS/SKiSWVEN5Op6wfVR/NHekershEaq4uTeTsIinvdmgw7wJPFlUa07jexqkwxr30BGdeb52wWD3AAzsXSjMW2e3pPsOYsjXNlNcF1h/TS5D03RUFNxDfRD3i6SCIjC26O9AR4thzAWjAwmj74R5dK2tsQhb9+N3RXD2TDexH2gO5zJFuzejKejLEnw972e/XcBVx92kjlsyPwy0fwh71ApeA6ZGcaMRJ4oAiESRDvrVfEXZzrVrzGoTkAxGf1+9gnpina6mZUyOcI47qpR7sLg+VFA95Z6xDLfyHcXxoHCbAgMBAAECggEABsZu/IJvw36HV6wlGM5DFqmDLaqdR+HoG5OfO1MLG+IHP5GjGrhfbLYAsDC24QsromN/JEPaPM+8ohpwMzL5tIDIMbFzXZOwRkbwId0PIq43OVF5xfzAX+yeCGyhSV2AdVQ+V3tyLH7tAwiGZnaGCPs9lc3pHvAZPhCwILRx8b6LFKm+CVPD5HlgwMNC3Rsz20G6KH6jdFbyHc1Mi7eYgWIYGB81OFYmMmLt+k5tcqYXg6snt41jq76es8H0TsKHxbXGXu5FIsvvs0/dvYVfYzkAl7fdUQxc4p6uPz7Qm1TFiFBjkyBi1hiT327DQX1H45CxxS1asXTRiJzXkPoY1QKBgQD5q1t/LtuSZjosjG63uOmWlERHSft1rnih48CmIiVgLgtRpoJT8r0J/c9RM+rngKexx679yW8B07VNOa0AoMv0U/x8UTwuxGzWmaFadlmHiE8DjzHl2i6cBqnMQK1/HnQI3aqeBnJdimLsrtIkpXzHi3w3dFiPYQD1vD/xZoyIhwKBgQDEXlc9YbjxFeNkxx5ZjCS9DzO7zQ228AJBU2yO9kFj6aBBUp1+/BMnST7unYtKhOBUCIewkyyvUEMkhi0PyCsVoEybVSUa9zQ20zaEz1ZWQGFzdSCk2Ozs6ePkDd+V2nlJQ170MN/kFivHM3LVSAm4LrjP3x+m0xvTRv6oyIGgTQKBgAgv00c/XRnW2k99p1/E43v5jqebyHAacYA1fKq18e3OdLaPtDRWgFZkiTjLcAd5U4Zj2twdj9NKguZuXrrniuiPHHdjHosWC8+ZqA3UVak5EgY22tcDqYWaPlUhRc8mS33C7wZRhcyFbir+rIthFc9hRoh2+zRwZNyp+JrM1wzfAoGBAK6pz2VMp8jhFDsOlaNG8WKsw/JWqM1AXHEouBXNWkp5gs63ollR8+Ns1io+PahR2otEbxUTQ5rIhIBXTHuOKyx4Qcukh3Wdzna5lfO5zGy5pTSiSR/3x33PaKHv6SEMi/crkqkXU/437kaoL4sgIW0POdnD+A5WFpjtvBP7DLm9AoGALWkaNJ7HA2G/p6yEMd25J1cPx8L0PiniUDwuW2UTuWIS+REtdbbZnb9nf1cXdLifVb5rfuGG6nvMfM4c6xN/NN0FboNkwy5daHHN9mwTZLpSKjZosY4X9TJp87XZtiP341n2sVtDj1kTDV0ulk2Bx+xZqOVkQ/bHCbXtndQD2Zs=";

const CLIENT: &str = "client-123.apps.example";
const NONCE: &str = "nonce-abc";
const NOW: i64 = 1_800_000_000;

fn b64(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

fn sign_with(key: &str, header: &Value, claims: &Value) -> String {
    let der = STANDARD.decode(key).unwrap();
    let pair = RsaKeyPair::from_pkcs8(&der).unwrap();
    let signing = format!("{}.{}", b64(header.to_string().as_bytes()), b64(claims.to_string().as_bytes()));
    let mut signature = vec![0u8; pair.public().modulus_len()];
    pair.sign(&RSA_PKCS1_SHA256, &SystemRandom::new(), signing.as_bytes(), &mut signature)
        .unwrap();
    format!("{signing}.{}", b64(&signature))
}

fn header() -> Value {
    json!({ "alg": "RS256", "kid": "k1", "typ": "JWT" })
}

fn claims() -> Value {
    json!({
        "iss": "https://accounts.google.com",
        "aud": CLIENT,
        "sub": "1234567890",
        "exp": NOW + 600,
        "iat": NOW,
        "nonce": NONCE,
        "email": "Ana@Example.com",
        "email_verified": true,
        "name": "Ana"
    })
}

fn with(mut base: Value, name: &str, value: Value) -> Value {
    base[name] = value;
    base
}

fn without(mut base: Value, name: &str) -> Value {
    base.as_object_mut().unwrap().remove(name);
    base
}

fn keys() -> Vec<Jwk> {
    parse_jwks(&json!({ "keys": [{ "kty": "RSA", "kid": "k1", "alg": "RS256", "use": "sig", "n": N_A, "e": "AQAB" }] }))
}

fn check(token: &str) -> Result<Identity, IdTokenError> {
    let issuers = vec!["https://accounts.google.com".to_string(), "accounts.google.com".to_string()];
    verify_id_token(
        token,
        &keys(),
        &Expect { issuers: &issuers, client_id: CLIENT, nonce: NONCE, now: NOW },
    )
}

fn token(claims: &Value) -> String {
    sign_with(KEY_A, &header(), claims)
}

#[test]
fn accepts_a_valid_token_and_normalizes_the_email() {
    let identity = check(&token(&claims())).unwrap();
    assert_eq!(identity.subject, "1234567890");
    assert_eq!(identity.email, "ana@example.com");
    assert_eq!(identity.name.as_deref(), Some("Ana"));
}

#[test]
fn refuses_a_wrong_audience() {
    let bad = token(&with(claims(), "aud", json!("someone-else")));
    assert_eq!(check(&bad), Err(IdTokenError::WrongAudience));
    // Several audiences need our client as the authorized party too.
    let many = token(&with(claims(), "aud", json!([CLIENT, "other"])));
    assert_eq!(check(&many), Err(IdTokenError::WrongAudience));
    let authorized = token(&with(with(claims(), "aud", json!([CLIENT, "other"])), "azp", json!(CLIENT)));
    assert!(check(&authorized).is_ok());
}

#[test]
fn refuses_a_wrong_issuer() {
    let bad = token(&with(claims(), "iss", json!("https://evil.example")));
    assert_eq!(check(&bad), Err(IdTokenError::WrongIssuer));
    let missing = token(&without(claims(), "iss"));
    assert_eq!(check(&missing), Err(IdTokenError::WrongIssuer));
}

#[test]
fn accepts_the_second_google_issuer_form() {
    assert!(check(&token(&with(claims(), "iss", json!("accounts.google.com")))).is_ok());
}

#[test]
fn refuses_an_expired_token_but_allows_a_small_clock_difference() {
    let expired = token(&with(claims(), "exp", json!(NOW - 3600)));
    assert_eq!(check(&expired), Err(IdTokenError::Expired));
    assert!(check(&token(&with(claims(), "exp", json!(NOW - 30)))).is_ok());
    assert_eq!(check(&token(&without(claims(), "exp"))), Err(IdTokenError::Expired));
}

#[test]
fn refuses_a_bad_or_missing_nonce() {
    assert_eq!(check(&token(&with(claims(), "nonce", json!("other")))), Err(IdTokenError::BadNonce));
    assert_eq!(check(&token(&without(claims(), "nonce"))), Err(IdTokenError::BadNonce));
}

#[test]
fn refuses_an_unverified_or_missing_email() {
    assert_eq!(
        check(&token(&with(claims(), "email_verified", json!(false)))),
        Err(IdTokenError::EmailNotVerified)
    );
    assert_eq!(
        check(&token(&without(claims(), "email_verified"))),
        Err(IdTokenError::EmailNotVerified)
    );
    assert_eq!(
        check(&token(&with(claims(), "email_verified", json!("false")))),
        Err(IdTokenError::EmailNotVerified)
    );
    assert!(check(&token(&with(claims(), "email_verified", json!("true")))).is_ok());
    assert_eq!(check(&token(&without(claims(), "email"))), Err(IdTokenError::MissingEmail));
    assert_eq!(check(&token(&with(claims(), "email", json!("  ")))), Err(IdTokenError::MissingEmail));
    assert_eq!(IdTokenError::EmailNotVerified.public_code(), "email_not_verified");
    assert_eq!(IdTokenError::BadNonce.public_code(), "login_failed");
}

#[test]
fn refuses_a_missing_subject() {
    assert_eq!(check(&token(&without(claims(), "sub"))), Err(IdTokenError::MissingSubject));
    assert_eq!(check(&token(&with(claims(), "sub", json!("")))), Err(IdTokenError::MissingSubject));
}

#[test]
fn refuses_a_tampered_payload() {
    let good = token(&claims());
    let parts: Vec<&str> = good.split('.').collect();
    let forged = b64(with(claims(), "email", json!("boss@example.com")).to_string().as_bytes());
    let tampered = format!("{}.{forged}.{}", parts[0], parts[2]);
    assert_eq!(check(&tampered), Err(IdTokenError::BadSignature));
}

#[test]
fn refuses_a_broken_or_foreign_signature() {
    let good = token(&claims());
    let mut broken = good.clone();
    broken.push_str("AAAA");
    assert_eq!(check(&broken), Err(IdTokenError::BadSignature));
    // Signed with another key but claiming the known key id.
    let foreign = sign_with(KEY_B, &header(), &claims());
    assert_eq!(check(&foreign), Err(IdTokenError::BadSignature));
}

#[test]
fn refuses_other_algorithms_and_unknown_keys() {
    let none = format!(
        "{}.{}.",
        b64(json!({ "alg": "none", "kid": "k1" }).to_string().as_bytes()),
        b64(claims().to_string().as_bytes())
    );
    assert_eq!(check(&none), Err(IdTokenError::UnsupportedAlgorithm));
    let hs = format!(
        "{}.{}.{}",
        b64(json!({ "alg": "HS256", "kid": "k1" }).to_string().as_bytes()),
        b64(claims().to_string().as_bytes()),
        b64(b"x")
    );
    assert_eq!(check(&hs), Err(IdTokenError::UnsupportedAlgorithm));
    let other_kid = sign_with(KEY_A, &json!({ "alg": "RS256", "kid": "zzz" }), &claims());
    assert_eq!(check(&other_kid), Err(IdTokenError::UnknownKey));
    assert_eq!(check("not-a-token"), Err(IdTokenError::Malformed));
    assert_eq!(check("a.b.c.d"), Err(IdTokenError::Malformed));
}

#[test]
fn parse_jwks_keeps_only_usable_rsa_keys() {
    let parsed = parse_jwks(&json!({ "keys": [
        { "kty": "EC", "kid": "ec" },
        { "kty": "RSA", "kid": "enc", "use": "enc", "n": "AQAB", "e": "AQAB" },
        { "kty": "RSA", "kid": "ok", "n": "AQAB", "e": "AQAB" },
        { "nonsense": true }
    ] }));
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].kid.as_deref(), Some("ok"));
    assert!(parse_jwks(&json!({})).is_empty());
}

fn origins() -> Vec<String> {
    vec![
        "https://loja.example.com".to_string(),
        "https://tema.example.com/".to_string(),
        "*".to_string(),
    ]
}

#[test]
fn return_to_accepts_only_trusted_origins() {
    let ok = |url: &str| allowed_return_to(url, &origins());
    assert_eq!(ok("https://loja.example.com/conta?x=1").as_deref(), Some("https://loja.example.com/conta?x=1"));
    assert_eq!(ok("https://TEMA.example.com").as_deref(), Some("https://TEMA.example.com"));
    assert_eq!(ok("https://loja.example.com/a#frag").as_deref(), Some("https://loja.example.com/a"));
    assert!(ok("https://evil.example/").is_none());
    assert!(ok("https://loja.example.com.evil.example/").is_none());
    assert!(ok("http://loja.example.com/").is_none());
    assert!(ok("https://loja.example.com:8443/").is_none());
}

#[test]
fn return_to_refuses_redirect_tricks() {
    let bad = |url: &str| allowed_return_to(url, &origins()).is_none();
    assert!(bad("//loja.example.com/"));
    assert!(bad("/conta"));
    assert!(bad("javascript:alert(1)"));
    assert!(bad("https://loja.example.com@evil.example/"));
    assert!(bad("https://evil.example\\@loja.example.com/"));
    assert!(bad("https://loja.example.com\\.evil.example/"));
    assert!(bad("https://loja.example.com/\r\nLocation: https://evil.example"));
    assert!(bad("https://loja.example.com/ x"));
    assert!(bad("https://*/"));
    assert!(bad(""));
    assert!(allowed_return_to("https://anything.example/", &["*".to_string()]).is_none());
    assert!(allowed_return_to("https://loja.example.com/", &[]).is_none());
    assert!(bad(&format!("https://loja.example.com/{}", "a".repeat(2100))));
}

#[test]
fn with_query_adds_the_parameter_correctly() {
    assert_eq!(with_query("https://a.example/x", "login_code", "a b"), "https://a.example/x?login_code=a%20b");
    assert_eq!(with_query("https://a.example/x?y=1", "k", "v"), "https://a.example/x?y=1&k=v");
}

#[test]
fn pkce_matches_the_rfc_example() {
    assert_eq!(
        pkce_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
        "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    );
}

#[test]
fn tokens_are_random_url_safe_and_hashed_not_stored() {
    let (a, b) = (random_token(), random_token());
    assert_ne!(a, b);
    assert_eq!(a.len(), 43);
    assert!(a.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
    assert_eq!(hash_token(&a), hash_token(&a));
    assert_ne!(hash_token(&a), hash_token(&b));
    assert_eq!(hash_token(&a).len(), 64);
    assert_ne!(hash_token(&a), a);
}

#[test]
fn linking_rules() {
    let identity = Uuid::new_v4();
    let by_email = Uuid::new_v4();
    // A linked identity wins over a customer that has the same e-mail.
    assert_eq!(resolve(Some(identity), Some(by_email), true), Ok(Resolution::Identity(identity)));
    assert_eq!(resolve(Some(identity), None, true), Ok(Resolution::Identity(identity)));
    // An existing customer with the same verified e-mail gets the identity attached.
    assert_eq!(resolve(None, Some(by_email), true), Ok(Resolution::LinkToEmail(by_email)));
    // Nobody: a new customer.
    assert_eq!(resolve(None, None, true), Ok(Resolution::CreateCustomer));
    // Without a verified e-mail nothing is linked and nothing is created.
    assert_eq!(resolve(None, Some(by_email), false), Err(IdTokenError::EmailNotVerified));
    assert_eq!(resolve(None, None, false), Err(IdTokenError::EmailNotVerified));
}

#[test]
fn binding_must_be_32_to_128_url_safe_characters() {
    assert!(valid_binding(&"a".repeat(32)));
    assert!(valid_binding(&"A-_9".repeat(32)));
    assert!(!valid_binding(&"a".repeat(31)));
    assert!(!valid_binding(&"a".repeat(129)));
    assert!(!valid_binding(&format!("{}!", "a".repeat(40))));
    assert!(!valid_binding(&format!("{} {}", "a".repeat(20), "b".repeat(20))));
    assert!(!valid_binding(""));
}

#[test]
fn binding_matches_only_the_value_that_was_hashed() {
    let binding = random_token();
    let stored = hash_token(&binding);
    assert!(binding_matches(Some(&stored), Some(&binding)));
    assert!(!binding_matches(Some(&stored), Some(&random_token())));
    assert!(!binding_matches(Some(&stored), None));
    assert!(!binding_matches(None, Some(&binding)));
    assert!(!binding_matches(None, None));
    assert!(!binding_matches(Some(&stored), Some("short")));
}

#[test]
fn linking_to_an_unproven_email_resets_the_credentials() {
    assert!(must_reset_credentials(false));
    assert!(!must_reset_credentials(true));
}
