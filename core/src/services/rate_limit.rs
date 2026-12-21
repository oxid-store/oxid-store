//! In-memory request limits for authentication, coupon attempts and the public buying routes.
//! Counters are per process and reset on restart. Set `RATE_LIMIT_ENABLED=false` to turn them off.

use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

use axum::{
    extract::{ConnectInfo, Request},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};
use loco_rs::{controller::ErrorDetail, prelude::IntoResponse, Error};

#[derive(Clone, Copy)]
pub struct Limit {
    name: &'static str,
    max: u32,
    window: Duration,
}

/// Messages to the AI chat from one admin.
pub const AI_CHAT: Limit = Limit::new("ai_chat", 20, 60);
/// Sign-in attempts from one address.
pub const LOGIN: Limit = Limit::new("login", 10, 60);
/// New accounts from one address.
pub const REGISTER: Limit = Limit::new("register", 5, 60);
/// Password changes from one address.
pub const PASSWORD: Limit = Limit::new("password", 10, 60);
/// Coupon codes tried from one address.
pub const COUPON: Limit = Limit::new("coupon", 20, 60);
/// Download links are signed, so guessing is useless; this stops one address from hammering files.
pub const DOWNLOAD: Limit = Limit::new("download", 30, 60);
/// Cookie choices recorded from one address.
pub const CONSENT: Limit = Limit::new("consent", 30, 60);
/// Wrong passwords for one e-mail, whatever the address.
pub const FAILED_LOGIN: Limit = Limit::new("failed-login", 20, 15 * 60);

/// Password reset requests and attempts from one address.
pub const RESET: Limit = Limit::new("reset", 5, 60);
/// Reset links sent to one e-mail.
pub const RESET_EMAIL: Limit = Limit::new("reset-email", 3, 15 * 60);
/// Sign-in codes issued to one admin.
pub const LOGIN_CODE: Limit = Limit::new("login-code", 5, 15 * 60);
/// Sign-in codes asked for or tried from one address (customers).
pub const CUSTOMER_CODE: Limit = Limit::new("customer-code", 20, 15 * 60);
/// Sign-in codes sent to one e-mail (customers).
pub const CUSTOMER_CODE_EMAIL: Limit = Limit::new("customer-code-email", 3, 15 * 60);

/// Sign-in with a provider (Google): attempts started from one address.
pub const SOCIAL_START: Limit = Limit::new("social-start", 30, 15 * 60);
/// Provider redirects handled for one address.
pub const SOCIAL_CALLBACK: Limit = Limit::new("social-callback", 30, 15 * 60);
/// Login codes traded for a session from one address.
pub const SOCIAL_EXCHANGE: Limit = Limit::new("social-exchange", 40, 15 * 60);

/// Carts created from one address.
pub const CART: Limit = Limit::new("cart", 60, 10 * 60);
/// Orders placed from one address.
pub const CHECKOUT: Limit = Limit::new("checkout", 15, 15 * 60);
/// Payments of an existing order and new subscriptions from one address. Tight, against card testing.
pub const PAYMENT: Limit = Limit::new("payment", 10, 15 * 60);
/// Shipping quotes from one address. Each one may call a carrier with the owner's key.
pub const SHIPPING: Limit = Limit::new("shipping", 60, 10 * 60);
/// ZIP code lookups from one address.
pub const ADDRESS: Limit = Limit::new("address", 60, 10 * 60);
/// Messages posted on orders from one address. Each one may e-mail the owner.
pub const ORDER_MESSAGES: Limit = Limit::new("order-messages", 20, 10 * 60);

/// Above this size, expired counters are dropped before adding a new one.
const MAX_ENTRIES: usize = 10_000;

impl Limit {
    const fn new(name: &'static str, max: u32, seconds: u64) -> Self {
        Self {
            name,
            max,
            window: Duration::from_secs(seconds),
        }
    }

    /// The same limit with the maximum the owner set, when it is a number above zero.
    fn with_max(self, value: Option<&str>) -> Self {
        match value.and_then(|v| v.trim().parse::<u32>().ok()).filter(|max| *max > 0) {
            Some(max) => Self { max, ..self },
            None => self,
        }
    }

    fn from_env(self, variable: &str) -> Self {
        self.with_max(std::env::var(variable).ok().as_deref())
    }
}

