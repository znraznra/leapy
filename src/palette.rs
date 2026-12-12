//! The player's colours and the styles built from them. The dark values are
//! the prototype's; the light values are a matching set, chosen to read the
//! same way. The accent colour always comes from the COSMIC theme.

use cosmic::iced::{Background, Border, Color, Gradient, gradient::Linear, Radians, widget::container::Style};
use cosmic::theme;
use cosmic::widget::button;

struct Surfaces {
    background: Color,
    panel: Color,
    card: Color,
    line: Color,
    dim: Color,
    hover: Color,
    /// How much accent goes into the selected-row colour.
    select: f32,
}

const DARK: Surfaces = Surfaces {
    background: rgb(0x1b1b1f),
    panel: rgb(0x232327),
    card: rgb(0x2c2c31),
    line: rgb(0x3a3a40),
    dim: rgb(0x9a9aa3),
    hover: rgb(0x34343b),
    select: 0.30,
};
const LIGHT: Surfaces = Surfaces {
    background: rgb(0xf3f3f6),
    panel: rgb(0xfafafc),
    card: rgb(0xffffff),
    line: rgb(0xdcdce2),
    dim: rgb(0x6b6b75),
    hover: rgb(0xe8e8ee),
    select: 0.18,
};

const fn rgb(hex: u32) -> Color {
    Color::from_rgb8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

fn current() -> &'static Surfaces {
    if theme::is_dark() { &DARK } else { &LIGHT }
}

fn mix(a: Color, b: Color, k: f32) -> Color {
    Color::from_rgb(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k)
}

fn accent(t: &cosmic::Theme) -> Color {
    Color::from(t.cosmic().accent_color())
}

fn fg(t: &cosmic::Theme) -> Color {
    Color::from(t.cosmic().on_bg_color())
}

/// The colour of a selected row or the open menu: the panel tinted with the
/// accent.
fn selected(t: &cosmic::Theme) -> Color {
    let s = current();
    mix(s.panel, accent(t), s.select)
}

/// Secondary text: captions, times, headings in the sidebar.
pub fn dim() -> Color {
    current().dim
}

fn fill(color: Color, radius: f32) -> Style {
    Style { background: Some(Background::Color(color)), border: Border { radius: radius.into(), ..Default::default() }, ..Default::default() }
}

/// The window's ground colour.
pub fn background() -> theme::Container<'static> {
    theme::Container::custom(|_| fill(current().background, 0.0))
}

/// The bars and side panels: title bar, transport, sidebar, queue, status.
pub fn panel() -> theme::Container<'static> {
    theme::Container::custom(|_| fill(current().panel, 0.0))
}

/// A raised card: settings rows and the station form.
pub fn card() -> theme::Container<'static> {
    theme::Container::custom(|_| fill(current().card, 8.0))
}

/// The card in the middle of the transport, with its hairline border.
pub fn now_card() -> theme::Container<'static> {
    theme::Container::custom(|_| Style {
        border: Border { radius: 8.0.into(), width: 1.0, color: current().line },
        ..fill(current().card, 8.0)
    })
}

/// A dropdown menu or dialog: a card with a hairline border.
pub fn menu(radius: f32) -> theme::Container<'static> {
    theme::Container::custom(move |_| Style {
        border: Border { radius: radius.into(), width: 1.0, color: current().line },
        shadow: cosmic::iced::Shadow { color: Color::from_rgba(0.0, 0.0, 0.0, 0.3), offset: cosmic::iced::Vector::new(0.0, 6.0), blur_radius: 18.0 },
        ..fill(current().card, radius)
    })
}

/// A bordered list inside a small window: the playlist chooser, the
/// Properties lines and the tag fields.
pub fn boxed() -> theme::Container<'static> {
    theme::Container::custom(|_| Style { border: Border { radius: 6.0.into(), width: 1.0, color: current().line }, ..fill(current().card, 6.0) })
}

