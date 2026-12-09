//! E-mails that come with the storefront theme: `emails/<key>.html`, named after the key of the
//! message, and an optional `emails/_layout.html` around them. The core only replaces `{variables}`
//! (their values escaped); nothing in a template runs.

use std::{fs, path::PathBuf};

use crate::services::{
    email_render::{self, Branding},
    email_texts,
    mail::Tpl,
};

pub const DIR: &str = "emails";
const LAYOUT: &str = "_layout.html";
const MAX_BYTES: u64 = 200 * 1024;

fn dir() -> PathBuf {
    crate::controllers::storefront::spa::storefront_dir().join(DIR)
}

/// Reads one file of the folder when it is a regular file of a sensible size.
fn read(name: &str) -> Option<String> {
    let path = dir().join(name);
    let meta = fs::symlink_metadata(&path).ok()?;
    if !meta.is_file() || meta.len() > MAX_BYTES {
        return None;
    }
    fs::read_to_string(path).ok()
}

/// The file of a known message, or `None`.
pub fn file_name(key: &str) -> Option<String> {
    email_texts::template(key)?;
    let name = format!("{key}.html");
    read(&name).map(|_| format!("{DIR}/{name}"))
}

fn text_to_html(text: &str) -> String {
    email_render::html_fragment(text)
}

/// The HTML of a message: the theme's file when it has one, else the core's layout.
pub fn message(branding: &Branding, tpl: Option<&Tpl>, subject: &str, body: &str) -> String {
    if let Some(page) = tpl.and_then(|tpl| render(branding, tpl, subject)) {
        return page;
    }
    let items = tpl.filter(|tpl| !tpl.items.is_empty()).and_then(|tpl| {
        let text = &tpl.vars.iter().find(|(n, _)| *n == "items")?.1;
        Some((text.as_str(), email_render::items_table(&tpl.items)))
    });
    let items = items.as_ref().map(|(text, table)| (*text, table.as_str()));
    email_render::html(branding, subject, body, items)
}

/// The theme's version of the message, with the values in place, or `None` when the theme has none.
pub fn render(branding: &Branding, tpl: &Tpl, subject: &str) -> Option<String> {
    email_texts::template(tpl.key)?;
    let content = read(&format!("{}.html", tpl.key))?;
    let page = match read(LAYOUT) {
        Some(layout) if !content.to_ascii_lowercase().contains("<html") => {
            layout.replace("{content}", &content)
        }
        _ => content,
    };

    let logo = match &branding.logo_url {
        Some(url) => format!(
            "<img src=\"{}\" alt=\"{}\" height=\"44\" style=\"display:block;height:44px;max-width:240px;border:0\">",
            email_render::escape(url),
            email_render::escape(&branding.store)
        ),
        None => email_render::escape(&branding.store),
    };
    let extra = tpl.extra.as_deref().map(text_to_html);
    let lookup = |name: &str| -> Option<String> {
        match name {
            "store" => Some(email_render::escape(&branding.store)),
            "color" => Some(email_render::escape(&branding.color)),
            "logo" => Some(logo.clone()),
            "logo_url" => Some(email_render::escape(branding.logo_url.as_deref().unwrap_or(""))),
            "subject" => Some(email_render::escape(subject)),
            "extra" => Some(extra.clone().unwrap_or_default()),
            "items" if !tpl.items.is_empty() => Some(email_render::items_table(&tpl.items)),
            // `{link_attr}` is the value only escaped, for use inside an attribute such as href.
            other => match other.strip_suffix("_attr") {
                Some(base) => tpl.vars.iter().find(|(n, _)| *n == base).map(|(_, v)| email_render::escape(v)),
                None => tpl.vars.iter().find(|(n, _)| *n == other).map(|(_, v)| text_to_html(v)),
            },
        }
    };
    let mut out = email_texts::replace_tokens(&page, &lookup);
    // Text the template did not place goes at the end, so tracking and download links never vanish.
    if let (Some(extra), false) = (&extra, page.contains("{extra}")) {
        out = match out.rfind("</body>") {
            Some(at) => format!("{}{extra}{}", &out[..at], &out[at..]),
            None => format!("{out}{extra}"),
        };
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::email_texts::Language;

    /// The tests that set `STOREFRONT_PATH` take turns.
    static ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn tpl(plan: &str) -> Tpl {
        Tpl {
            key: "subscription.canceled",
            language: Language::English,
            store: "Shop".into(),
            vars: vec![("plan", plan.to_string())],
            extra: None,
            items: Vec::new(),
        }
    }

    #[test]
    fn attribute_variants_are_only_escaped() {
        let _env = ENV.lock().unwrap_or_else(|e| e.into_inner());
        let branding = Branding { store: "Shop".into(), color: "#112233".into(), logo_url: None };
        let dir = std::env::temp_dir().join(format!("oxid-theme-attr-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(DIR)).unwrap();
        std::fs::write(dir.join(DIR).join("subscription.canceled.html"), "<a href=\"{plan_attr}\">{plan}</a>").unwrap();
        std::env::set_var("STOREFRONT_PATH", &dir);
        let out = render(&branding, &tpl("https://a.co/?x=1&y=\"2"), "S").unwrap();
        assert!(out.starts_with("<a href=\"https://a.co/?x=1&amp;y=&quot;2\">"));
        std::env::remove_var("STOREFRONT_PATH");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_theme_file_gets_the_items_table() {
        let _env = ENV.lock().unwrap_or_else(|e| e.into_inner());
        let branding = Branding { store: "Shop".into(), color: "#112233".into(), logo_url: None };
        let dir = std::env::temp_dir().join(format!("oxid-theme-items-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(DIR)).unwrap();
        std::fs::write(dir.join(DIR).join("order.paid.html"), "<div>{items}</div>").unwrap();
        std::env::set_var("STOREFRONT_PATH", &dir);
        let mut tpl = tpl("x");
        tpl.key = "order.paid";
        tpl.vars = vec![("items", "1 x <i>: 1".to_string())];
        tpl.items = vec![crate::services::mail::Item { name: "<i>".into(), quantity: 1, price: "1".into(), image: None }];
        let out = message(&branding, Some(&tpl), "S", "unused");
        assert!(out.starts_with("<div><table") && out.contains("&lt;i&gt;") && !out.contains("<i>"));
        std::env::remove_var("STOREFRONT_PATH");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn only_known_keys_are_read() {
        assert!(file_name("../../etc/passwd").is_none());
        assert!(file_name("_layout").is_none());
        assert!(file_name("nope").is_none());
    }

    #[test]
    fn values_are_escaped_and_not_replaced_twice() {
        let _env = ENV.lock().unwrap_or_else(|e| e.into_inner());
        let branding = Branding { store: "Shop".into(), color: "#112233".into(), logo_url: None };
        let dir = std::env::temp_dir().join(format!("oxid-theme-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(DIR)).unwrap();
        std::fs::write(dir.join(DIR).join("subscription.canceled.html"), "<b style=\"color:{color}\">{plan}</b>{store}{nope}").unwrap();
        std::env::set_var("STOREFRONT_PATH", &dir);
        let out = render(&branding, &tpl("<i>{store}</i>"), "S").unwrap();
        assert_eq!(out, "<b style=\"color:#112233\">&lt;i&gt;{store}&lt;/i&gt;</b>Shop{nope}");
        std::env::remove_var("STOREFRONT_PATH");
        let _ = std::fs::remove_dir_all(dir);
    }
}
