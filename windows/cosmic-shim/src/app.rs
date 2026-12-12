// SPDX-License-Identifier: GPL-3.0-only
//! The application shell: libcosmic's `Application` trait as the player uses
//! it, run as an iced daemon so that the player's popup windows work.

use crate::theme::{self, Theme};
use crate::{Action, Element};
use crate::iced::{Limits, Size, Subscription, window};

/// What an application's tasks produce.
pub type Task<M> = iced::Task<Action<M>>;

/// The window settings the application opens with.
#[derive(Debug, Clone)]
pub struct Settings {
    size: Size,
    size_limits: Limits,
}

impl Default for Settings {
    fn default() -> Self {
        Self { size: Size::new(1100.0, 700.0), size_limits: Limits::NONE }
    }
}

impl Settings {
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn size_limits(mut self, limits: Limits) -> Self {
        self.size_limits = limits;
        self
    }
}

/// The window's state that the application reads and sets, as libcosmic's
/// `Core` exposes it.
#[derive(Debug, Clone, Default)]
pub struct Core {
    pub window: WindowState,
    main_window: Option<window::Id>,
}

/// Options that decide how the main window draws its frame.
#[derive(Debug, Clone, Default)]
pub struct WindowState {
    /// Whether the desktop header bar is drawn (the player draws its own).
    pub show_headerbar: bool,
    /// Padding that the desktop adds around the content, in pixels.
    pub border_padding: Option<u16>,
    /// Whether the window's content is drawn inside a background container.
    pub content_container: bool,
}

impl Core {
    /// The main window, once it is open.
    pub fn main_window_id(&self) -> Option<window::Id> {
        self.main_window
    }

    pub(crate) fn set_main_window_id(&mut self, id: window::Id) {
        self.main_window = Some(id);
    }

    fn target(&self, id: Option<window::Id>) -> Option<window::Id> {
        id.or(self.main_window)
    }

    /// Starts a drag of the window, as from a title bar.
    pub fn drag<T>(&self, id: Option<window::Id>) -> Task<T> {
        match self.target(id) {
            Some(id) => iced::window::drag::<Action<T>>(id),
            None => iced::Task::none(),
        }
    }

    pub fn minimize<T>(&self, id: Option<window::Id>) -> Task<T> {
        match self.target(id) {
            Some(id) => iced::window::minimize::<Action<T>>(id, true),
            None => iced::Task::none(),
        }
    }

    pub fn toggle_maximize<T>(&self, id: Option<window::Id>) -> Task<T> {
        match self.target(id) {
            Some(id) => iced::window::toggle_maximize::<Action<T>>(id),
            None => iced::Task::none(),
        }
    }
}

/// The application's own methods, as libcosmic's `Application` trait has them
/// for the player.
pub trait Application: Sized + 'static {
    /// The executor the application's tasks run on. Upstream iced's default.
    type Executor: iced::Executor;
    type Flags: Clone + 'static;
    type Message: Clone + std::fmt::Debug + Send + 'static;

    const APP_ID: &'static str;

    fn core(&self) -> &Core;
    fn core_mut(&mut self) -> &mut Core;

    fn init(core: Core, flags: Self::Flags) -> (Self, Task<Self::Message>);

    /// Called when the main window is closing, after the last chance to act.
    fn on_app_exit(&mut self) -> Option<Self::Message> {
        None
    }

    /// Called when any window asks to close. `Some` means the application
    /// deals with it through its own message; `None` closes the window.
    fn on_close_requested(&self, _id: window::Id) -> Option<Self::Message> {
        None
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::none()
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message>;

    fn view(&self) -> Element<'_, Self::Message>;

    /// The view of any window other than the main one.
    fn view_window(&self, _id: window::Id) -> Element<'_, Self::Message> {
        self.view()
    }

    /// The look of the application's background and default text, or `None`
    /// for the theme's own.
    fn style(&self) -> Option<crate::iced::theme::Style> {
        None
    }

    /// Handles a second launch forwarded to this running copy. The Windows port
    /// does not forward launches, so this is never called there; it exists so the
    /// player's code compiles on both platforms.
    fn dbus_activation(&mut self, msg: crate::dbus_activation::Message) -> Task<Self::Message> {
        let _ = msg;
        Task::none()
    }
}