/// One line of a `boxed` list. Every other line is shaded a little, starting
/// with the first.
pub fn stripe(shaded: bool) -> theme::Container<'static> {
    theme::Container::custom(move |_| {
        let s = current();
        if shaded { fill(mix(s.card, s.background, 0.4), 0.0) } else { Style::default() }
    })
}

/// The dimmed layer behind a dialog.
pub fn scrim() -> theme::Container<'static> {
    theme::Container::custom(|_| fill(Color::from_rgba(0.0, 0.0, 0.0, 0.35), 0.0))
}

/// A soft box of small print inside a dialog.
pub fn note() -> theme::Container<'static> {
    theme::Container::custom(|_| fill(current().panel, 8.0))
}

/// A one-pixel separator line, across or down.
pub fn line<'a, M: 'a>() -> cosmic::Element<'a, M> {
    rule(cosmic::iced::Length::Fill, cosmic::iced::Length::Fixed(1.0))
}

pub fn vline<'a, M: 'a>() -> cosmic::Element<'a, M> {
    rule(cosmic::iced::Length::Fixed(1.0), cosmic::iced::Length::Fill)
}

fn rule<'a, M: 'a>(width: cosmic::iced::Length, height: cosmic::iced::Length) -> cosmic::Element<'a, M> {
    cosmic::widget::container(cosmic::widget::Space::new())
        .width(width)
        .height(height)
        .class(theme::Container::custom(|_| fill(current().line, 0.0)))
        .into()
}

/// A page heading (22 px) and a section heading (15 px), both semibold.
pub fn h1<'a>(s: impl Into<std::borrow::Cow<'a, str>> + 'a) -> cosmic::widget::Text<'a, cosmic::Theme, cosmic::Renderer> {
    cosmic::widget::text::body(s).size(22).font(cosmic::font::semibold())
}

pub fn h2<'a>(s: impl Into<std::borrow::Cow<'a, str>> + 'a) -> cosmic::widget::Text<'a, cosmic::Theme, cosmic::Renderer> {
    cosmic::widget::text::body(s).size(15).font(cosmic::font::semibold())
}

/// Semibold body text: card names and the playing title.
pub fn strong<'a>(s: impl Into<std::borrow::Cow<'a, str>> + 'a) -> cosmic::widget::Text<'a, cosmic::Theme, cosmic::Renderer> {
    cosmic::widget::text::body(s).font(cosmic::font::semibold())
}

/// Dim 12 px text: captions under cards, times, column heads.
pub fn caption<'a>(s: impl Into<std::borrow::Cow<'a, str>> + 'a) -> cosmic::widget::Text<'a, cosmic::Theme, cosmic::Renderer> {
    cosmic::widget::text::body(s).size(12).class(theme::Text::Color(dim()))
}

/// The two colours of a cover without art, from a stable hash of its name: a
/// light hue fading to a darker neighbour, as the prototype draws them.
pub fn cover_colours(seed: &str) -> (Color, Color) {
    let hash = seed.bytes().fold(0x811c_9dc5_u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
    let hue = hash % 360;
    (hsl(hue, 0.55, 0.55), hsl((hue + 40) % 360, 0.50, 0.30))
}

/// A gradient tile for a cover without art.
pub fn cover(seed: &str, radius: f32) -> theme::Container<'static> {
    let (from, to) = cover_colours(seed);
    theme::Container::custom(move |_| Style {
        background: Some(Background::Gradient(Gradient::Linear(
            Linear::new(Radians(std::f32::consts::FRAC_PI_4 * 3.0)).add_stop(0.0, from).add_stop(1.0, to),
        ))),
        text_color: Some(Color::from_rgba(1.0, 1.0, 1.0, 0.85)),
        icon_color: Some(Color::from_rgba(1.0, 1.0, 1.0, 0.85)),
        border: Border { radius: radius.into(), ..Default::default() },
        ..Default::default()
    })
}

