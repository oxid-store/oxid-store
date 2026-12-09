//! The HTML version of a message: the store's logo and color around the text.

use crate::services::{mail::Item, seo};
use loco_rs::app::AppContext;

const DEFAULT_COLOR: &str = "#1f2937";

pub struct Branding {
    pub store: String,
    pub color: String,
    pub logo_url: Option<String>,
}

/// A path on this store becomes an absolute address; mail clients have no base to resolve it.
pub fn absolute(base: &str, url: String) -> String {
    if url.starts_with('/') {
        format!("{base}{url}")
    } else {
        url
    }
}

/// The store's name, color and logo; a logo path on this store becomes an absolute address.
pub async fn branding(ctx: &AppContext) -> loco_rs::Result<Branding> {
    let store = crate::services::store_settings::get_settings(ctx).await?;
    let logo_url = store.logo_url.map(|url| absolute(&seo::public_url(ctx), url));
    Ok(Branding {
        store: store.store_name,
        color: store.brand_color.unwrap_or_else(|| DEFAULT_COLOR.to_string()),
        logo_url,
    })
}

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// Black or white, whichever reads better on the color.
fn text_on(color: &str) -> &'static str {
    let channel = |i: usize| u32::from_str_radix(color.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0);
    let luminance = (299 * channel(1) + 587 * channel(3) + 114 * channel(5)) / 1000;
    if luminance > 160 {
        "#111827"
    } else {
        "#ffffff"
    }
}

