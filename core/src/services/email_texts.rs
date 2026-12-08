//! Plain text of the messages the core sends, in the store language (`pt-BR`, `es`, otherwise
//! English).

use crate::services::mail::Email;

#[derive(Clone, Copy)]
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

    pub fn pick<'a>(self, pt: &'a str, es: &'a str, en: &'a str) -> &'a str {
        match self {
            Self::Portuguese => pt,
            Self::Spanish => es,
            Self::English => en,
        }
    }
}

fn message(to: &str, store: &str, subject: &str, body: String) -> Email {
    Email {
        to: to.to_string(),
        subject: format!("{subject} · {store}"),
        body: format!("{body}\n\n{store}\n"),
    }
}

pub fn sign_in_code(language: Language, store: &str, to: &str, code: &str) -> Email {
    let subject = language.pick("Código de acesso", "Código de acceso", "Sign-in code");
    let body = language.pick(
        "Seu código de acesso ao painel é {code}.\nEle vale por 10 minutos. Se você não tentou entrar, troque a sua senha.",
        "Su código de acceso al panel es {code}.\nVale por 10 minutos. Si no intentó entrar, cambie su contraseña.",
        "Your code to sign in to the Admin is {code}.\nIt is valid for 10 minutes. If you did not try to sign in, change your password.",
    );
    message(to, store, subject, body.replace("{code}", code))
}

pub fn password_reset(language: Language, store: &str, to: &str, link: &str) -> Email {
    let subject = language.pick(
        "Redefinição de senha",
        "Restablecer la contraseña",
        "Password reset",
    );
    let body = language.pick(
        "Para criar uma nova senha, abra o link abaixo. Ele vale por 1 hora.\n{link}\nSe você não pediu isso, ignore esta mensagem.",
        "Para crear una nueva contraseña, abra el siguiente enlace. Vale por 1 hora.\n{link}\nSi no lo pidió, ignore este mensaje.",
        "To choose a new password, open the link below. It is valid for 1 hour.\n{link}\nIf you did not ask for it, ignore this message.",
    );
    message(to, store, subject, body.replace("{link}", link))
}

pub fn downloads_message(language: Language, store: &str, to: &str, order: &str, block: &str) -> Email {
    let subject = language.pick("Seus downloads", "Sus descargas", "Your downloads");
    let intro = language
        .pick(
            "Downloads do pedido {order}.",
            "Descargas del pedido {order}.",
            "Downloads for order {order}.",
        )
        .replace("{order}", order);
    message(to, store, subject, format!("{intro}\n\n{block}"))
}

/// `kind`: `past_due`, `canceled` or `suspended`.
pub fn subscription_message(language: Language, store: &str, to: &str, kind: &str, plan: &str) -> Email {
    let (subject, body) = match kind {
        "past_due" => (
            language.pick("Pagamento da assinatura pendente", "Pago de la suscripción pendiente", "Subscription payment due"),
            language.pick(
                "O pagamento da assinatura {plan} está pendente. Pague o pedido na sua conta para manter o acesso.",
                "El pago de la suscripción {plan} está pendiente. Pague el pedido en su cuenta para mantener el acceso.",
                "The payment for your {plan} subscription is due. Pay the order in your account to keep access.",
            ),
        ),
        "suspended" => (
            language.pick("Assinatura encerrada", "Suscripción finalizada", "Subscription ended"),
            language.pick(
                "A assinatura {plan} foi encerrada por falta de pagamento.",
                "La suscripción {plan} finalizó por falta de pago.",
                "Your {plan} subscription ended because it was not paid.",
            ),
        ),
        _ => (
            language.pick("Assinatura cancelada", "Suscripción cancelada", "Subscription canceled"),
            language.pick(
                "A assinatura {plan} foi cancelada e não será mais cobrada.",
                "La suscripción {plan} fue cancelada y no se cobrará más.",
                "Your {plan} subscription is canceled and will not be charged again.",
            ),
        ),
    };
    message(to, store, subject, body.replace("{plan}", plan))
}

pub fn test_message(language: Language, store: &str, to: &str) -> Email {
    let subject = language.pick("E-mail de teste", "Correo de prueba", "Test e-mail");
    let body = language.pick(
        "O envio de e-mail da loja está funcionando.",
        "El envío de correo de la tienda funciona.",
        "Your store can send e-mail.",
    );
    message(to, store, subject, body.to_string())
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
    let (subject, body) = match status {
        "pending_payment" => (
            language.pick("Pedido recebido", "Pedido recibido", "Order received"),
            language.pick(
                "Recebemos o pedido {order}, no valor de {total}. Avisaremos quando o pagamento for confirmado.",
                "Recibimos el pedido {order}, por {total}. Le avisaremos cuando se confirme el pago.",
                "We received order {order}, total {total}. We will tell you when the payment is confirmed.",
            ),
        ),
        "paid" => (
            language.pick("Pagamento confirmado", "Pago confirmado", "Payment confirmed"),
            language.pick(
                "O pagamento do pedido {order} ({total}) foi confirmado.",
                "Se confirmó el pago del pedido {order} ({total}).",
                "The payment for order {order} ({total}) is confirmed.",
            ),
        ),
        "shipped" => (
            language.pick("Pedido enviado", "Pedido enviado", "Order shipped"),
            language.pick(
                "O pedido {order} foi enviado.",
                "El pedido {order} fue enviado.",
                "Order {order} is on its way.",
            ),
        ),
        "delivered" => (
            language.pick("Pedido entregue", "Pedido entregado", "Order delivered"),
            language.pick(
                "O pedido {order} foi marcado como entregue.",
                "El pedido {order} figura como entregado.",
                "Order {order} was marked as delivered.",
            ),
        ),
        "canceled" => (
            language.pick("Pedido cancelado", "Pedido cancelado", "Order canceled"),
            language.pick(
                "O pedido {order} foi cancelado.",
                "El pedido {order} fue cancelado.",
                "Order {order} was canceled.",
            ),
        ),
        _ => return None,
    };
    let body = body
        .replace("{order}", order_number)
        .replace("{total}", total);
    Some(message(
        to,
        store,
        &format!("{subject} {order_number}"),
        body,
    ))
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
    }
}