#[derive(Default)]
struct Counters(HashMap<(&'static str, String), (Instant, u32, Duration)>);

impl Counters {
    fn count(&self, limit: Limit, key: &str, now: Instant) -> u32 {
        match self.0.get(&(limit.name, key.to_string())) {
            Some((start, count, _)) if now.duration_since(*start) < limit.window => *count,
            _ => 0,
        }
    }

    fn add(&mut self, limit: Limit, key: &str, now: Instant) {
        if self.0.len() >= MAX_ENTRIES {
            self.0
                .retain(|_, (start, _, window)| now.duration_since(*start) < *window);
        }
        let entry = self
            .0
            .entry((limit.name, key.to_string()))
            .or_insert((now, 0, limit.window));
        if now.duration_since(entry.0) >= limit.window {
            *entry = (now, 0, limit.window);
        }
        entry.1 = entry.1.saturating_add(1);
    }
}

fn counters() -> std::sync::MutexGuard<'static, Counters> {
    static COUNTERS: OnceLock<Mutex<Counters>> = OnceLock::new();
    COUNTERS
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn enabled() -> bool {
    !std::env::var("RATE_LIMIT_ENABLED").is_ok_and(|v| v.eq_ignore_ascii_case("false"))
}

pub fn too_many_requests() -> Error {
    Error::CustomError(
        StatusCode::TOO_MANY_REQUESTS,
        ErrorDetail::new("too_many_requests", "too many attempts, try again later"),
    )
}

/// True when `key` already used up `limit`.
pub fn is_blocked(limit: Limit, key: &str) -> bool {
    enabled() && counters().count(limit, key, Instant::now()) >= limit.max
}

pub fn record(limit: Limit, key: &str) {
    counters().add(limit, key, Instant::now());
}

fn is_private(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v4) => v4.is_private() || v4.is_loopback(),
        IpAddr::V6(v6) => v6.is_loopback() || (v6.segments()[0] & 0xfe00) == 0xfc00,
    }
}

/// Address of the client. `X-Forwarded-For` is read only when the connection comes from a private
/// address (a reverse proxy), and only its last entry, the one that proxy added.
fn client_key(peer: Option<IpAddr>, headers: &HeaderMap) -> String {
    let Some(peer) = peer else {
        return "unknown".to_string();
    };
    if is_private(peer) {
        let forwarded = headers
            .get_all("x-forwarded-for")
            .iter()
            .next_back()
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.rsplit(',').next())
            .and_then(|value| value.trim().parse::<IpAddr>().ok());
        if let Some(ip) = forwarded {
            return ip.to_string();
        }
    }
    peer.to_string()
}

/// The address of the connection, when the server knows it.
pub struct Peer(pub Option<IpAddr>);

/// The address of the connection a request arrived on, when the server recorded it.
pub fn peer_of(parts: &axum::http::request::Parts) -> Option<IpAddr> {
    parts.extensions.get::<ConnectInfo<SocketAddr>>().map(|info| info.0.ip())
}

impl<S: Send + Sync> axum::extract::FromRequestParts<S> for Peer {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        Ok(Peer(peer_of(parts)))
    }
}

/// The address a payment gateway should see as the customer's: the connection's, or the one a
/// private reverse proxy forwarded. `None` when the connection is unknown.
pub fn customer_ip(peer: Option<IpAddr>, headers: &HeaderMap) -> Option<String> {
    peer.map(|_| client_key(peer, headers))
}

async fn limited(limit: Limit, request: Request, next: Next) -> Response {
    if enabled() {
        let peer = request
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map(|info| info.0.ip());
        let key = client_key(peer, request.headers());
        if is_blocked(limit, &key) {
            return too_many_requests().into_response();
        }
        record(limit, &key);
    }
    next.run(request).await
}

pub async fn login(request: Request, next: Next) -> Response {
    limited(LOGIN, request, next).await
}

pub async fn register(request: Request, next: Next) -> Response {
    limited(REGISTER, request, next).await
}

pub async fn password(request: Request, next: Next) -> Response {
    limited(PASSWORD, request, next).await
}

pub async fn coupon(request: Request, next: Next) -> Response {
    limited(COUPON, request, next).await
}

pub async fn download(request: Request, next: Next) -> Response {
    limited(DOWNLOAD, request, next).await
}

pub async fn customer_code(request: Request, next: Next) -> Response {
    limited(CUSTOMER_CODE, request, next).await
}

pub async fn social_start(request: Request, next: Next) -> Response {
    limited(SOCIAL_START, request, next).await
}

pub async fn social_callback(request: Request, next: Next) -> Response {
    limited(SOCIAL_CALLBACK, request, next).await
}

pub async fn social_exchange(request: Request, next: Next) -> Response {
    limited(SOCIAL_EXCHANGE, request, next).await
}

pub async fn reset(request: Request, next: Next) -> Response {
    limited(RESET, request, next).await
}

