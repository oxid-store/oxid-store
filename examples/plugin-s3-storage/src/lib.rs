use base64::{engine::general_purpose::STANDARD, Engine};
use extism_pdk::*;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

#[derive(Deserialize)]
struct S3Config {
    endpoint: String,
    bucket: String,
    region: String,
    access_key_id: String,
    secret_access_key: String,
    public_base_url: String,
}

#[derive(Deserialize)]
struct UploadInput {
    key: String,
    content_type: String,
    data_base64: String,
    amz_date: String,
    date_stamp: String,
    config: S3Config,
}

#[derive(Deserialize)]
struct DeleteInput {
    key: String,
    amz_date: String,
    date_stamp: String,
    config: S3Config,
}

#[derive(Serialize)]
struct StoredObject {
    key: String,
    url: String,
}

#[derive(Serialize)]
struct DeleteResult {
    deleted: bool,
}

fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts any key size");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

fn extract_host(endpoint: &str) -> String {
    endpoint
        .trim_end_matches('/')
        .strip_prefix("https://")
        .or_else(|| endpoint.trim_end_matches('/').strip_prefix("http://"))
        .unwrap_or(endpoint)
        .split('/')
        .next()
        .unwrap_or("")
        .to_string()
}

fn sign_s3_request(
    method: &str,
    config: &S3Config,
    canonical_uri: &str,
    payload_hash: &str,
    amz_date: &str,
    date_stamp: &str,
) -> (String, String) {
    let host = extract_host(&config.endpoint);
    let canonical_headers = format!(
        "host:{host}\nx-amz-content-sha256:{payload_hash}\nx-amz-date:{amz_date}\n"
    );
    let signed_headers = "host;x-amz-content-sha256;x-amz-date";

    let canonical_request = format!(
        "{method}\n{canonical_uri}\n\n{canonical_headers}\n{signed_headers}\n{payload_hash}"
    );

    let credential_scope = format!("{date_stamp}/{}/s3/aws4_request", config.region);
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{credential_scope}\n{}",
        sha256_hex(canonical_request.as_bytes())
    );

    let k_date = hmac_sha256(
        format!("AWS4{}", config.secret_access_key).as_bytes(),
        date_stamp.as_bytes(),
    );
    let k_region = hmac_sha256(&k_date, config.region.as_bytes());
    let k_service = hmac_sha256(&k_region, b"s3");
    let k_signing = hmac_sha256(&k_service, b"aws4_request");
    let signature = hex::encode(hmac_sha256(&k_signing, string_to_sign.as_bytes()));

    let authorization = format!(
        "AWS4-HMAC-SHA256 Credential={}/{credential_scope}, SignedHeaders={signed_headers}, Signature={signature}",
        config.access_key_id
    );

    (host, authorization)
}

#[plugin_fn]
pub fn upload_object(Json(input): Json<UploadInput>) -> FnResult<Json<StoredObject>> {
    let bytes = STANDARD
        .decode(&input.data_base64)
        .map_err(|e| Error::msg(format!("invalid base64 payload: {e}")))?;

    let clean_key = input.key.trim_start_matches('/');
    let endpoint = input.config.endpoint.trim_end_matches('/');
    let bucket = input.config.bucket.trim_matches('/');
    let canonical_uri = format!("/{bucket}/{clean_key}");
    let url = format!("{endpoint}{canonical_uri}");

    let payload_hash = sha256_hex(&bytes);
    let (host, authorization) = sign_s3_request(
        "PUT",
        &input.config,
        &canonical_uri,
        &payload_hash,
        &input.amz_date,
        &input.date_stamp,
    );

    let req = HttpRequest::new(&url)
        .with_method("PUT")
        .with_header("Host", &host)
        .with_header("Content-Type", &input.content_type)
        .with_header("x-amz-content-sha256", &payload_hash)
        .with_header("x-amz-date", &input.amz_date)
        .with_header("Authorization", &authorization);

    let res = http::request::<Vec<u8>>(&req, Some(bytes))?;
    if res.status_code() >= 300 {
        let body = String::from_utf8_lossy(&res.body()).to_string();
        return Err(WithReturnCode::new(
            Error::msg(format!(
                "S3 PUT failed with HTTP {}: {body}",
                res.status_code()
            )),
            1,
        ));
    }

    let public_base = input.config.public_base_url.trim_end_matches('/');
    Ok(Json(StoredObject {
        key: clean_key.to_string(),
        url: format!("{public_base}/{clean_key}"),
    }))
}

#[plugin_fn]
pub fn delete_object(Json(input): Json<DeleteInput>) -> FnResult<Json<DeleteResult>> {
    let clean_key = input.key.trim_start_matches('/');
    let endpoint = input.config.endpoint.trim_end_matches('/');
    let bucket = input.config.bucket.trim_matches('/');
    let canonical_uri = format!("/{bucket}/{clean_key}");
    let url = format!("{endpoint}{canonical_uri}");

    let payload_hash = sha256_hex(b"");
    let (host, authorization) = sign_s3_request(
        "DELETE",
        &input.config,
        &canonical_uri,
        &payload_hash,
        &input.amz_date,
        &input.date_stamp,
    );

    let req = HttpRequest::new(&url)
        .with_method("DELETE")
        .with_header("Host", &host)
        .with_header("x-amz-content-sha256", &payload_hash)
        .with_header("x-amz-date", &input.amz_date)
        .with_header("Authorization", &authorization);

    let res = http::request::<Vec<u8>>(&req, None)?;
    if res.status_code() >= 300 && res.status_code() != 404 {
        let body = String::from_utf8_lossy(&res.body()).to_string();
        return Err(WithReturnCode::new(
            Error::msg(format!(
                "S3 DELETE failed with HTTP {}: {body}",
                res.status_code()
            )),
            1,
        ));
    }

    Ok(Json(DeleteResult { deleted: true }))
}
