// SPDX-License-Identifier: GPL-3.0-only
//! Desktop settings that libcosmic reads from its configuration. There is no
//! such store in this port. On Linux the desktop portal is read; elsewhere the
//! defaults are used.

/// The interface font, as libcosmic's configuration gives it.
pub struct InterfaceFont {
    /// The family's name.
    pub family: String,
}

/// The interface font by name: Windows' own interface font there, and the
/// fontconfig alias for the default sans-serif elsewhere.
pub fn interface_font() -> InterfaceFont {
    #[cfg(unix)]
    {
        // asked of the desktop portal once; "sans-serif" when it does not answer
        static FONT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        let family = FONT.get_or_init(|| {
            std::thread::spawn(|| tokio::runtime::Builder::new_current_thread().enable_all().build().ok().and_then(|rt| rt.block_on(crate::portal::font_now())))
                .join()
                .ok()
                .flatten()
                .unwrap_or_else(|| "sans-serif".to_owned())
        });
        InterfaceFont { family: family.clone() }
    }
    #[cfg(windows)]
    InterfaceFont { family: "Segoe UI".to_owned() }
}
