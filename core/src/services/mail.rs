//! Outgoing e-mail. An active `email` plugin sends it; otherwise the SMTP server set in the Admin
//! does. Messages that can wait go through `email_outbox`, which retries.

use std::time::Duration;

use chrono::Utc;
use lettre::{
    message::{Mailbox, MultiPart},
    transport::smtp::authentication::Credentials,
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
};
use loco_rs::{environment::Environment, prelude::*};
use sea_orm::{ConnectionTrait, DatabaseBackend, EntityTrait, Set, Statement, TransactionTrait};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::{
    models::{email_outbox, email_settings},
    plugins::{crypto, manager},
    services::audit::{self, AuditActor},
};

const SETTINGS_ID: i32 = 1;
const SMTP_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_ATTEMPTS: i32 = 5;
const SECURITY_MODES: [&str; 3] = ["starttls", "tls", "none"];

/// One line of an order, for the table of the HTML version.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    pub quantity: i32,
    /// The line total, already formatted.
    pub price: String,
    /// Absolute address of the product image.
    pub image: Option<String>,
}

/// What a message is made of, so the owner's own wording can replace the built-in one.
#[derive(Clone, Debug)]
pub struct Tpl {
    pub key: &'static str,
    pub language: crate::services::email_texts::Language,
    pub store: String,
    pub vars: Vec<(&'static str, String)>,
    /// Text added below the wording that the owner cannot edit (tracking, download links).
    pub extra: Option<String>,
    /// The order's products; empty for messages that are not about an order.
    pub items: Vec<Item>,
}

impl Tpl {
    /// For the outbox: the message is sent later, and the theme's e-mail needs these values.
    fn to_json(&self) -> serde_json::Value {
        json!({
            "key": self.key,
            "language": self.language.code(),
            "store": self.store,
            "vars": self.vars.iter().map(|(n, v)| json!([n, v])).collect::<Vec<_>>(),
            "extra": self.extra,
            "items": self.items,
        })
    }