pub async fn consent(request: Request, next: Next) -> Response {
    limited(CONSENT, request, next).await
}

pub async fn cart(request: Request, next: Next) -> Response {
    limited(CART.from_env("RATE_LIMIT_CART"), request, next).await
}

pub async fn checkout(request: Request, next: Next) -> Response {
    limited(CHECKOUT.from_env("RATE_LIMIT_CHECKOUT"), request, next).await
}

pub async fn payment(request: Request, next: Next) -> Response {
    limited(PAYMENT.from_env("RATE_LIMIT_PAYMENT"), request, next).await
}

pub async fn shipping(request: Request, next: Next) -> Response {
    limited(SHIPPING.from_env("RATE_LIMIT_SHIPPING"), request, next).await
}

pub async fn address(request: Request, next: Next) -> Response {
    limited(ADDRESS.from_env("RATE_LIMIT_ADDRESS"), request, next).await
}

pub async fn order_messages(request: Request, next: Next) -> Response {
    limited(ORDER_MESSAGES.from_env("RATE_LIMIT_ORDER_MESSAGES"), request, next).await
}

/// MCP calls (AI agents) from one address. Generous: an agent works in bursts, this only stops floods.
pub const MCP: Limit = Limit::new("mcp", 300, 60);

/// Product reviews written, edited or deleted from one address.
pub const REVIEW_WRITE: Limit = Limit::new("review-write", 20, 60 * 60);
/// Review photos uploaded from one address.
pub const REVIEW_IMAGE: Limit = Limit::new("review-image", 30, 60 * 60);
/// Reviews written or edited by one customer, whatever the address.
pub const REVIEW_WRITE_CUSTOMER: Limit = Limit::new("review-write-customer", 10, 60 * 60);
/// Review photos uploaded by one customer, whatever the address.
pub const REVIEW_IMAGE_CUSTOMER: Limit = Limit::new("review-image-customer", 15, 60 * 60);

pub async fn mcp(request: Request, next: Next) -> Response {
    limited(MCP.from_env("RATE_LIMIT_MCP"), request, next).await
}

pub async fn review_write(request: Request, next: Next) -> Response {
    limited(REVIEW_WRITE, request, next).await
}

pub async fn review_image(request: Request, next: Next) -> Response {
    limited(REVIEW_IMAGE, request, next).await
}

/// Counts one action of a signed-in customer against `limit`; 429 when it is used up.
pub fn check_customer(limit: Limit, customer_id: impl std::fmt::Display) -> Result<(), Error> {
    let key = customer_id.to_string();
    if is_blocked(limit, &key) {
        return Err(too_many_requests());
    }
    record(limit, &key);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_after_the_limit_and_frees_after_the_window() {
        let mut counters = Counters::default();
        let limit = Limit::new("test", 2, 60);
        let start = Instant::now();
        counters.add(limit, "a", start);
        counters.add(limit, "a", start);
        assert_eq!(counters.count(limit, "a", start), 2);
        assert_eq!(counters.count(limit, "b", start), 0);
        assert_eq!(
            counters.count(limit, "a", start + Duration::from_secs(61)),
            0
        );
    }

    #[test]
    fn the_owner_can_change_the_maximum_but_not_to_nothing() {
        assert_eq!(CHECKOUT.with_max(Some(" 40 ")).max, 40);
        for value in [None, Some(""), Some("0"), Some("-1"), Some("many")] {
            assert_eq!(CHECKOUT.with_max(value).max, CHECKOUT.max);
        }
    }

    #[test]
    fn mcp_allows_a_burst_of_300_per_minute_then_refuses() {
        let mut counters = Counters::default();
        let start = Instant::now();
        for _ in 0..MCP.max {
            assert!(counters.count(MCP, "203.0.113.7", start) < MCP.max);
            counters.add(MCP, "203.0.113.7", start);
        }
        assert_eq!(MCP.max, 300);
        assert!(counters.count(MCP, "203.0.113.7", start) >= MCP.max, "the 301st call is refused");
        assert_eq!(counters.count(MCP, "198.51.100.9", start), 0, "another address is not affected");
        assert_eq!(counters.count(MCP, "203.0.113.7", start + Duration::from_secs(61)), 0);
    }

    #[test]
    fn trusts_forwarded_address_only_from_a_private_proxy() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", "1.1.1.1, 9.9.9.9".parse().unwrap());
        let proxy = "172.18.0.1".parse().ok();
        let public = "8.8.8.8".parse().ok();
        assert_eq!(client_key(proxy, &headers), "9.9.9.9");
        assert_eq!(client_key(public, &headers), "8.8.8.8");
    }
}
