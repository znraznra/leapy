// SPDX-License-Identifier: MIT
//! The player's small windows: a typed answer, the playlist chooser,
//! Properties and the tag editor, and the statistics. Each one opens at a set
//! size and can't be resized. It has a title bar to move it by and a close
//! button, and nothing else, so the page under the player's bar never moves.

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Popup {
    /// A path, address, name or time typed in (`App::ask`).
    Ask,
    /// Which playlist the waiting songs go into (`App::adding`).
    Add,
    /// Properties or the tag editor (`App::panel`).
    Info,
    Stats,
}

impl Popup {
    pub(crate) const ALL: [Popup; 4] = [Popup::Ask, Popup::Add, Popup::Info, Popup::Stats];

    /// The window's one size.
    pub(crate) fn size(self) -> Size {
        match self {
            Popup::Ask => Size::new(480.0, 190.0),
            Popup::Add => Size::new(380.0, 420.0),
            Popup::Info => Size::new(680.0, 600.0),
            Popup::Stats => info::STATS_WINDOW_SIZE,
        }
    }

    pub(crate) fn index(self) -> usize {
        self as usize
    }
}

/// A window of its own: the title bar to move it by and close it, then `body`.
/// The app icon for the taskbar, as the main window has it.
fn app_icon() -> Option<cosmic::iced::window::Icon> {
    cosmic::iced::window::icon::from_rgba(include_bytes!("../windows/app/rabbit-256.rgba").to_vec(), 256, 256).ok()
}

pub(crate) fn frame<'a>(popup: Popup, title: String, close: Message, body: Element<'a, Message>) -> Element<'a, Message> {
    let name = container(text::body(title.clone()).size(13).font(cosmic::font::semibold())).padding([0, 0, 0, 10]).width(Length::Fill).height(Length::Fill).align_y(Alignment::Center);
    let drag = widget::mouse_area(name).on_press(Message::PopupDrag(popup));
    let shut = button::custom(container(crate::icons::icon("lapin-window-close", 16)).center(Length::Fill))
        .width(Length::Fixed(32.0))
        .height(Length::Fixed(28.0))
        .padding(0)
        .name("Close")
        .on_press(close)
        .class(palette::close_button());
    let bar = container(row::with_capacity(2).spacing(8).padding([0, 6]).align_y(Alignment::Center).push(drag).push(shut))
        .width(Length::Fill)
        .height(Length::Fixed(40.0))
        .align_y(Alignment::Center)
        .class(palette::panel());
    let bar = lapin_ux_ui::a11y::group("Title bar", column::with_capacity(2).push(bar).push(palette::line()));
    let page = column::with_capacity(2).push(bar).push(container(body).width(Length::Fill).height(Length::Fill));
    container(lapin_ux_ui::a11y::group(title, page)).class(palette::menu(0.0)).width(Length::Fill).height(Length::Fill).into()
}

/// The typed answer's field, so it can take the keyboard when its window opens.
pub(crate) fn ask_input_id() -> cosmic::widget::Id {
    cosmic::widget::Id::new("ask-input")
}

impl App {
    /// The title each window should have now, or `None` when it should be closed.
    pub(crate) fn popup_wanted(&self, popup: Popup) -> Option<String> {
        match popup {
            Popup::Ask => self.ask.as_ref().map(|(kind, _)| kind.title().to_string()),
            // naming a new playlist takes over from the chooser
            Popup::Add => self.adding.as_ref().filter(|_| self.ask.is_none()).map(|_| "Add to playlist".to_string()),
            Popup::Info => self.info_title(),
            // over the picture while it is on screen, in a window otherwise
            Popup::Stats => (self.show_stats && !self.picture_on_screen()).then(|| "Statistics".to_string()),
        }
    }

    /// Opens, renames or closes each window to match what is wanted.
    pub(crate) fn sync_popups(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();
        for popup in Popup::ALL {
            let wanted = self.popup_wanted(popup);
            let slot = &mut self.popups[popup.index()];
            match (wanted, slot.as_mut()) {
                (Some(title), None) => {
                    let size = popup.size();
                    let (id, open) = cosmic::iced::window::open(cosmic::iced::window::Settings {
                        size,
                        min_size: Some(size),
                        max_size: Some(size),
                        // Windows gives a window its rounded corners and soft shadow only while it
                        // can be resized. The size is still fixed by the minimum and maximum.
                        resizable: true,
                        minimizable: false,
                        // it draws its own title bar, as the player does
                        decorations: false,
                        icon: app_icon(),
                        #[cfg(unix)]
                        platform_specific: cosmic::iced::window::settings::PlatformSpecific { application_id: APP_ID.into(), ..Default::default() },
                        // the same soft shadow and rounded corners as the main window
                        #[cfg(windows)]
                        platform_specific: cosmic::iced::window::settings::PlatformSpecific {
                            undecorated_shadow: true,
                            corner_preference: cosmic::iced::window::settings::platform::CornerPreference::Round,
                            ..Default::default()
                        },
                        ..Default::default()
                    });
                    *slot = Some((id, title.clone()));
                    tasks.push(open.discard());
                    tasks.push(self.set_window_title(title, id));
                    if popup == Popup::Ask {
                        tasks.push(cosmic::widget::text_input::focus(ask_input_id()));
                    }
                }
                (Some(title), Some((id, shown))) if *shown != title => {
                    *shown = title.clone();
                    let id = *id;
                    tasks.push(self.set_window_title(title, id));
                    if popup == Popup::Ask {
                        tasks.push(cosmic::widget::text_input::focus(ask_input_id()));
                    }
                }
                (None, Some((id, _))) => {
                    let id = *id;
                    *slot = None;
                    tasks.push(cosmic::iced::window::close(id));
                }
                _ => {}
            }
        }
        Task::batch(tasks)
    }

