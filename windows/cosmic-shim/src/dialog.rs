// SPDX-License-Identifier: GPL-3.0-only
//! File dialogs, as libcosmic's `file_chooser` offers them, through `rfd`: the
//! native dialogs on Windows and the desktop portal on Linux. The answers are
//! file addresses.

pub mod file_chooser {
    use std::fmt;

    /// The file types a dialog offers: a name and the extensions it matches.
    #[derive(Debug, Clone, Default)]
    pub struct FileFilter {
        name: String,
        extensions: Vec<String>,
    }

    impl FileFilter {
        pub fn new(name: impl Into<String>) -> Self {
            Self { name: name.into(), extensions: Vec::new() }
        }

        /// A bare extension, such as `mp3`, matched in either case.
        pub fn extension(mut self, ext: impl Into<String>) -> Self {
            self.extensions.push(ext.into());
            self
        }
    }

    /// Why a dialog gave no file.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Error {
        /// The person closed the dialog without choosing.
        Cancelled,
        /// The dialog could not be shown, or its answer could not be used.
        Failed(String),
    }

    impl fmt::Display for Error {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Error::Cancelled => write!(f, "cancelled"),
                Error::Failed(why) => write!(f, "{why}"),
            }
        }
    }

    impl std::error::Error for Error {}

    /// The desktop portal matches its globs exactly, so every letter is given in
    /// both cases (`mp3` becomes `[mM][pP]3`); the native dialogs on Windows
    /// already ignore case.
    fn portable(ext: &str) -> String {
        if cfg!(windows) {
            return ext.to_string();
        }
        ext.chars().map(|c| if c.is_ascii_alphabetic() { format!("[{}{}]", c.to_ascii_lowercase(), c.to_ascii_uppercase()) } else { c.to_string() }).collect()
    }

    fn with_filters(
        mut dialog: rfd::AsyncFileDialog,
        filters: &[FileFilter],
    ) -> rfd::AsyncFileDialog {
        for filter in filters {
            dialog = dialog.add_filter(&filter.name, &filter.extensions.iter().map(|e| portable(e)).collect::<Vec<_>>());
        }
        dialog
    }

    fn url_of(path: &std::path::Path) -> Result<url::Url, Error> {
        url::Url::from_file_path(path).map_err(|()| Error::Failed("the chosen file has no address".into()))
    }

    pub mod open {
        use super::{Error, FileFilter, url_of, with_filters};

        /// An open dialog: a file or a folder.
        #[derive(Debug, Clone, Default)]
        pub struct Dialog {
            title: Option<String>,
            filters: Vec<FileFilter>,
        }

        impl Dialog {
            pub fn new() -> Self {
                Self::default()
            }

            pub fn title(mut self, title: impl Into<String>) -> Self {
                self.title = Some(title.into());
                self
            }

            pub fn filter(mut self, filter: FileFilter) -> Self {
                self.filters.push(filter);
                self
            }

            fn native(&self) -> rfd::AsyncFileDialog {
                let mut dialog = rfd::AsyncFileDialog::new();
                if let Some(title) = &self.title {
                    dialog = dialog.set_title(title);
                }
                with_filters(dialog, &self.filters)
            }

            pub async fn open_file(self) -> Result<Response, Error> {
                let chosen = self.native().pick_file().await.ok_or(Error::Cancelled)?;
                Ok(Response { url: url_of(chosen.path())? })
            }

            pub async fn open_folder(self) -> Result<Response, Error> {
                let chosen = self.native().pick_folder().await.ok_or(Error::Cancelled)?;
                Ok(Response { url: url_of(chosen.path())? })
            }
        }

        /// The file or folder the person chose.
        #[derive(Debug, Clone)]
        pub struct Response {
            url: url::Url,
        }

        impl Response {
            pub fn url(&self) -> &url::Url {
                &self.url
            }
        }
    }

    pub mod save {
        use super::{Error, FileFilter, url_of, with_filters};

        /// A save dialog, with a suggested name.
        #[derive(Debug, Clone, Default)]
        pub struct Dialog {
            title: Option<String>,
            file_name: Option<String>,
            filters: Vec<FileFilter>,
        }

        impl Dialog {
            pub fn new() -> Self {
                Self::default()
            }

            pub fn title(mut self, title: impl Into<String>) -> Self {
                self.title = Some(title.into());
                self
            }

            pub fn file_name(mut self, name: impl Into<String>) -> Self {
                self.file_name = Some(name.into());
                self
            }

            pub fn filter(mut self, filter: FileFilter) -> Self {
                self.filters.push(filter);
                self
            }

            pub async fn save_file(self) -> Result<Response, Error> {
                let mut dialog = rfd::AsyncFileDialog::new();
                if let Some(title) = &self.title {
                    dialog = dialog.set_title(title);
                }
                if let Some(name) = &self.file_name {
                    dialog = dialog.set_file_name(name);
                }
                let chosen = with_filters(dialog, &self.filters).save_file().await.ok_or(Error::Cancelled)?;
                Ok(Response { url: Some(url_of(chosen.path())?) })
            }
        }

        /// The file the person chose to save to.
        #[derive(Debug, Clone)]
        pub struct Response {
            url: Option<url::Url>,
        }

        impl Response {
            pub fn url(&self) -> Option<&url::Url> {
                self.url.as_ref()
            }
        }
    }
}