    fn from_json(value: &serde_json::Value) -> Option<Self> {
        let key = crate::services::email_texts::template(value["key"].as_str()?)?.key;
        let vars = value["vars"]
            .as_array()?
            .iter()
            .filter_map(|pair| {
                let name = pair[0].as_str()?;
                let name = crate::services::email_texts::template(key)?
                    .vars
                    .iter()
                    .find(|known| **known == name)?;
                Some((*name, pair[1].as_str()?.to_string()))
            })
            .collect();
        Some(Self {
            key,
            language: crate::services::email_texts::Language::from_code(value["language"].as_str()?),
            store: value["store"].as_str()?.to_string(),
            vars,
            extra: value["extra"].as_str().map(String::from),
            // Rows queued before items existed have none.
            items: Vec::<Item>::deserialize(&value["items"]).unwrap_or_default(),
        })
    }
}

#[derive(Clone, Debug)]
pub struct Email {
    pub to: String,
    pub subject: String,
    pub body: String,
    pub template: Option<Tpl>,
    /// A ready HTML version (the theme's); otherwise the core's own layout is used.
    pub html: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct EmailSettingsView {
    pub enabled: bool,
    pub smtp_host: Option<String>,
    pub smtp_port: i32,
    pub smtp_security: String,
    pub smtp_username: Option<String>,
    /// The password itself is never returned.
    pub has_password: bool,
    pub from_email: Option<String>,
    pub from_name: Option<String>,
    pub order_emails: bool,
    /// Slug of the `email` plugin that replaces SMTP, when one is active.
    pub plugin: Option<String>,
    /// The sender set in the plugin's own settings. It wins over `from_email` and `from_name`.
    pub plugin_from_email: Option<String>,
    pub plugin_from_name: Option<String>,
    pub ready: bool,
}

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct UpdateEmailSettingsInput {
    pub enabled: bool,
    pub smtp_host: Option<String>,
    pub smtp_port: i32,
    pub smtp_security: String,
    pub smtp_username: Option<String>,
    /// Absent or empty keeps the saved password.
    pub smtp_password: Option<String>,
    pub from_email: Option<String>,
    pub from_name: Option<String>,
    pub order_emails: bool,
}

fn clean(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

pub async fn load_settings<C: ConnectionTrait>(conn: &C) -> Result<Option<email_settings::Model>> {
    Ok(email_settings::Entity::find_by_id(SETTINGS_ID)
        .one(conn)
        .await?)
}

fn smtp_ready(settings: Option<&email_settings::Model>) -> bool {
    settings.is_some_and(|s| s.enabled && s.smtp_host.is_some() && s.from_email.is_some())
}

/// True when there is a way to deliver e-mail.
pub async fn is_configured(ctx: &AppContext) -> Result<bool> {
    if manager::active_email_plugin(ctx).await?.is_some() {
        return Ok(true);
    }
    Ok(smtp_ready(load_settings(&ctx.db).await?.as_ref()))
}

/// Codes and reset links may be written to the log: always outside production, and in production
/// only when the operator asks for it.
pub fn secrets_in_log(ctx: &AppContext) -> bool {
    !matches!(ctx.environment, Environment::Production)
        || std::env::var("ADMIN_LOGIN_CODE_IN_LOG").is_ok_and(|v| v.eq_ignore_ascii_case("true"))
}

pub async fn get_settings(ctx: &AppContext) -> Result<EmailSettingsView> {
    let saved = load_settings(&ctx.db).await?;
    let active = manager::active_email_plugin(ctx).await?;
    let plugin_sender = active
        .as_ref()
        .and_then(|model| crate::plugins::crypto::decrypt_config(&model.config_encrypted).ok())
        .map(|config| {
            let text = |key: &str| {
                config
                    .get(key)
                    .and_then(|v| v.as_str())
                    .map(|v| v.trim().to_string())
                    .filter(|v| !v.is_empty())
            };
            (text("from_email"), text("from_name"))
        });
    let plugin = active.map(|model| model.slug);
    let ready = plugin.is_some() || smtp_ready(saved.as_ref());
    let mut view = match saved {
        Some(s) => EmailSettingsView {
            enabled: s.enabled,
            smtp_host: s.smtp_host,
            smtp_port: s.smtp_port,
            smtp_security: s.smtp_security,
            smtp_username: s.smtp_username,
            has_password: s.smtp_password_encrypted.is_some(),
            from_email: s.from_email,
            from_name: s.from_name,
            order_emails: s.order_emails,
            plugin,
            plugin_from_email: None,
            plugin_from_name: None,
            ready,
        },
        None => EmailSettingsView {
            enabled: false,
            smtp_host: None,
            smtp_port: 587,
            smtp_security: "starttls".to_string(),
            smtp_username: None,
            has_password: false,
            from_email: None,
            from_name: None,
            order_emails: true,
            plugin,
            plugin_from_email: None,
            plugin_from_name: None,
            ready,
        },
    };
    if let Some((from_email, from_name)) = plugin_sender {
        view.plugin_from_email = from_email;
        view.plugin_from_name = from_name;
    }
    Ok(view)
}

pub async fn update_settings(
    ctx: &AppContext,
    input: UpdateEmailSettingsInput,
    actor: &AuditActor,
) -> Result<EmailSettingsView> {
    let bad = |message: &str| Error::BadRequest(message.to_string());
    if !SECURITY_MODES.contains(&input.smtp_security.as_str()) {
        return Err(bad("smtp_security must be starttls, tls or none"));
    }
    if !(1..=65535).contains(&input.smtp_port) {
        return Err(bad("smtp_port must be between 1 and 65535"));
    }
    let host = clean(input.smtp_host);
    let from_email = clean(input.from_email);
    if let Some(from) = &from_email {
        from.parse::<lettre::Address>()
            .map_err(|_| bad("from_email is not a valid address"))?;
    }
    if input.enabled && (host.is_none() || from_email.is_none()) {
        return Err(bad("smtp_host and from_email are required to enable SMTP"));
    }

    let saved = load_settings(&ctx.db).await?;
    let password = match clean(input.smtp_password) {
        Some(password) => Some(crypto::encrypt_config(&json!({ "password": password }))?),
        // A saved password is only reused for the same server and user.
        None => saved.as_ref().and_then(|s| {
            (s.smtp_host == host && s.smtp_username == clean(input.smtp_username.clone()))
                .then(|| s.smtp_password_encrypted.clone())
                .flatten()
        }),
    };

    let model = email_settings::ActiveModel {
        id: Set(SETTINGS_ID),
        enabled: Set(input.enabled),
        smtp_host: Set(host.clone()),
        smtp_port: Set(input.smtp_port),
        smtp_security: Set(input.smtp_security),
        smtp_username: Set(clean(input.smtp_username)),
        smtp_password_encrypted: Set(password),
        from_email: Set(from_email),
        from_name: Set(clean(input.from_name)),
        order_emails: Set(input.order_emails),
        updated_at: Set(Utc::now().fixed_offset()),
    };
    if saved.is_some() {
        model.update(&ctx.db).await?;
    } else {
        model.insert(&ctx.db).await?;
    }

    audit::record(
        &ctx.db,
        actor,
        "email.settings_update",
        "email_settings",
        SETTINGS_ID.to_string(),
        json!({ "smtp_host": host, "enabled": input.enabled }),
    )
    .await?;
    get_settings(ctx).await
}

fn address(email: &str) -> Result<lettre::Address> {
    email
        .trim()
        .parse()
        .map_err(|_| Error::BadRequest(format!("invalid e-mail address '{email}'")))
}

async fn send_smtp(settings: &email_settings::Model, email: &Email, html: &str) -> Result<()> {
    let host = settings.smtp_host.as_deref().unwrap_or_default();
    let from = settings.from_email.as_deref().unwrap_or_default();
    let fail = |e: &dyn std::fmt::Display| Error::BadRequest(format!("e-mail not sent: {e}"));

    let message = Message::builder()
        .from(Mailbox::new(settings.from_name.clone(), address(from)?))
        .to(Mailbox::new(None, address(&email.to)?))
        .subject(email.subject.clone())
        .multipart(MultiPart::alternative_plain_html(email.body.clone(), html.to_string()))
        .map_err(|e| fail(&e))?;

    let mut builder = match settings.smtp_security.as_str() {
        "tls" => AsyncSmtpTransport::<Tokio1Executor>::relay(host).map_err(|e| fail(&e))?,
        "none" => AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(host),
        _ => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(host).map_err(|e| fail(&e))?,
    };
    builder = builder
        .port(u16::try_from(settings.smtp_port).unwrap_or(587))
        .timeout(Some(SMTP_TIMEOUT));

    if let (Some(user), Some(secret)) = (&settings.smtp_username, &settings.smtp_password_encrypted)
    {
        let password = crypto::decrypt_config(secret)?["password"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        builder = builder.credentials(Credentials::new(user.clone(), password));
    }

    builder.build().send(message).await.map_err(|e| fail(&e))?;
    Ok(())
}

/// Sends now. Use [`enqueue`] for anything that can be retried later.
pub async fn send(ctx: &AppContext, email: &Email) -> Result<()> {
    let Some(email) = crate::services::email_templates::apply(&ctx.db, email.clone()).await? else {
        return Ok(());
    };
    let email = &email;
    let branding = crate::services::email_render::branding(ctx).await?;
    let html = email.html.clone().unwrap_or_else(|| {
        crate::services::email_theme::message(&branding, email.template.as_ref(), &email.subject, &email.body)
    });
    let settings = load_settings(&ctx.db).await?;
    if let Some(plugin) = manager::active_email_plugin(ctx).await? {
        address(&email.to)?;
        return manager::send_with_email_plugin(
            ctx,
            &plugin,
            json!({
                "to": email.to,
                "subject": email.subject,
                "text": email.body,
                "html": html,
                "from_email": settings.as_ref().and_then(|s| s.from_email.clone()),
                "from_name": settings.as_ref().and_then(|s| s.from_name.clone()),
            }),
        )
        .await;
    }
    match settings {
        Some(s) if smtp_ready(Some(&s)) => send_smtp(&s, email, &html).await,
        _ => Err(Error::BadRequest(
            "e-mail delivery is not configured".to_string(),
        )),
    }
}

pub async fn enqueue<C: ConnectionTrait>(conn: &C, email: Email) -> Result<()> {
    let Some(email) = crate::services::email_templates::apply(conn, email).await? else {
        return Ok(());
    };
    let now = Utc::now().fixed_offset();
    email_outbox::ActiveModel {
        id: Set(Uuid::new_v4()),
        recipient: Set(email.to),
        subject: Set(email.subject),
        body: Set(email.body),
        template: Set(email.template.as_ref().map(Tpl::to_json)),
        attempts: Set(0),
        next_attempt_at: Set(now),
        sent_at: Set(None),
        last_error: Set(None),
        created_at: Set(now),
    }
    .insert(conn)
    .await?;
    Ok(())
}

/// Sends the queued messages that are due. Returns how many were handled.
pub async fn process_outbox(ctx: &AppContext, batch: i64) -> Result<u64> {
    let txn = ctx.db.begin().await?;
    // Claiming pushes the next attempt forward, so another instance does not send it too.
    let claim = Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        r#"
        UPDATE email_outbox SET attempts = attempts + 1,
               next_attempt_at = now() + (attempts + 1) * interval '5 minutes'
        WHERE id IN (
            SELECT id FROM email_outbox
            WHERE sent_at IS NULL AND attempts < $2 AND next_attempt_at <= now()
            ORDER BY created_at LIMIT $1
            FOR UPDATE SKIP LOCKED
        )
        RETURNING *
        "#,
        vec![batch.into(), MAX_ATTEMPTS.into()],
    );
    let due = email_outbox::Entity::find()
        .from_raw_sql(claim)
        .all(&txn)
        .await?;
    txn.commit().await?;

    let count = due.len() as u64;
    for row in due {
        let email = Email {
            to: row.recipient.clone(),
            subject: row.subject.clone(),
            body: row.body.clone(),
            template: row.template.as_ref().and_then(Tpl::from_json),
            html: None,
        };
        let outcome = send(ctx, &email).await;
        let attempts = row.attempts;
        let id = row.id;
        let mut active: email_outbox::ActiveModel = row.into();
        match outcome {
            Ok(()) => {
                active.sent_at = Set(Some(Utc::now().fixed_offset()));
                active.last_error = Set(None);
                // Bodies may hold reset links: nothing keeps them once the job is over.
                active.body = Set(String::new());
                active.template = Set(None);
            }
            Err(error) => {
                tracing::warn!(email_id = %id, attempts, error = %error, "failed to send e-mail");
                active.last_error = Set(Some(error.to_string()));
                if attempts >= MAX_ATTEMPTS {
                    active.body = Set(String::new());
                    active.template = Set(None);
                }
            }
        }
        active.update(&ctx.db).await?;
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::email_texts::{self, Language};

    #[test]
    fn what_a_queued_message_is_made_of_survives_the_outbox() {
        let items = vec![Item {
            name: "Mug".into(),
            quantity: 2,
            price: "BRL 1,00".into(),
            image: Some("https://a.co/m.png".into()),
        }];
        let vars = vec![("order", "N1".to_string()), ("order_link", "https://a.co/orders/1".to_string())];
        let email = email_texts::with_extra(
            email_texts::order_update(Language::Portuguese, "Loja", "a@b.co", "paid", vars, items).unwrap(),
            "link https://x.co".to_string(),
        );
        let json = email.template.as_ref().unwrap().to_json();
        let back = Tpl::from_json(&json).unwrap();
        assert_eq!(back.key, "order.paid");
        assert_eq!(back.store, "Loja");
        assert_eq!(back.extra.as_deref(), Some("link https://x.co"));
        assert!(back.vars.iter().any(|(n, v)| *n == "order" && v == "N1"));
        assert!(back.vars.iter().any(|(n, _)| *n == "order_link"));
        assert_eq!(back.items[0].name, "Mug");
        assert_eq!(back.items[0].image.as_deref(), Some("https://a.co/m.png"));
        // A row queued before items existed still parses.
        let old = json!({"key":"order.paid","language":"pt","store":"s","vars":[["order","N1"]],"extra":null});
        assert!(Tpl::from_json(&old).unwrap().items.is_empty());
        // An unknown key or an unknown variable name is dropped, not trusted.
        assert!(Tpl::from_json(&serde_json::json!({"key":"nope","language":"pt","store":"s","vars":[]})).is_none());
    }
}