    /// The window `id` is, if it is one of these.
    pub(crate) fn popup_of(&self, id: cosmic::iced::window::Id) -> Option<Popup> {
        Popup::ALL.into_iter().find(|p| self.popups[p.index()].as_ref().is_some_and(|(open, _)| *open == id))
    }

    /// Lets go of what the window was for, as its close button does.
    pub(crate) fn dismiss_popup(&mut self, popup: Popup) -> Task<Message> {
        self.handle(Self::close_message(popup))
    }

    fn close_message(popup: Popup) -> Message {
        match popup {
            Popup::Ask => Message::AskCancel,
            Popup::Add => Message::CancelAdd,
            Popup::Info => Message::Info(info::Msg::Close),
            Popup::Stats => Message::Info(info::Msg::HideStats),
        }
    }

    pub(crate) fn popup_view(&self, popup: Popup) -> Element<'_, Message> {
        let title = self.popups[popup.index()].as_ref().map(|(_, t)| t.clone()).unwrap_or_default();
        let body = match popup {
            Popup::Ask => self.ask_body(),
            Popup::Add => self.add_body(),
            Popup::Info => self.info_body(),
            Popup::Stats => self.stats_body(),
        };
        frame(popup, title, Self::close_message(popup), body)
    }

    fn ask_body(&self) -> Element<'_, Message> {
        let Some((kind, value)) = &self.ask else { return widget::Space::new().into() };
        let input = text_input::text_input("", value).id(ask_input_id()).on_input(Message::AskInput).on_submit(|_| Message::AskSubmit).width(Length::Fill);
        // nothing typed yet: OK waits, and Enter leaves the field as it is
        let answered = !value.trim().is_empty();
        let buttons = row::with_capacity(3)
            .spacing(8)
            .push(widget::Space::new().width(Length::Fill))
            .push(crate::palette::plain("Cancel").on_press(Message::AskCancel))
            .push(crate::palette::primary("OK").on_press_maybe(answered.then_some(Message::AskSubmit)));
        column::with_capacity(4)
            .spacing(10)
            .padding([14, 16])
            .push(text::body(kind.label()))
            .push(input)
            .push(widget::Space::new().height(Length::Fill))
            .push(buttons)
            .into()
    }

    fn add_body(&self) -> Element<'_, Message> {
        let Some(songs) = &self.adding else { return widget::Space::new().into() };
        let mut lists = column::with_capacity(self.playlists.lists.len().max(1)).spacing(4).padding(4);
        if self.playlists.lists.is_empty() {
            lists = lists.push(container(palette::caption("There are no playlists yet.")).padding([8, 10]));
        }
        for p in &self.playlists.lists {
            let name = text::body(p.name.clone()).width(Length::Fill).ellipsize(pages::ONE_LINE);
            let count = palette::caption(pages::plural(p.songs.len(), "song"));
            let line = row::with_capacity(2).spacing(8).align_y(Alignment::Center).push(name).push(count);
            let choice = button::custom(line).padding([8, 10]).width(Length::Fill).on_press(Message::AddTo(p.id)).class(palette::choice());
            lists = lists.push(choice);
        }
        let lists = container(scrollable(lists)).width(Length::Fill).height(Length::Fill).class(palette::boxed());
        let buttons = row::with_capacity(3)
            .spacing(8)
            .push(crate::palette::plain("New playlist...").on_press(Message::AddToNew))
            .push(widget::Space::new().width(Length::Fill))
            .push(crate::palette::plain("Cancel").on_press(Message::CancelAdd));
        column::with_capacity(3)
            .spacing(10)
            .padding([14, 16])
            .push(text::body(format!("Add {} to:", pages::plural(songs.len(), "song"))))
            .push(lists)
            .push(buttons)
            .into()
    }
}
