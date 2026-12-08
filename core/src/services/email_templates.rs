//! The owner's wording for the messages the store sends. Messages without an edit use the built-in
//! text of `email_texts`.

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{ConnectionTrait, EntityTrait, Set};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    models::email_templates,
    services::{
        audit::{self, AuditActor},
        email_render,
        email_texts::{self, Language},
        mail::{self, Email},
        store_settings,
    },
};

const MAX_SUBJECT: usize = 200;
const MAX_BODY: usize = 5000;

#[derive(Debug, Serialize)]
pub struct TemplateView {
    pub key: &'static str,
    pub vars: &'static [&'static str],
    pub subject: String,
    pub body: String,
    pub default_subject: &'static str,
    pub default_body: &'static str,
    pub customized: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DraftInput {
    pub subject: Option<String>,
    pub body: Option<String>,
    /// Only for the test send.
    pub to: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Preview {
    pub subject: String,
    pub text: String,
    pub html: String,
}

/// Replaces the wording of a message with the owner's, when there is one.
pub async fn apply<C: ConnectionTrait>(conn: &C, email: Email) -> Result<Email> {
    let Some(tpl) = email.template.clone() else {
        return Ok(email);
    };
    match email_templates::Entity::find_by_id(tpl.key.to_string()).one(conn).await? {
        Some(row) => Ok(email_texts::compose(&tpl, &email.to, &row.subject, &row.body)),
        None => Ok(email),
    }
}

pub async fn list(ctx: &AppContext) -> Result<Vec<TemplateView>> {
    let language = language(ctx).await?;
    let saved = email_templates::Entity::find().all(&ctx.db).await?;
    Ok(email_texts::TEMPLATES
        .iter()
        .map(|t| {
            let (default_subject, default_body) =
                email_texts::defaults(t.key, language).unwrap_or(("", ""));
            let own = saved.iter().find(|row| row.key == t.key);
            TemplateView {
                key: t.key,
                vars: t.vars,
                subject: own.map_or(default_subject, |r| r.subject.as_str()).to_string(),
                body: own.map_or(default_body, |r| r.body.as_str()).to_string(),
                default_subject,
                default_body,
                customized: own.is_some(),
            }
        })
        .collect())
}

async fn language(ctx: &AppContext) -> Result<Language> {
    Ok(Language::from_locale(&store_settings::get_settings(ctx).await?.default_locale))
}

/// `{names}` in the text that the message does not provide.
fn unknown_variables(key: &str, text: &str) -> Vec<String> {
    let allowed = email_texts::template(key).map_or(&[][..], |t| t.vars);
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let Some(len) = rest[start..].find('}') else { break };
        let name = &rest[start + 1..start + len];
        if !name.is_empty()
            && name.chars().all(|c| c.is_ascii_lowercase() || c == '_')
            && !allowed.contains(&name)
            && !found.contains(&name.to_string())
        {
            found.push(name.to_string());
        }
        rest = &rest[start + len + 1..];
    }
    found
}

fn check(key: &str, subject: &str, body: &str) -> Result<()> {
    let bad = |m: String| Err(Error::BadRequest(m));
    if email_texts::template(key).is_none() {
        return Err(Error::NotFound);
    }
    if subject.trim().is_empty() || body.trim().is_empty() {
        return bad("the subject and the text cannot be empty".to_string());
    }
    if subject.chars().count() > MAX_SUBJECT || subject.contains('\n') {
        return bad(format!("the subject must be one line of at most {MAX_SUBJECT} characters"));
    }
    if body.chars().count() > MAX_BODY {
        return bad(format!("the text can have at most {MAX_BODY} characters"));
    }
    let mut unknown = unknown_variables(key, subject);
    unknown.extend(unknown_variables(key, body));
    if !unknown.is_empty() {
        let allowed = email_texts::template(key).map_or(&[][..], |t| t.vars);
        return bad(format!(
            "unknown variable {{{}}}. This message can use: {}",
            unknown.join("}, {"),
            if allowed.is_empty() { "none".to_string() } else { allowed.iter().map(|v| format!("{{{v}}}")).collect::<Vec<_>>().join(", ") }
        ));
    }
    Ok(())
}

pub async fn save(
    ctx: &AppContext,
    key: &str,
    subject: &str,
    body: &str,
    actor: &AuditActor,
) -> Result<()> {
    check(key, subject, body)?;
    let row = email_templates::ActiveModel {
        key: Set(key.to_string()),
        subject: Set(subject.trim().to_string()),
        body: Set(body.trim().to_string()),
        updated_at: Set(Utc::now().fixed_offset()),
    };
    if email_templates::Entity::find_by_id(key.to_string()).one(&ctx.db).await?.is_some() {
        row.update(&ctx.db).await?;
    } else {
        row.insert(&ctx.db).await?;
    }
    audit::record(&ctx.db, actor, "email_template.update", "email_template", key, json!({ "key": key })).await?;
    Ok(())
}

pub async fn reset(ctx: &AppContext, key: &str, actor: &AuditActor) -> Result<()> {
    if email_texts::template(key).is_none() {
        return Err(Error::NotFound);
    }
    email_templates::Entity::delete_by_id(key.to_string()).exec(&ctx.db).await?;
    audit::record(&ctx.db, actor, "email_template.reset", "email_template", key, json!({ "key": key })).await?;
    Ok(())
}

/// The message with sample values, from the draft when there is one, else from what is saved.
async fn sample(ctx: &AppContext, key: &str, draft: &DraftInput, to: &str) -> Result<Email> {
    let view = list(ctx)
        .await?
        .into_iter()
        .find(|t| t.key == key)
        .ok_or(Error::NotFound)?;
    let subject = draft.subject.clone().unwrap_or(view.subject);
    let body = draft.body.clone().unwrap_or(view.body);
    check(key, &subject, &body)?;
    let store = store_settings::get_settings(ctx).await?;
    let tpl = mail::Tpl {
        key: email_texts::template(key).map(|t| t.key).ok_or(Error::NotFound)?,
        language: Language::from_locale(&store.default_locale),
        store: store.store_name,
        vars: email_texts::sample_vars(key),
        extra: None,
    };
    let mut email = email_texts::compose(&tpl, to, &subject, &body);
    // Already the owner's wording: sending must not look it up again.
    email.template = None;
    Ok(email)
}

pub async fn preview(ctx: &AppContext, key: &str, draft: &DraftInput) -> Result<Preview> {
    let email = sample(ctx, key, draft, "customer@example.com").await?;
    let branding = email_render::branding(ctx).await?;
    Ok(Preview {
        html: email_render::html(&branding, &email.subject, &email.body),
        subject: email.subject,
        text: email.body,
    })
}

pub async fn send_test(ctx: &AppContext, key: &str, draft: &DraftInput) -> Result<()> {
    let to = draft
        .to
        .as_deref()
        .map(str::trim)
        .filter(|v| v.contains('@'))
        .ok_or_else(|| Error::BadRequest("'to' must be an e-mail address".to_string()))?;
    let email = sample(ctx, key, draft, to).await?;
    mail::send(ctx, &email).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_variables_of_the_message_are_accepted() {
        assert!(check("order.paid", "Pago {order}", "Total {total}").is_ok());
        assert!(check("order.paid", "x", "{code}").is_err());
        assert!(check("test", "x", "{order}").is_err());
        assert!(check("order.paid", "", "x").is_err());
        assert!(check("order.paid", "a\nb", "x").is_err());
        assert!(check("nope", "a", "b").is_err());
        // Text with braces that is not a variable is plain text.
        assert!(check("order.paid", "x", "use {Braces} and {1}").is_ok());
    }
}
