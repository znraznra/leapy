// SPDX-License-Identifier: GPL-3.0-only
//! The application theme. Widgets take their look from a class (`theme::Button`,
//! `theme::Container`, ...) as the player's code builds them; each class is
//! mapped here onto the style of the matching upstream iced widget.

use std::sync::atomic::{AtomicBool, Ordering};

use iced::{Background, Border, Color, Shadow, Vector, border::Radius, widget::button::Status};

use crate::style::{AppStyle, ButtonStyle, ContainerStyle, TextInputAppearance};

static DARK: AtomicBool = AtomicBool::new(true);

/// Whether the system is in its dark mode, as last reported.
pub fn is_dark() -> bool {
    DARK.load(Ordering::Relaxed)
}

pub(crate) fn set_dark(dark: bool) {
    DARK.store(dark, Ordering::Relaxed);
}

/// The theme in force now.
pub fn active() -> Theme {
    Theme::current()
}

/// The application's theme. Colours follow the system's light or dark mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    dark: bool,
}

impl Default for Theme {
    fn default() -> Self {
        Self::current()
    }
}

impl Theme {
    pub(crate) fn current() -> Self {
        Self { dark: is_dark() }
    }

    /// The theme's colours, as libcosmic names them.
    pub fn cosmic(&self) -> Cosmic {
        Cosmic { dark: self.dark }
    }

    /// The window's ground colour.
    fn ground(&self) -> Color {
        if self.dark { rgb(0x1b1b1f) } else { rgb(0xf3f3f6) }
    }

    /// The text colour on the ground.
    fn ink(&self) -> Color {
        if self.dark { rgb(0xf2f2f5) } else { rgb(0x1a1a1f) }
    }

    /// A raised surface, such as a card or a field.
    fn card(&self) -> Color {
        if self.dark { rgb(0x2c2c31) } else { rgb(0xffffff) }
    }

    /// The hairline border colour.
    fn line(&self) -> Color {
        if self.dark { rgb(0x3a3a40) } else { rgb(0xdcdce2) }
    }

    /// The hover fill.
    fn hover(&self) -> Color {
        if self.dark { rgb(0x34343b) } else { rgb(0xe8e8ee) }
    }

    /// Secondary text.
    fn dim(&self) -> Color {
        if self.dark { rgb(0x9a9aa3) } else { rgb(0x6b6b75) }
    }

    fn accent(&self) -> Color {
        if self.dark { rgb(0x4cc2ff) } else { rgb(0x0067c0) }
    }

    fn on_accent(&self) -> Color {
        if self.dark { rgb(0x101014) } else { Color::WHITE }
    }
}

const fn rgb(hex: u32) -> Color {
    Color::from_rgb8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// The colours that libcosmic's `cosmic()` accessor gives.
#[derive(Debug, Clone, Copy)]
pub struct Cosmic {
    dark: bool,
}

impl Cosmic {
    pub fn accent_color(&self) -> Color {
        Theme { dark: self.dark }.accent()
    }

    pub fn on_accent_color(&self) -> Color {
        Theme { dark: self.dark }.on_accent()
    }

    pub fn on_bg_color(&self) -> Color {
        Theme { dark: self.dark }.ink()
    }

    pub fn bg_color(&self) -> Color {
        Theme { dark: self.dark }.ground()
    }
}

impl iced::theme::Base for Theme {
    fn default(preference: iced::theme::Mode) -> Self {
        Self { dark: preference != iced::theme::Mode::Light }
    }

    fn mode(&self) -> iced::theme::Mode {
        if self.dark { iced::theme::Mode::Dark } else { iced::theme::Mode::Light }
    }

    fn base(&self) -> iced::theme::Style {
        iced::theme::Style { background_color: self.ground(), text_color: self.ink() }
    }

    fn palette(&self) -> Option<iced::theme::Palette> {
        None
    }

    fn name(&self) -> &str {
        if self.dark { "Lapin dark" } else { "Lapin light" }
    }
}

// ---- containers --------------------------------------------------------------

/// A container's class: its default (clear) look, or one the player built.
pub enum Container<'a> {
    Default,
    Custom(Box<dyn Fn(&Theme) -> ContainerStyle + 'a>),
}

impl<'a> Container<'a> {
    /// A look built from the theme.
    pub fn custom(look: impl Fn(&Theme) -> ContainerStyle + 'a) -> Self {
        Container::Custom(Box::new(look))
    }
}

impl Default for Container<'_> {
    fn default() -> Self {
        Container::Default
    }
}

