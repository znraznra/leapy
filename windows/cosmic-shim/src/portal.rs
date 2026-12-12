// SPDX-License-Identifier: GPL-3.0-only
//! Linux: the system's colour scheme and interface font, read from the desktop
//! portal (`org.freedesktop.portal.Settings`, `org.freedesktop.appearance`
//! `color-scheme`, and the interface font key). Everything here only reads;
//! nothing writes a desktop setting.

use futures::StreamExt;
use zbus::zvariant::OwnedValue;

const SERVICE: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";
const INTERFACE: &str = "org.freedesktop.portal.Settings";

/// The portal's answers come wrapped in one or two variants.
fn unwrap_value(value: OwnedValue) -> OwnedValue {
    use zbus::zvariant::Value;
    match &*value {
        Value::Value(inner) => inner.try_to_owned().map(unwrap_value).unwrap_or(value),
        _ => value,
    }
}

/// `color-scheme`: 1 is dark, 2 is light, 0 means no preference.
fn dark_from(value: OwnedValue) -> Option<bool> {
    match u32::try_from(unwrap_value(value)).ok()? {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    }
}

async fn proxy() -> zbus::Result<zbus::Proxy<'static>> {
    let bus = zbus::Connection::session().await?;
    zbus::Proxy::new(&bus, SERVICE, PATH, INTERFACE).await
}

/// COSMIC keeps its choice in a file as well; read as a start before the portal
/// answers, and when there is no portal.
pub fn dark_from_files() -> Option<bool> {
    let home = std::env::var_os("XDG_CONFIG_HOME").map(std::path::PathBuf::from).filter(|p| p.is_absolute()).or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))?;
    let text = std::fs::read_to_string(home.join("cosmic/com.system76.CosmicTheme.Mode/v1/is_dark")).ok()?;
    text.trim().parse().ok()
}

/// The colour scheme now: `Some(true)` for dark.
pub async fn dark_now() -> Option<bool> {
    let proxy = proxy().await.ok()?;
    let value: OwnedValue = proxy.call("Read", &("org.freedesktop.appearance", "color-scheme")).await.ok()?;
    dark_from(value)
}

/// The interface font's family, without its size ("Open Sans 10.5" is "Open Sans").
pub async fn font_now() -> Option<String> {
    let proxy = proxy().await.ok()?;
    let value: OwnedValue = proxy.call("Read", &("org.gnome.desktop.interface", "font-name")).await.ok()?;
    let text = String::try_from(unwrap_value(value)).ok()?;
    let family = text.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ' ').trim();
    (!family.is_empty()).then(|| family.to_string())
}

/// Every change of the colour scheme, after the present one.
pub async fn dark_changes() -> Option<impl futures::Stream<Item = bool>> {
    let proxy = proxy().await.ok()?;
    let signals = proxy.receive_signal("SettingChanged").await.ok()?;
    Some(signals.filter_map(|message| async move {
        let (namespace, key, value): (String, String, OwnedValue) = message.body().deserialize().ok()?;
        (namespace == "org.freedesktop.appearance" && key == "color-scheme").then(|| dark_from(value)).flatten()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scheme_and_font_are_read_when_a_portal_answers() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        // only the shape is checked: no portal (a build machine) answers nothing
        let (dark, font) = rt.block_on(async { (dark_now().await, font_now().await) });
        eprintln!("dark: {dark:?}, font: {font:?}");
        assert!(font.is_none_or(|f| !f.is_empty() && !f.ends_with(|c: char| c.is_ascii_digit())));
    }
}