/// HSL to RGB, with the hue in degrees.
pub fn hsl(hue: u32, sat: f32, light: f32) -> Color {
    let chroma = (1.0 - (2.0 * light - 1.0).abs()) * sat;
    let sector = hue as f32 / 60.0;
    let x = chroma * (1.0 - (sector % 2.0 - 1.0).abs());
    let (r, g, b) = match sector as u32 {
        0 => (chroma, x, 0.0),
        1 => (x, chroma, 0.0),
        2 => (0.0, chroma, x),
        3 => (0.0, x, chroma),
        4 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    let m = light - chroma / 2.0;
    Color::from_rgb(r + m, g + m, b + m)
}

/// One state of a button: its fill (none for clear), text colour, border and
/// corner radius.
#[derive(Clone, Copy)]
struct Look {
    background: Option<Color>,
    text: Color,
    icon: Color,
    border: Option<Color>,
    radius: f32,
}

impl Look {
    fn style(self) -> button::Style {
        button::Style {
            background: self.background.map(Background::Color),
            text_color: Some(self.text),
            icon_color: Some(self.icon),
            border_radius: self.radius.into(),
            border_width: if self.border.is_some() { 1.0 } else { 0.0 },
            border_color: self.border.unwrap_or(Color::TRANSPARENT),
            ..Default::default()
        }
    }

    fn faded(mut self) -> button::Style {
        self.text.a *= 0.4;
        self.icon.a *= 0.4;
        if let Some(b) = self.background.as_mut() {
            b.a *= 0.4;
        }
        self.style()
    }
}

/// A button whose look depends on the theme and whether it is hovered.
fn custom(look: impl Fn(&cosmic::Theme, bool) -> Look + Clone + 'static) -> theme::Button {
    let (a, d, h, p) = (look.clone(), look.clone(), look.clone(), look);
    theme::Button::Custom {
        active: Box::new(move |_, t| a(t, false).style()),
        disabled: Box::new(move |t| d(t, false).faded()),
        hovered: Box::new(move |_, t| h(t, true).style()),
        pressed: Box::new(move |_, t| p(t, true).style()),
    }
}

/// A sidebar, menu or list entry: clear, the hover colour under the pointer,
/// the selected colour when it is the current one. Its icon is dim.
pub fn nav(current: bool) -> theme::Button {
    custom(move |t, hover| Look {
        background: if current { Some(selected(t)) } else if hover { Some(self::current().hover) } else { None },
        text: fg(t),
        icon: if current { fg(t) } else { dim() },
        border: None,
        radius: 6.0,
    })
}

/// A song, station or queue row: like `nav`, but the playing one is drawn in
/// the accent colour.
pub fn row(playing: bool, chosen: bool) -> theme::Button {
    custom(move |t, hover| {
        let ink = if playing { accent(t) } else { fg(t) };
        Look {
            background: if chosen { Some(selected(t)) } else if hover { Some(current().hover) } else { None },
            text: ink,
            icon: if playing { ink } else { dim() },
            border: None,
            radius: 6.0,
        }
    })
}

/// A text button: a card with a hairline border, or filled with the accent
/// for the main action.
pub fn btn(primary: bool) -> theme::Button {
    custom(move |t, hover| {
        let s = current();
        if primary {
            let a = accent(t);
            let on = Color::from(t.cosmic().on_accent_color());
            Look { background: Some(if hover { mix(a, on, 0.12) } else { a }), text: on, icon: on, border: None, radius: 6.0 }
        } else {
            Look { background: Some(if hover { s.hover } else { s.card }), text: fg(t), icon: fg(t), border: Some(s.line), radius: 6.0 }
        }
    })
}

/// A text button drawn as the prototype's `.btn`.
pub fn plain<'a, M: 'a>(label: impl Into<std::borrow::Cow<'a, str>>) -> button::TextButton<'a, M> {
    button::text(label).padding([5, 12]).class(btn(false))
}

/// The main action, drawn as the prototype's `.btn.primary`.
pub fn primary<'a, M: 'a>(label: impl Into<std::borrow::Cow<'a, str>>) -> button::TextButton<'a, M> {
    button::text(label).padding([5, 12]).class(btn(true))
}

/// A tab in a small window: the open one is a card with a hairline border,
/// the others are clear with dim text.
pub fn tab(open: bool) -> theme::Button {
    custom(move |t, hover| {
        let s = current();
        if open {
            Look { background: Some(s.card), text: fg(t), icon: fg(t), border: Some(s.line), radius: 5.0 }
        } else {
            Look { background: hover.then_some(s.hover), text: s.dim, icon: s.dim, border: None, radius: 5.0 }
        }
    })
}

/// A choice in a `boxed` list: clear, tinted with the accent under the
/// pointer.
pub fn choice() -> theme::Button {
    custom(|t, hover| Look { background: hover.then(|| mix(current().card, accent(t), 0.12)), text: fg(t), icon: fg(t), border: None, radius: 4.0 })
}

/// A plain icon or text button in a bar: clear, the hover colour under the
/// pointer.
pub fn flat() -> theme::Button {
    custom(|t, hover| Look { background: hover.then(|| current().hover), text: fg(t), icon: fg(t), border: None, radius: 6.0 })
}

/// An album or artist card in a grid: clear, with the hover colour behind the
/// whole card.
pub fn card_button() -> theme::Button {
    custom(|t, hover| Look { background: hover.then(|| current().hover), text: fg(t), icon: fg(t), border: None, radius: 8.0 })
}

/// A drop-down look for a setting's value: the page colour with a hairline
/// border, as the prototype's `select`.
pub fn field() -> theme::Button {
    custom(|t, hover| {
        let s = current();
        Look { background: Some(if hover { s.hover } else { s.background }), text: fg(t), icon: s.dim, border: Some(s.line), radius: 6.0 }
    })
}

/// A Settings category: like `nav`, but the open one is a card, not the accent.
pub fn category(open: bool) -> theme::Button {
    custom(move |t, hover| Look {
        background: if open { Some(current().card) } else if hover { Some(current().hover) } else { None },
        text: fg(t),
        icon: fg(t),
        border: None,
        radius: 6.0,
    })
}

/// The close button of the title bar: red under the pointer.
pub fn close_button() -> theme::Button {
    custom(|t, hover| {
        let red = rgb(0xc42b1c);
        Look { background: hover.then_some(red), text: if hover { Color::WHITE } else { fg(t) }, icon: if hover { Color::WHITE } else { fg(t) }, border: None, radius: 6.0 }
    })
}

/// A round, translucent transport button of the music bar, as the prototype's
/// `.ctl`: a soft disc with the theme's foreground glyph, or the accent when
/// it shows the current choice. The play button is a little stronger.
pub fn disc(on: bool) -> theme::Button {
    disc_with(on, 0.18, 0.32)
}

pub fn play_disc() -> theme::Button {
    disc_with(false, 0.26, 0.40)
}

fn disc_with(on: bool, rest: f32, lit: f32) -> theme::Button {
    custom(move |t, hover| {
        let ink = if on { accent(t) } else { fg(t) };
        Look { background: Some(Color::from_rgba(0.5, 0.5, 0.5, if hover { lit } else { rest })), text: ink, icon: ink, border: None, radius: 999.0 }
    })
}

/// The search box: a card-coloured field with a thin border, the accent
/// border while typing.
pub fn search_field() -> theme::TextInput {
    fn look(t: &cosmic::Theme, border: Color) -> cosmic::widget::text_input::Appearance {
        let s = current();
        cosmic::widget::text_input::Appearance {
            background: s.card.into(),
            border_radius: 6.0.into(),
            border_offset: None,
            border_width: 1.0,
            border_color: border,
            label_color: fg(t),
            placeholder_color: s.dim,
            selected_text_color: Color::from(t.cosmic().on_accent_color()),
            icon_color: Some(s.dim),
            text_color: Some(fg(t)),
            selected_fill: accent(t),
        }
    }
    theme::TextInput::Custom {
        active: Box::new(|t| look(t, current().line)),
        error: Box::new(|t| look(t, Color::from_rgb8(0xc4, 0x2b, 0x1c))),
        hovered: Box::new(|t| look(t, current().line)),
        focused: Box::new(|t| look(t, accent(t))),
        disabled: Box::new(|t| look(t, current().line)),
    }
}

/// The video control bar: a fade from clear to dark over the picture, as the
/// prototype draws it. Its controls are white in both themes.
pub fn video_bar() -> theme::Container<'static> {
    theme::Container::custom(|_| Style {
        background: Some(Background::Gradient(Gradient::Linear(
            Linear::new(Radians(std::f32::consts::PI))
                .add_stop(0.0, Color::TRANSPARENT)
                .add_stop(0.45, Color::from_rgba(0.0, 0.0, 0.0, 0.55))
                .add_stop(1.0, Color::from_rgba(0.0, 0.0, 0.0, 0.85)),
        ))),
        text_color: Some(Color::WHITE),
        ..Default::default()
    })
}

/// The seek and volume sliders of the player: the accent rail with a white
/// handle, which reads on the picture, the dark fade and both themes.
pub fn video_slider() -> theme::Slider {
    use cosmic::iced::widget::slider::{Handle, HandleShape, Rail, Style as SliderStyle};
    fn look(t: &cosmic::Theme, radius: f32) -> SliderStyle {
        SliderStyle {
            rail: Rail {
                backgrounds: (Background::Color(accent(t)), Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.3))),
                width: 4.0,
                border: Border { radius: cosmic::iced::border::Radius::from(2.0), ..Default::default() },
            },
            // A white handle with a thin dark rim: iced draws no shadow, and the rim
            // keeps the white handle distinct on both the light and dark themes.
            handle: Handle { shape: HandleShape::Circle { radius }, background: Background::Color(Color::WHITE), border_width: 1.5, border_color: Color::from_rgba(0.0, 0.0, 0.0, 0.45) },
        }
    }
    theme::Slider::Custom {
        active: Box::new(|t| look(t, 7.0)),
        hovered: Box::new(|t| look(t, 8.0)),
        dragging: Box::new(|t| look(t, 8.0)),
    }
}