impl iced::widget::container::Catalog for Theme {
    type Class<'a> = Container<'a>;

    fn default<'a>() -> Self::Class<'a> {
        Container::Default
    }

    fn style(&self, class: &Self::Class<'_>) -> iced::widget::container::Style {
        match class {
            Container::Default => iced::widget::container::Style::default(),
            Container::Custom(look) => look(self).to_iced(),
        }
    }
}

// ---- buttons -----------------------------------------------------------------

type ButtonLook = Box<dyn Fn(bool, &Theme) -> ButtonStyle>;
type ButtonDisabledLook = Box<dyn Fn(&Theme) -> ButtonStyle>;

/// A button's class.
pub enum Button {
    /// A card with a hairline border.
    Standard,
    /// The main action, filled with the accent.
    Suggested,
    /// A destructive action, filled with red.
    Destructive,
    /// Clear, with the text colour.
    Text,
    /// Clear, for an icon.
    Icon,
    /// A look the player built for each state.
    Custom {
        active: ButtonLook,
        disabled: ButtonDisabledLook,
        hovered: ButtonLook,
        pressed: ButtonLook,
    },
}

fn faded(mut style: ButtonStyle) -> ButtonStyle {
    if let Some(Background::Color(c)) = style.background.as_mut() {
        c.a *= 0.4;
    }
    style.text_color = style.text_color.map(|c| Color { a: c.a * 0.4, ..c });
    style.icon_color = style.icon_color.map(|c| Color { a: c.a * 0.4, ..c });
    style
}

impl Button {
    fn look(&self, theme: &Theme, status: Status) -> ButtonStyle {
        let radius = Radius::from(4.0);
        match self {
            Button::Standard => {
                let background = match status {
                    Status::Hovered => theme.hover(),
                    Status::Pressed => theme.line(),
                    _ => theme.card(),
                };
                ButtonStyle {
                    background: Some(Background::Color(background)),
                    text_color: Some(theme.ink()),
                    border_radius: radius,
                    border_width: 1.0,
                    border_color: theme.line(),
                    ..Default::default()
                }
            }
            Button::Suggested => ButtonStyle {
                background: Some(Background::Color(if matches!(status, Status::Hovered) { mix(theme.accent(), theme.on_accent(), 0.12) } else { theme.accent() })),
                text_color: Some(theme.on_accent()),
                border_radius: radius,
                ..Default::default()
            },
            Button::Destructive => ButtonStyle {
                background: Some(Background::Color(Color::from_rgb8(0xc4, 0x2b, 0x1c))),
                text_color: Some(Color::WHITE),
                border_radius: radius,
                ..Default::default()
            },
            Button::Text | Button::Icon => ButtonStyle {
                background: if matches!(status, Status::Hovered) { Some(Background::Color(theme.hover())) } else { None },
                text_color: Some(theme.ink()),
                icon_color: Some(theme.ink()),
                border_radius: radius,
                ..Default::default()
            },
            Button::Custom { .. } => ButtonStyle::default(),
        }
    }
}

impl iced::widget::button::Catalog for Theme {
    type Class<'a> = Button;

    fn default<'a>() -> Self::Class<'a> {
        Button::Standard
    }

    fn style(&self, class: &Self::Class<'_>, status: Status) -> iced::widget::button::Style {
        let style = match class {
            Button::Custom { active, disabled, hovered, pressed } => match status {
                Status::Active => active(false, self),
                Status::Hovered => hovered(true, self),
                Status::Pressed => pressed(true, self),
                Status::Disabled => faded(disabled(self)),
            },
            other => {
                let style = other.look(self, status);
                if matches!(status, Status::Disabled) { faded(style) } else { style }
            }
        };
        style.to_iced(self.ink())
    }
}

fn mix(a: Color, b: Color, k: f32) -> Color {
    Color::from_rgb(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k)
}

// ---- text fields -------------------------------------------------------------

type FieldLook = Box<dyn Fn(&Theme) -> TextInputAppearance>;

/// A text field's class.
pub enum TextInput {
    Default,
    Custom {
        active: FieldLook,
        error: FieldLook,
        hovered: FieldLook,
        focused: FieldLook,
        disabled: FieldLook,
    },
}

impl iced::widget::text_input::Catalog for Theme {
    type Class<'a> = TextInput;

    fn default<'a>() -> Self::Class<'a> {
        TextInput::Default
    }