/// Helpers with default behaviour that the player's code calls on its own
/// type.
pub trait ApplicationExt: Application {
    fn set_window_title(&mut self, _title: String, _id: window::Id) -> Task<Self::Message> {
        // Windows titles come from the daemon's title function.
        iced::Task::none()
    }
}

impl<A: Application> ApplicationExt for A {}

/// Message type of the daemon: the application's own, plus what the shell
/// handles itself.
#[derive(Clone)]
pub(crate) enum Message<M> {
    App(M),
    MainOpened(window::Id),
    CloseRequested(window::Id),
    ThemeChanged(iced::theme::Mode),
}

impl<M: std::fmt::Debug> std::fmt::Debug for Message<M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Message::App(m) => write!(f, "App({m:?})"),
            Message::MainOpened(id) => write!(f, "MainOpened({id:?})"),
            Message::CloseRequested(id) => write!(f, "CloseRequested({id:?})"),
            Message::ThemeChanged(mode) => write!(f, "ThemeChanged({mode:?})"),
        }
    }
}

/// The running state: the application, and the shell's own bookkeeping.
pub(crate) struct Shell<A> {
    app: A,
}

fn map_task<M: Send + 'static>(task: Task<M>) -> iced::Task<Message<M>> {
    task.map(|Action::App(m)| Message::App(m))
}

fn update<A: Application>(shell: &mut Shell<A>, message: Message<A::Message>) -> iced::Task<Message<A::Message>> {
    match message {
        Message::App(m) => map_task(shell.app.update(m)),
        Message::MainOpened(id) => {
            shell.app.core_mut().set_main_window_id(id);
            iced::Task::none()
        }
        Message::CloseRequested(id) => {
            if let Some(m) = shell.app.on_close_requested(id) {
                return update(shell, Message::App(m));
            }
            if shell.app.core().main_window_id() == Some(id) {
                // The main window is closing: the application shuts down its
                // engines first, then the program exits.
                if let Some(m) = shell.app.on_app_exit() {
                    let _ = update(shell, Message::App(m));
                }
                return iced::exit();
            }
            window::close(id)
        }
        Message::ThemeChanged(mode) => {
            // no stated mode leaves the one already known (on Linux, the portal's)
            match mode {
                iced::theme::Mode::Light => theme::set_dark(false),
                iced::theme::Mode::Dark => theme::set_dark(true),
                iced::theme::Mode::None => {}
            }
            iced::Task::none()
        }
    }
}

fn view<A: Application>(shell: &Shell<A>, id: window::Id) -> Element<'_, Message<A::Message>> {
    if shell.app.core().main_window_id().is_none() || shell.app.core().main_window_id() == Some(id) {
        shell.app.view().map(Message::App)
    } else {
        shell.app.view_window(id).map(Message::App)
    }
}

/// The app icon, 256 by 256 pixels of RGBA.
const APP_ICON: &[u8] = include_bytes!("../../app/rabbit-256.rgba");

#[cfg(windows)]
fn platform_settings() -> ::iced_core::window::settings::PlatformSpecific {
    ::iced_core::window::settings::PlatformSpecific {
        undecorated_shadow: true,
        corner_preference: ::iced_core::window::settings::platform::CornerPreference::Round,
        ..Default::default()
    }
}

/// The app ID the desktop entry's `StartupWMClass` matches, so the taskbar shows
/// the player's icon.
#[cfg(unix)]
fn platform_settings() -> ::iced_core::window::settings::PlatformSpecific {
    ::iced_core::window::settings::PlatformSpecific { application_id: "dev.lapinux.Leapy".to_string(), ..Default::default() }
}

