//! The wording of the messages the core sends, in the store language (`pt-BR`, `es`, otherwise
//! English). Every message is a template with `{variables}`; the owner can replace the subject and
//! text of each one (see `email_templates`).

use crate::services::mail::{Email, Tpl};

#[derive(Clone, Copy, Debug)]
pub enum Language {
    Portuguese,
    Spanish,
    English,
}

impl Language {
    pub fn from_locale(locale: &str) -> Self {
        let locale = locale.to_ascii_lowercase();
        if locale.starts_with("pt") {
            Self::Portuguese
        } else if locale.starts_with("es") {
            Self::Spanish
        } else {
            Self::English
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Portuguese => "pt",
            Self::Spanish => "es",
            Self::English => "en",
        }
    }

    pub fn from_code(code: &str) -> Self {
        Self::from_locale(code)
    }

    pub fn pick<'a>(self, pt: &'a str, es: &'a str, en: &'a str) -> &'a str {
        match self {
            Self::Portuguese => pt,
            Self::Spanish => es,
            Self::English => en,
        }
    }
}

/// One editable message. `subject` and `body` are `[pt, es, en]`.
pub struct Template {
    pub key: &'static str,
    /// The `{names}` the text may use.
    pub vars: &'static [&'static str],
    pub subject: [&'static str; 3],
    pub body: [&'static str; 3],
}

pub const TEMPLATES: &[Template] = &[
    Template {
        key: "order.pending_payment",
        vars: &["order", "total"],
        subject: ["Pedido recebido {order}", "Pedido recibido {order}", "Order received {order}"],
        body: [
            "Recebemos o pedido {order}, no valor de {total}. Avisaremos quando o pagamento for confirmado.",
            "Recibimos el pedido {order}, por {total}. Le avisaremos cuando se confirme el pago.",
            "We received order {order}, total {total}. We will tell you when the payment is confirmed.",
        ],
    },
    Template {
        key: "order.paid",
        vars: &["order", "total"],
        subject: ["Pagamento confirmado {order}", "Pago confirmado {order}", "Payment confirmed {order}"],
        body: [
            "O pagamento do pedido {order} ({total}) foi confirmado.",
            "Se confirmó el pago del pedido {order} ({total}).",
            "The payment for order {order} ({total}) is confirmed.",
        ],
    },
    Template {
        key: "order.shipped",
        vars: &["order", "total"],
        subject: ["Pedido enviado {order}", "Pedido enviado {order}", "Order shipped {order}"],
        body: [
            "O pedido {order} foi enviado.",
            "El pedido {order} fue enviado.",
            "Order {order} is on its way.",
        ],
    },
    Template {
        key: "order.delivered",
        vars: &["order", "total"],
        subject: ["Pedido entregue {order}", "Pedido entregado {order}", "Order delivered {order}"],
        body: [
            "O pedido {order} foi marcado como entregue.",
            "El pedido {order} figura como entregado.",
            "Order {order} was marked as delivered.",
        ],
    },
    Template {
        key: "order.canceled",
        vars: &["order", "total"],
        subject: ["Pedido cancelado {order}", "Pedido cancelado {order}", "Order canceled {order}"],
        body: [
            "O pedido {order} foi cancelado.",
            "El pedido {order} fue cancelado.",
            "Order {order} was canceled.",
        ],
    },
    Template {
        key: "downloads",
        vars: &["order", "downloads"],
        subject: ["Seus downloads", "Sus descargas", "Your downloads"],
        body: [
            "Downloads do pedido {order}.\n\n{downloads}",
            "Descargas del pedido {order}.\n\n{downloads}",
            "Downloads for order {order}.\n\n{downloads}",
        ],
    },
    Template {
        key: "subscription.past_due",
        vars: &["plan"],
        subject: [
            "Pagamento da assinatura pendente",
            "Pago de la suscripción pendiente",
            "Subscription payment due",
        ],
        body: [
            "O pagamento da assinatura {plan} está pendente. Pague o pedido na sua conta para manter o acesso.",
            "El pago de la suscripción {plan} está pendiente. Pague el pedido en su cuenta para mantener el acceso.",
            "The payment for your {plan} subscription is due. Pay the order in your account to keep access.",
        ],
    },
    Template {
        key: "subscription.suspended",
        vars: &["plan"],
        subject: ["Assinatura encerrada", "Suscripción finalizada", "Subscription ended"],
        body: [
            "A assinatura {plan} foi encerrada por falta de pagamento.",
            "La suscripción {plan} finalizó por falta de pago.",
            "Your {plan} subscription ended because it was not paid.",
        ],
    },
    Template {
        key: "subscription.canceled",
        vars: &["plan"],
        subject: ["Assinatura cancelada", "Suscripción cancelada", "Subscription canceled"],
        body: [
            "A assinatura {plan} foi cancelada e não será mais cobrada.",
            "La suscripción {plan} fue cancelada y no se cobrará más.",
            "Your {plan} subscription is canceled and will not be charged again.",
        ],
    },
    Template {
        key: "password_reset",
        vars: &["link"],
        subject: ["Redefinição de senha", "Restablecer la contraseña", "Password reset"],
        body: [
            "Para criar uma nova senha, abra o link abaixo. Ele vale por 1 hora.\n{link}\nSe você não pediu isso, ignore esta mensagem.",
            "Para crear una nueva contraseña, abra el siguiente enlace. Vale por 1 hora.\n{link}\nSi no lo pidió, ignore este mensaje.",
            "To choose a new password, open the link below. It is valid for 1 hour.\n{link}\nIf you did not ask for it, ignore this message.",
        ],
    },
    Template {
        key: "sign_in_code",
        vars: &["code"],
        subject: ["Código de acesso", "Código de acceso", "Sign-in code"],
        body: [
            "Seu código de acesso ao painel é {code}.\nEle vale por 10 minutos. Se você não tentou entrar, troque a sua senha.",
            "Su código de acceso al panel es {code}.\nVale por 10 minutos. Si no intentó entrar, cambie su contraseña.",
            "Your code to sign in to the Admin is {code}.\nIt is valid for 10 minutes. If you did not try to sign in, change your password.",
        ],
    },
    Template {
        key: "test",
        vars: &[],
        subject: ["E-mail de teste", "Correo de prueba", "Test e-mail"],
        body: [
            "O envio de e-mail da loja está funcionando.",
            "El envío de correo de la tienda funciona.",
            "Your store can send e-mail.",
        ],
    },
];

pub fn template(key: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|t| t.key == key)
}

