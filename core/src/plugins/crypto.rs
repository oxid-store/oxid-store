use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use loco_rs::{Error, Result};
use rand::RngCore;
use serde_json::Value;
use sha2::{Digest, Sha256};

fn derive_key() -> Result<[u8; 32]> {
    let is_prod = std::env::var("LOCO_ENV")
        .map(|v| v.eq_ignore_ascii_case("production"))
        .unwrap_or(false);

    let raw = match std::env::var("ENCRYPTION_KEY") {
        Ok(val) if val.trim().len() >= 16 => val,
        Ok(_) if is_prod => {
            return Err(Error::string(
                "ENCRYPTION_KEY must be at least 16 characters in production",
            ));
        }
        Err(_) if is_prod => {
            return Err(Error::string(
                "ENCRYPTION_KEY environment variable is required in production",
            ));
        }
        _ => "dev_encryption_key_32_bytes_minimum!".to_string(),
    };

    let mut hasher = Sha256::new();
    hasher.update(raw.as_bytes());
    let digest = hasher.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(&digest);
    Ok(key)
}

/// Key that signs download links. Derived from the same secret as the plugin encryption, so no
/// new setting is needed, and used only to sign: it never encrypts anything.
pub fn signing_key() -> Result<Vec<u8>> {
    let mut hasher = Sha256::new();
    hasher.update(b"oxid-download-links:");
    hasher.update(derive_key()?);
    Ok(hasher.finalize().to_vec())
}

/// Criptografa a configuração JSON do plugin com AES-256-GCM (nonce aleatório de 96 bits).
pub fn encrypt_config(value: &Value) -> Result<String> {
    let key = derive_key()?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| Error::string(&format!("cipher init error: {e}")))?;

    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let plaintext = serde_json::to_vec(value)
        .map_err(|e| Error::string(&format!("config serialize error: {e}")))?;

    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_ref())
        .map_err(|e| Error::string(&format!("config encrypt error: {e}")))?;

    let mut combined = Vec::with_capacity(12 + ciphertext.len());
    combined.extend_from_slice(&nonce_bytes);
    combined.extend_from_slice(&ciphertext);

    Ok(STANDARD.encode(combined))
}

/// Descriptografa a configuração JSON do plugin (retorna `{}` se ainda estiver vazia).
pub fn decrypt_config(encoded: &str) -> Result<Value> {
    if encoded.trim().is_empty() {
        return Ok(serde_json::json!({}));
    }

    let combined = STANDARD
        .decode(encoded)
        .map_err(|e| Error::string(&format!("config base64 decode error: {e}")))?;

    if combined.len() <= 12 {
        return Err(Error::string("corrupted encrypted config payload"));
    }

    let (nonce_bytes, ciphertext) = combined.split_at(12);
    let key = derive_key()?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| Error::string(&format!("cipher init error: {e}")))?;

    let plaintext = cipher
        .decrypt(Nonce::from_slice(nonce_bytes), ciphertext)
        .map_err(|e| Error::string(&format!("config decrypt error: {e}")))?;

    serde_json::from_slice(&plaintext)
        .map_err(|e| Error::string(&format!("config json parse error: {e}")))
}

/// Criptografa uma string secreta (ex.: segredo de assinatura de webhook) com AES-256-GCM.
pub fn encrypt_secret(secret: &str) -> Result<String> {
    let key = derive_key()?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| Error::string(&format!("cipher init error: {e}")))?;

    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, secret.as_bytes())
        .map_err(|e| Error::string(&format!("secret encrypt error: {e}")))?;

    let mut combined = Vec::with_capacity(12 + ciphertext.len());
    combined.extend_from_slice(&nonce_bytes);
    combined.extend_from_slice(&ciphertext);

    Ok(STANDARD.encode(combined))
}

/// Descriptografa uma string secreta previamente cifrada com `encrypt_secret`.
pub fn decrypt_secret(encoded: &str) -> Result<String> {
    let combined = STANDARD
        .decode(encoded)
        .map_err(|e| Error::string(&format!("secret base64 decode error: {e}")))?;

    if combined.len() <= 12 {
        return Err(Error::string("corrupted encrypted secret payload"));
    }

    let (nonce_bytes, ciphertext) = combined.split_at(12);
    let key = derive_key()?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| Error::string(&format!("cipher init error: {e}")))?;

    let plaintext = cipher
        .decrypt(Nonce::from_slice(nonce_bytes), ciphertext)
        .map_err(|e| Error::string(&format!("secret decrypt error: {e}")))?;

    String::from_utf8(plaintext)
        .map_err(|e| Error::string(&format!("secret utf8 decode error: {e}")))
}