/// Runs the application until its last window closes or it exits.
pub fn run<A: Application>(settings: Settings, flags: A::Flags) -> iced::Result {
    // the file COSMIC keeps its choice in is there at once; the portal confirms
    #[cfg(unix)]
    if let Some(dark) = crate::portal::dark_from_files() {
        theme::set_dark(dark);
    }
    let boot = move || {
        let (mut app, task) = A::init(Core::default(), flags.clone());
        let window = window::Settings {
            size: settings.size,
            min_size: Some(settings.size_limits.min()),
            exit_on_close_request: false,
            // the app icon: the taskbar shows it for the window
            icon: ::iced_core::window::icon::from_rgba(APP_ICON.to_vec(), 256, 256).ok(),
            // The player draws its own header with window controls and drag, as on Linux.
            decorations: false,
            // Without the Windows frame, keep a soft shadow and rounded corners so the
            // window stands apart from what is behind it.
            platform_specific: platform_settings(),
            ..window::Settings::default()
        };
        let (id, open) = window::open(window);
        app.core_mut().set_main_window_id(id);
        let shell = Shell { app };
        // the system's mode at start: the change subscription only reports changes
        let mode = if cfg!(windows) { iced::system::theme().map(Message::ThemeChanged) } else { iced::Task::none() };
        let start = iced::Task::batch([open.map(Message::MainOpened), map_task(task), mode]);
        (shell, start)
    };

    iced::daemon(boot, update::<A>, view::<A>)
        .title(|_: &Shell<A>, _: window::Id| "Leapy".to_string())
        .subscription(|shell: &Shell<A>| {
            Subscription::batch([
                shell.app.subscription().map(Message::App),
                window::close_requests().map(Message::CloseRequested),
                iced::system::theme_changes().map(Message::ThemeChanged),
                system_theme().map(Message::ThemeChanged),
            ])
        })
        .theme(|_: &Shell<A>, _: window::Id| Some(Theme::current()))
        .style(|shell: &Shell<A>, theme: &Theme| match shell.app.style() {
            Some(style) => iced::theme::Style { background_color: style.background_color, text_color: style.text_color },
            None => iced::theme::Base::base(theme),
        })
        .run()
}

/// Linux: the desktop portal's colour scheme, now and whenever it changes.
#[cfg(unix)]
fn system_theme() -> Subscription<iced::theme::Mode> {
    use iced::futures::{SinkExt, StreamExt};
    Subscription::run(|| {
        iced::stream::channel(4, |mut out: iced::futures::channel::mpsc::Sender<iced::theme::Mode>| async move {
            let mode = |dark: bool| if dark { iced::theme::Mode::Dark } else { iced::theme::Mode::Light };
            if let Some(dark) = crate::portal::dark_now().await {
                let _ = out.send(mode(dark)).await;
            }
            if let Some(mut changes) = crate::portal::dark_changes().await.map(Box::pin) {
                while let Some(dark) = changes.next().await {
                    let _ = out.send(mode(dark)).await;
                }
            }
            std::future::pending::<()>().await;
        })
    })
}

#[cfg(not(unix))]
fn system_theme() -> Subscription<iced::theme::Mode> {
    Subscription::none()
}

/// What a launch carries to a running copy, as libcosmic's `CosmicFlags` has it.
pub trait CosmicFlags {
    type SubCommand: ToString + std::fmt::Debug + Clone + Send + 'static;
    type Args: Into<Vec<String>> + std::fmt::Debug + Clone + Send + 'static;

    fn action(&self) -> Option<&Self::SubCommand> {
        None
    }

    fn args(&self) -> Vec<&str> {
        Vec::new()
    }
}

/// Runs the application as `run` does. libcosmic hands a second launch to the
/// running copy; this port has no such hand-off, so a second copy runs on its own.
pub fn run_single_instance<A>(settings: Settings, flags: A::Flags) -> iced::Result
where
    A: Application,
    A::Flags: CosmicFlags,
    A::Message: Clone + std::fmt::Debug + Send + 'static,
{
    run::<A>(settings, flags)
}