/// One line of text, with web addresses turned into links.
fn line(text: &str, color: &str) -> String {
    text.split(' ')
        .map(|word| {
            if word.starts_with("https://") || word.starts_with("http://") {
                format!(
                    "<a href=\"{0}\" style=\"color:{color}\">{0}</a>",
                    escape(word)
                )
            } else {
                escape(word)
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Text as HTML for a value placed inside a template: escaped, links made, line breaks kept.
pub fn html_fragment(text: &str) -> String {
    text.split('\n')
        .map(|l| line(l, "inherit"))
        .collect::<Vec<_>>()
        .join("<br>")
}

/// The products of an order: image, name, quantity and line total.
pub fn items_table(items: &[Item]) -> String {
    let cell = "padding:8px 0 8px 12px;border-bottom:1px solid #e5e7eb;vertical-align:middle";
    let rows = items
        .iter()
        .map(|item| {
            let image = item.image.as_deref().map_or_else(String::new, |url| {
                format!(
                    "<img src=\"{}\" alt=\"\" width=\"56\" height=\"56\" style=\"display:block;width:56px;height:56px;object-fit:cover;border:0;border-radius:6px\">",
                    escape(url)
                )
            });
            format!(
                "<tr><td width=\"56\" style=\"{cell};padding-left:0\">{image}</td><td style=\"{cell}\">{name}</td>\
<td style=\"{cell};white-space:nowrap\">{quantity} x</td><td align=\"right\" style=\"{cell};white-space:nowrap\">{price}</td></tr>",
                name = escape(&item.name),
                quantity = item.quantity,
                price = escape(&item.price),
            )
        })
        .collect::<String>();
    format!("<table role=\"presentation\" width=\"100%\" cellpadding=\"0\" cellspacing=\"0\" style=\"width:100%;margin:0 0 16px;border-collapse:collapse\">{rows}</table>")
}

/// `items` is the text that `{items}` put in the body and the table that takes its place.
pub fn html(branding: &Branding, subject: &str, body: &str, items: Option<(&str, &str)>) -> String {
    let color = if branding.color.len() == 7 && branding.color.starts_with('#') {
        branding.color.as_str()
    } else {
        DEFAULT_COLOR
    };
    let on = text_on(color);
    let header = match &branding.logo_url {
        Some(url) => format!(
            "<img src=\"{}\" alt=\"{}\" height=\"44\" style=\"display:block;height:44px;max-width:240px;border:0\">",
            escape(url),
            escape(&branding.store)
        ),
        None => format!(
            "<span style=\"font-size:20px;font-weight:700;color:{on}\">{}</span>",
            escape(&branding.store)
        ),
    };
    let to_paragraphs = |text: &str| {
        text.trim()
            .split("\n\n")
            .filter(|p| !p.is_empty())
            .map(|p| {
                let lines = p.split('\n').map(|l| line(l, color)).collect::<Vec<_>>().join("<br>");
                format!("<p style=\"margin:0 0 16px;line-height:1.55\">{lines}</p>")
            })
            .collect::<String>()
    };
    let paragraphs = match items {
        Some((text, table)) if !text.is_empty() => {
            body.split(text).map(to_paragraphs).collect::<Vec<_>>().join(table)
        }
        _ => to_paragraphs(body),
    };
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{title}</title></head>\
<body style=\"margin:0;padding:24px 12px;background:#f3f4f6;font-family:-apple-system,Segoe UI,Helvetica,Arial,sans-serif;color:#111827\">\
<table role=\"presentation\" width=\"100%\" cellpadding=\"0\" cellspacing=\"0\"><tr><td align=\"center\">\
<table role=\"presentation\" width=\"600\" cellpadding=\"0\" cellspacing=\"0\" style=\"width:100%;max-width:600px;background:#ffffff;border-radius:8px;overflow:hidden\">\
<tr><td style=\"background:{color};padding:20px 28px\">{header}</td></tr>\
<tr><td style=\"padding:28px;font-size:15px\">{paragraphs}</td></tr>\
<tr><td style=\"padding:16px 28px;border-top:1px solid #e5e7eb;font-size:12px;color:#6b7280\">{store}</td></tr>\
</table></td></tr></table></body></html>",
        title = escape(subject),
        store = escape(&branding.store),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brand(color: &str, logo: Option<&str>) -> Branding {
        Branding { store: "Loja <x>".into(), color: color.into(), logo_url: logo.map(String::from) }
    }

    #[test]
    fn text_is_escaped_and_links_are_made() {
        let out = html(&brand("#112233", None), "S", "Oi <b>\nhttps://a.co/x?a=1&b=2\n\nFim", None);
        assert!(!out.contains("<b>"));
        assert!(out.contains("&lt;b&gt;"));
        assert!(out.contains("href=\"https://a.co/x?a=1&amp;b=2\""));
        assert!(out.contains("Loja &lt;x&gt;"));
        assert_eq!(out.matches("<p ").count(), 2);
    }

    #[test]
    fn header_text_follows_the_color_and_logo_replaces_the_name() {
        assert!(html(&brand("#000000", None), "S", "a", None).contains("color:#ffffff"));
        assert!(html(&brand("#ffee00", None), "S", "a", None).contains("color:#111827\">Loja"));
        let with_logo = html(&brand("#112233", Some("https://a.co/l.png\" onerror=\"x")), "S", "a", None);
        assert!(with_logo.contains("<img src=\"https://a.co/l.png&quot; onerror=&quot;x\""));
    }

    #[test]
    fn the_items_text_becomes_an_escaped_table() {
        let items = [Item {
            name: "<script>x</script>".into(),
            quantity: 2,
            price: "BRL 1,00".into(),
            image: Some("https://a.co/i.png\" onerror=\"x".into()),
        }];
        let table = items_table(&items);
        let text = "2 x <script>x</script>: BRL 1,00";
        let out = html(&brand("#112233", None), "S", &format!("Hi\n\n{text}\n\nBye"), Some((text, &table)));
        assert!(!out.contains("<script>") && out.contains("&lt;script&gt;"));
        assert!(out.contains("src=\"https://a.co/i.png&quot; onerror=&quot;x\""));
        assert!(!out.contains("2 x &lt;"));
        assert!(out.find(">Hi</p>").unwrap() < out.find(&table).unwrap());
        assert!(out.find(&table).unwrap() < out.find(">Bye</p>").unwrap());
        assert_eq!(absolute("https://s.co", "/media/a.png".into()), "https://s.co/media/a.png");
    }
}