fn index(language: Language) -> usize {
    match language {
        Language::Portuguese => 0,
        Language::Spanish => 1,
        Language::English => 2,
    }
}

/// The built-in subject and text of a template, in a language.
pub fn defaults(key: &str, language: Language) -> Option<(&'static str, &'static str)> {
    let t = template(key)?;
    let i = index(language);
    Some((t.subject[i], t.body[i]))
}

/// Replaces each `{name}` the lookup knows, in one pass, so a value that itself holds `{braces}` is
/// never replaced again. Other braces stay as they are.
pub fn replace_tokens(text: &str, lookup: &dyn Fn(&str) -> Option<String>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('}').map(|end| (end, lookup(&after[..end]))) {
            Some((end, Some(value))) => {
                out.push_str(&value);
                rest = &after[end + 1..];
            }
            _ => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Replaces `{name}` with each value.
pub fn fill(text: &str, vars: &[(&'static str, String)]) -> String {
    replace_tokens(text, &|name| vars.iter().find(|(n, _)| *n == name).map(|(_, v)| v.clone()))
}

/// Builds the message from a subject and text with `{variables}`, then the automatic extras and the
/// store signature.
pub fn compose(tpl: &Tpl, to: &str, subject: &str, body: &str) -> Email {
    let mut text = fill(body, &tpl.vars);
    if let Some(extra) = &tpl.extra {
        text = format!("{text}\n\n{extra}");
    }
    Email {
        to: to.to_string(),
        subject: format!("{} · {}", fill(subject, &tpl.vars), tpl.store),
        body: format!("{text}\n\n{}\n", tpl.store),
        template: Some(tpl.clone()),
        html: None,
    }
}

fn build(
    language: Language,
    key: &'static str,
    store: &str,
    to: &str,
    vars: Vec<(&'static str, String)>,
) -> Email {
    let tpl = Tpl { key, language, store: store.to_string(), vars, extra: None };
    let (subject, body) = defaults(key, language).unwrap_or(("", ""));
    compose(&tpl, to, subject, body)
}

/// Adds text the owner cannot edit (tracking, download links) below the message.
pub fn with_extra(email: Email, block: String) -> Email {
    let Some(mut tpl) = email.template.clone() else {
        return Email { body: format!("{}\n\n{block}\n", email.body.trim_end()), ..email };
    };
    tpl.extra = Some(block);
    let (subject, body) = defaults(tpl.key, tpl.language).unwrap_or(("", ""));
    compose(&tpl, &email.to, subject, body)
}

pub fn sign_in_code(language: Language, store: &str, to: &str, code: &str) -> Email {
    build(language, "sign_in_code", store, to, vec![("code", code.to_string())])
}

pub fn password_reset(language: Language, store: &str, to: &str, link: &str) -> Email {
    build(language, "password_reset", store, to, vec![("link", link.to_string())])
}

pub fn downloads_message(language: Language, store: &str, to: &str, order: &str, block: &str) -> Email {
    build(
        language,
        "downloads",
        store,
        to,
        vec![("order", order.to_string()), ("downloads", block.to_string())],
    )
}

/// `kind`: `past_due`, `canceled` or `suspended`.
pub fn subscription_message(language: Language, store: &str, to: &str, kind: &str, plan: &str) -> Email {
    let key = match kind {
        "past_due" => "subscription.past_due",
        "suspended" => "subscription.suspended",
        _ => "subscription.canceled",
    };
    build(language, key, store, to, vec![("plan", plan.to_string())])
}

pub fn test_message(language: Language, store: &str, to: &str) -> Email {
    build(language, "test", store, to, Vec::new())
}

/// `None` for statuses that do not deserve a message.
pub fn order_update(
    language: Language,
    store: &str,
    to: &str,
    order_number: &str,
    status: &str,
    total: &str,
) -> Option<Email> {
    let key = match status {
        "pending_payment" => "order.pending_payment",
        "paid" => "order.paid",
        "shipped" => "order.shipped",
        "delivered" => "order.delivered",
        "canceled" => "order.canceled",
        _ => return None,
    };
    Some(build(
        language,
        key,
        store,
        to,
        vec![("order", order_number.to_string()), ("total", total.to_string())],
    ))
}

/// Example values for the preview and the test send.
pub fn sample_vars(key: &str) -> Vec<(&'static str, String)> {
    template(key)
        .map(|t| {
            t.vars
                .iter()
                .map(|name| {
                    let value = match *name {
                        "order" => "OX-1042",
                        "total" => "BRL 129,90",
                        "plan" => "Plan",
                        "code" => "123456",
                        "link" => "https://example.com/reset?token=abc",
                        "downloads" => "Ebook.pdf\nhttps://example.com/download/abc",
                        _ => "…",
                    };
                    (*name, value.to_string())
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `1234` cents in `BRL` becomes `BRL 12.34` (`BRL 12,34` in Portuguese and Spanish).
pub fn format_amount(language: Language, currency: &str, cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let cents = cents.unsigned_abs();
    let separator = language.pick(",", ",", ".");
    format!(
        "{currency} {sign}{}{separator}{:02}",
        cents / 100,
        cents % 100
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_amounts_and_skips_unknown_statuses() {
        assert_eq!(
            format_amount(Language::Portuguese, "BRL", 1205),
            "BRL 12,05"
        );
        assert_eq!(format_amount(Language::English, "USD", 7), "USD 0.07");
        assert!(order_update(Language::English, "S", "a@b.co", "N1", "processing", "x").is_none());
        let mail = order_update(
            Language::from_locale("pt-BR"),
            "S",
            "a@b.co",
            "N1",
            "paid",
            "BRL 1,00",
        )
        .unwrap();
        assert!(mail.body.contains("N1") && mail.body.contains("BRL 1,00"));
        assert!(mail.subject.contains("N1") && mail.subject.ends_with("· S"));
    }

    #[test]
    fn every_default_only_uses_its_own_variables() {
        for t in TEMPLATES {
            for text in t.subject.iter().chain(t.body.iter()) {
                let mut rest = *text;
                while let Some(start) = rest.find('{') {
                    let end = rest[start..].find('}').expect("closed brace") + start;
                    let name = &rest[start + 1..end];
                    assert!(t.vars.contains(&name), "{} uses {{{name}}}", t.key);
                    rest = &rest[end + 1..];
                }
            }
        }
    }

    #[test]
    fn a_value_with_braces_is_not_replaced_again() {
        let vars = vec![("plan", "{total}".to_string()), ("total", "BRL 1".to_string())];
        assert_eq!(fill("{plan} / {total} / {nope}", &vars), "{total} / BRL 1 / {nope}");
    }

    #[test]
    fn extras_come_before_the_signature() {
        let mail = order_update(Language::English, "Shop", "a@b.co", "N1", "shipped", "x").unwrap();
        let mail = with_extra(mail, "Correios\nAB123".to_string());
        assert!(mail.body.contains("Correios\nAB123\n\nShop\n"));
    }
}