    fn style(&self, class: &Self::Class<'_>, status: iced::widget::text_input::Status) -> iced::widget::text_input::Style {
        use iced::widget::text_input::Status as S;
        match class {
            TextInput::Custom { active, error: _, hovered, focused, disabled } => match status {
                S::Active => active(self).to_iced(),
                S::Hovered => hovered(self).to_iced(),
                S::Focused { .. } => focused(self).to_iced(),
                S::Disabled => disabled(self).to_iced(),
            },
            TextInput::Default => {
                TextInputAppearance {
                    background: Background::Color(self.card()),
                    border_radius: Radius::from(6.0),
                    border_offset: None,
                    border_width: 1.0,
                    border_color: self.line(),
                    label_color: self.ink(),
                    placeholder_color: self.dim(),
                    selected_text_color: self.on_accent(),
                    icon_color: Some(self.dim()),
                    text_color: Some(self.ink()),
                    selected_fill: self.accent(),
                }
                .to_iced()
            }
        }
    }
}

// ---- text ----------------------------------------------------------------------

/// A text's class: its own colour, or the theme's default.
#[derive(Debug, Clone, Copy, Default)]
pub enum Text {
    #[default]
    Default,
    Color(Color),
}

impl Text {
    pub(crate) fn color(&self, theme: &Theme) -> Option<Color> {
        match self {
            Text::Default => Some(theme.ink()),
            Text::Color(c) => Some(*c),
        }
    }
}

// ---- icons -------------------------------------------------------------------

/// An icon's class: the theme's colour, or a look the player built.
pub enum Svg<'a> {
    Default,
    Custom(Box<dyn Fn(&Theme) -> iced::widget::svg::Style + 'a>),
}

impl<'a> Svg<'a> {
    pub fn custom(look: impl Fn(&Theme) -> iced::widget::svg::Style + 'a) -> Self {
        Svg::Custom(Box::new(look))
    }
}

impl Default for Svg<'_> {
    fn default() -> Self {
        Svg::Default
    }
}

impl iced::widget::svg::Catalog for Theme {
    type Class<'a> = Svg<'a>;

    fn default<'a>() -> Self::Class<'a> {
        Svg::Default
    }

    fn style(&self, class: &Self::Class<'_>, _status: iced::widget::svg::Status) -> iced::widget::svg::Style {
        match class {
            Svg::Default => iced::widget::svg::Style { color: Some(self.ink()) },
            Svg::Custom(look) => look(self),
        }
    }
}

// ---- sliders, toggles, menus, scrolling ---------------------------------------

/// A slider's class: the theme's look, or the one the player built.
pub enum Slider {
    Default,
    Custom {
        active: Box<dyn Fn(&Theme) -> iced::widget::slider::Style>,
        hovered: Box<dyn Fn(&Theme) -> iced::widget::slider::Style>,
        dragging: Box<dyn Fn(&Theme) -> iced::widget::slider::Style>,
    },
}

impl iced::widget::slider::Catalog for Theme {
    type Class<'a> = Slider;

    fn default<'a>() -> Self::Class<'a> {
        Slider::Default
    }

    fn style(&self, class: &Self::Class<'_>, status: iced::widget::slider::Status) -> iced::widget::slider::Style {
        use iced::widget::slider::Status as S;
        match class {
            Slider::Custom { active, hovered, dragging } => match status {
                S::Active => active(self),
                S::Hovered => hovered(self),
                S::Dragged => dragging(self),
            },
            Slider::Default => {
                let fill = Background::Color(self.accent());
                let rail = Background::Color(self.line());
                iced::widget::slider::Style {
                    rail: iced::widget::slider::Rail {
                        backgrounds: (fill, rail),
                        width: 4.0,
                        border: Border { radius: Radius::from(2.0), ..Default::default() },
                    },
                    handle: iced::widget::slider::Handle {
                        shape: iced::widget::slider::HandleShape::Circle { radius: 7.0 },
                        background: Background::Color(self.ink()),
                        border_width: 0.0,
                        border_color: Color::TRANSPARENT,
                    },
                }
            }
        }
    }
}

/// A toggle's class. Its look is the theme's.
#[derive(Debug, Clone, Copy, Default)]
pub enum Toggler {
    #[default]
    Default,
}

impl iced::widget::toggler::Catalog for Theme {
    type Class<'a> = Toggler;

    fn default<'a>() -> Self::Class<'a> {
        Toggler::Default
    }