/// The popovers and side panels that open above the video bar: a dark card
/// with white text in both themes.
pub fn popover() -> theme::Container<'static> {
    theme::Container::custom(|_| Style {
        background: Some(Background::Color(Color::from_rgba(0.11, 0.11, 0.125, 0.96))),
        text_color: Some(Color::WHITE),
        border: Border { radius: 10.0.into(), width: 1.0, color: Color::from_rgba(1.0, 1.0, 1.0, 0.14) },
        ..Default::default()
    })
}

/// A button on the video bar or in its panels: translucent white, or the
/// accent when it shows the current choice.
pub fn bar_button(selected: bool) -> theme::Button {
    custom(move |t, hover| {
        if selected {
            let on = Color::from(t.cosmic().on_accent_color());
            Look { background: Some(accent(t)), text: on, icon: on, border: None, radius: 16.0 }
        } else {
            // A dark backing keeps the white controls readable over a bright picture.
            Look { background: Some(Color::from_rgba(0.0, 0.0, 0.0, if hover { 0.65 } else { 0.5 })), text: Color::WHITE, icon: Color::WHITE, border: None, radius: 16.0 }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cover_colours_are_stable_and_differ() {
        assert_eq!(cover_colours("Abbey Road"), cover_colours("Abbey Road"));
        assert_ne!(cover_colours("Abbey Road"), cover_colours("Kind of Blue"));
    }

    #[test]
    fn hsl_primaries() {
        let red = hsl(0, 1.0, 0.5);
        assert!((red.r - 1.0).abs() < 1e-5 && red.g.abs() < 1e-5 && red.b.abs() < 1e-5);
        let grey = hsl(200, 0.0, 0.5);
        assert!((grey.r - 0.5).abs() < 1e-5 && (grey.g - 0.5).abs() < 1e-5);
    }

    #[test]
    fn selected_mix_stays_between() {
        let m = mix(rgb(0x000000), rgb(0xffffff), 0.25);
        assert!((m.r - 0.25).abs() < 1e-5);
    }
}