    fn style(&self, class: &Self::Class<'_>, status: iced::widget::toggler::Status) -> iced::widget::toggler::Style {
        let _ = class;
        let on = matches!(status, iced::widget::toggler::Status::Active { is_toggled: true } | iced::widget::toggler::Status::Hovered { is_toggled: true });
        iced::widget::toggler::Style {
            background: Background::Color(if on { self.accent() } else { self.line() }),
            background_border_width: 0.0,
            background_border_color: Color::TRANSPARENT,
            foreground: Background::Color(if on { self.on_accent() } else { self.ink() }),
            foreground_border_width: 0.0,
            foreground_border_color: Color::TRANSPARENT,
            text_color: Some(self.ink()),
            border_radius: None,
            padding_ratio: 0.2,
        }
    }
}

/// Text's look is set per text, through `theme::Text`: the theme has none of its own.
impl iced::widget::text::Catalog for Theme {
    type Class<'a> = iced::widget::text::StyleFn<'a, Theme>;

    fn default<'a>() -> Self::Class<'a> {
        Box::new(|_theme| iced::widget::text::Style::default())
    }

    fn style(&self, class: &Self::Class<'_>) -> iced::widget::text::Style {
        class(self)
    }
}

/// A drop-down's class. Its look is the theme's.
#[derive(Debug, Clone, Copy, Default)]
pub enum PickList {
    #[default]
    Default,
}

impl iced::widget::pick_list::Catalog for Theme {
    type Class<'a> = PickList;

    fn default<'a>() -> <Self as iced::widget::pick_list::Catalog>::Class<'a> {
        PickList::Default
    }

    fn style(&self, _class: &<Self as iced::widget::pick_list::Catalog>::Class<'_>, status: iced::widget::pick_list::Status) -> iced::widget::pick_list::Style {
        let open = matches!(status, iced::widget::pick_list::Status::Opened { .. });
        let hover = matches!(status, iced::widget::pick_list::Status::Hovered);
        iced::widget::pick_list::Style {
            text_color: self.ink(),
            placeholder_color: self.dim(),
            handle_color: self.dim(),
            background: Background::Color(if open || hover { self.hover() } else { self.card() }),
            border: Border { radius: Radius::from(6.0), width: 1.0, color: self.line() },
        }
    }
}

/// A drop-down menu's class.
#[derive(Debug, Clone, Copy, Default)]
pub enum Menu {
    #[default]
    Default,
}

impl iced::overlay::menu::Catalog for Theme {
    type Class<'a> = Menu;

    fn default<'a>() -> <Self as iced::overlay::menu::Catalog>::Class<'a> {
        Menu::Default
    }

    fn style(&self, _class: &<Self as iced::overlay::menu::Catalog>::Class<'_>) -> iced::overlay::menu::Style {
        iced::overlay::menu::Style {
            background: Background::Color(self.card()),
            border: Border { radius: Radius::from(6.0), width: 1.0, color: self.line() },
            text_color: self.ink(),
            selected_text_color: self.on_accent(),
            selected_background: Background::Color(self.accent()),
            shadow: Shadow { color: Color::from_rgba(0.0, 0.0, 0.0, 0.3), offset: Vector::new(0.0, 6.0), blur_radius: 18.0 },
        }
    }
}

/// A scrollable's class. Its look is the theme's.
#[derive(Debug, Clone, Copy, Default)]
pub enum Scrollable {
    #[default]
    Default,
}

impl iced::widget::scrollable::Catalog for Theme {
    type Class<'a> = Scrollable;

    fn default<'a>() -> Self::Class<'a> {
        Scrollable::Default
    }

    fn style(&self, _class: &Self::Class<'_>, status: iced::widget::scrollable::Status) -> iced::widget::scrollable::Style {
        let _ = status;
        let rail = iced::widget::scrollable::Rail {
            background: None,
            border: Border { radius: Radius::from(4.0), ..Default::default() },
            scroller: iced::widget::scrollable::Scroller {
                background: Background::Color(Color { a: 0.45, ..self.dim() }),
                border: Border { radius: Radius::from(4.0), ..Default::default() },
            },
        };
        iced::widget::scrollable::Style {
            container: iced::widget::container::Style::default(),
            vertical_rail: rail,
            horizontal_rail: rail,
            gap: None,
            auto_scroll: iced::widget::scrollable::AutoScroll {
                background: Background::Color(self.card()),
                border: Border { radius: Radius::from(4.0), width: 1.0, color: self.line() },
                shadow: Shadow::default(),
                icon: self.ink(),
            },
        }
    }
}

/// The application's own look, from the theme.
pub fn app_style(theme: &Theme) -> AppStyle {
    AppStyle { background_color: theme.ground(), icon_color: theme.ink(), text_color: theme.ink() }
}
