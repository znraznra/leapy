// SPDX-License-Identifier: GPL-3.0-only
//! The widgets the player uses, as libcosmic's `widget` module offers them.
//! Upstream iced's widgets are re-exported; the few with libcosmic-only
//! methods are wrapped, so those methods exist here too.

use std::borrow::Cow;

use iced::Length;

use crate::geometry::{Padding, Radius};

pub use crate::theme::{self, Theme};
pub use crate::{Element, Renderer};

pub use iced::widget::*;

// ---- buttons -------------------------------------------------------------------

pub mod button {
    use super::*;

    pub use crate::style::ButtonStyle as Style;
    pub use iced::widget::button::*;

    /// A button as the player builds it. `name` is the accessible name libcosmic
    /// gives screen readers; there is no screen reader support on Windows, so it
    /// is only accepted.
    pub struct Button<'a, M> {
        inner: iced::widget::Button<'a, M, Theme, Renderer>,
    }

    /// A button whose label is text.
    pub type TextButton<'a, M> = Button<'a, M>;

    impl<'a, M: 'a> Button<'a, M> {
        fn wrap(inner: iced::widget::Button<'a, M, Theme, Renderer>) -> Self {
            Self { inner }
        }

        pub fn on_press(self, message: M) -> Self {
            Self::wrap(self.inner.on_press(message))
        }

        /// libcosmic fires on press down; without that here it fires like `on_press`.
        pub fn on_press_down(self, message: M) -> Self {
            Self::wrap(self.inner.on_press(message))
        }

        pub fn on_press_maybe(self, message: Option<M>) -> Self {
            Self::wrap(self.inner.on_press_maybe(message))
        }

        pub fn padding(self, padding: impl Into<Padding>) -> Self {
            Self::wrap(self.inner.padding(padding.into().0))
        }

        pub fn width(self, width: impl Into<Length>) -> Self {
            Self::wrap(self.inner.width(width))
        }

        pub fn height(self, height: impl Into<Length>) -> Self {
            Self::wrap(self.inner.height(height))
        }

        pub fn clip(self, clip: bool) -> Self {
            Self::wrap(self.inner.clip(clip))
        }

        pub fn class(self, class: impl Into<theme::Button>) -> Self {
            Self::wrap(self.inner.class(class.into()))
        }

        /// Accepted for the player's screen reader names; nothing to set on
        /// Windows.
        pub fn name(self, _name: impl Into<Cow<'a, str>>) -> Self {
            self
        }
    }

    impl<'a, M: Clone + 'a> From<Button<'a, M>> for Element<'a, M> {
        fn from(button: Button<'a, M>) -> Self {
            button.inner.into()
        }
    }

    /// A button around any content, with the standard look.
    pub fn custom<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Button<'a, M> {
        Button::wrap(iced::widget::button(content.into()))
    }

    /// A button whose label is text, drawn clear.
    pub fn text<'a, M: 'a>(label: impl Into<Cow<'a, str>>) -> TextButton<'a, M> {
        let label: Cow<'a, str> = label.into();
        Button::wrap(iced::widget::button(iced::widget::text(label).size(14.0)).class(theme::Button::Text))
    }

    /// A button with an icon, drawn clear, at the standard icon size.
    pub fn icon<'a, M: 'a>(handle: super::icon::Handle) -> Button<'a, M> {
        let glyph: Element<'a, M> = super::icon::icon(handle).into();
        Button::wrap(iced::widget::button(glyph).class(theme::Button::Icon))
    }

    /// A button with the destructive look.
    pub fn destructive<'a, M: 'a>(label: impl Into<Cow<'a, str>>) -> TextButton<'a, M> {
        let label: Cow<'a, str> = label.into();
        Button::wrap(iced::widget::button(iced::widget::text(label).size(14.0)).class(theme::Button::Destructive))
    }

    /// A button with the main-action look.
    pub fn suggested<'a, M: 'a>(label: impl Into<Cow<'a, str>>) -> TextButton<'a, M> {
        let label: Cow<'a, str> = label.into();
        Button::wrap(iced::widget::button(iced::widget::text(label).size(14.0)).class(theme::Button::Suggested))
    }

    /// A button with the standard look.
    pub fn standard<'a, M: 'a>(label: impl Into<Cow<'a, str>>) -> TextButton<'a, M> {
        let label: Cow<'a, str> = label.into();
        Button::wrap(iced::widget::button(iced::widget::text(label).size(14.0)).class(theme::Button::Standard))
    }
}

pub use button::Button;

// ---- sliders ---------------------------------------------------------------------

pub mod slider {
    use super::*;

    pub use iced::widget::slider::*;

    /// A slider as the player builds it.
    pub struct Slider<'a, T, M> {
        inner: iced::widget::Slider<'a, T, M, Theme>,
    }

    impl<'a, T, M> Slider<'a, T, M>
    where
        T: Copy + From<u8> + PartialOrd + 'a,
        M: Clone + 'a,
    {
        fn wrap(inner: iced::widget::Slider<'a, T, M, Theme>) -> Self {
            Self { inner }
        }

        pub fn on_release(self, message: M) -> Self {
            Self::wrap(self.inner.on_release(message))
        }

        pub fn width(self, width: impl Into<Length>) -> Self {
            Self::wrap(self.inner.width(width))
        }

        pub fn height(self, height: impl Into<iced::Pixels>) -> Self {
            Self::wrap(self.inner.height(height))
        }

        pub fn step(self, step: impl Into<T>) -> Self {
            Self::wrap(self.inner.step(step))
        }

        pub fn shift_step(self, step: impl Into<T>) -> Self {
            Self::wrap(self.inner.shift_step(step))
        }

        pub fn default(self, default: impl Into<T>) -> Self {
            Self::wrap(self.inner.default(default))
        }

        pub fn class(self, class: impl Into<theme::Slider>) -> Self {
            Self::wrap(self.inner.class(class.into()))
        }

        /// Accepted for the player's screen reader names; nothing to set on
        /// Windows.
        pub fn name(self, _name: impl Into<Cow<'a, str>>) -> Self {
            self
        }
    }

    impl<'a, T, M: 'a> From<Slider<'a, T, M>> for Element<'a, M>
    where
        T: Copy + From<u8> + PartialOrd + Into<f64> + num_traits::FromPrimitive + 'a,
        M: Clone + 'a,
    {
        fn from(slider: Slider<'a, T, M>) -> Self {
            slider.inner.into()
        }
    }

    /// A horizontal slider over `range`, with `value` as its position.
    pub fn slider<'a, T, M>(range: std::ops::RangeInclusive<T>, value: T, on_change: impl Fn(T) -> M + 'a) -> Slider<'a, T, M>
    where
        T: Copy + From<u8> + PartialOrd + 'a,
        M: Clone + 'a,
    {
        Slider::wrap(iced::widget::slider(range, value, on_change))
    }
}

pub use slider::Slider;

pub use slider::slider;

// ---- text ------------------------------------------------------------------------

pub mod text {
    use super::*;

    pub use iced::widget::text::*;

    /// Text as the player builds it. Its colour comes from a theme class. The
    /// two parameters are libcosmic's theme and renderer, kept for the names.
    pub struct Text<'a, T = Theme, R = Renderer> {
        content: Cow<'a, str>,
        size: Option<iced::Pixels>,
        font: Option<iced::Font>,
        width: Length,
        height: Length,
        wrapping: Wrapping,
        align_x: Alignment,
        align_y: iced::alignment::Vertical,
        class: Option<theme::Text>,
        ellipsis: bool,
        _marker: std::marker::PhantomData<(T, R)>,
    }

    impl<'a, T, R> Text<'a, T, R> {
        pub fn size(mut self, size: impl Into<iced::Pixels>) -> Self {
            self.size = Some(size.into());
            self
        }

        pub fn font(mut self, font: impl Into<iced::Font>) -> Self {
            self.font = Some(font.into());
            self
        }

        pub fn width(mut self, width: impl Into<Length>) -> Self {
            self.width = width.into();
            self
        }

        pub fn height(mut self, height: impl Into<Length>) -> Self {
            self.height = height.into();
            self
        }

        pub fn wrapping(mut self, wrapping: Wrapping) -> Self {
            self.wrapping = wrapping;
            self
        }

        pub fn class(mut self, class: impl Into<theme::Text>) -> Self {
            self.class = Some(class.into());
            self
        }

        /// One line, cut with "…" where it does not fit. Upstream iced has no
        /// ellipsis, so such text is drawn by this crate's own widget.
        pub fn ellipsize(mut self, ellipsize: Ellipsize) -> Self {
            self.ellipsis = matches!(ellipsize, Ellipsize::End(_));
            self
        }

        pub fn align_x(mut self, alignment: impl Into<iced::alignment::Horizontal>) -> Self {
            self.align_x = match alignment.into() {
                iced::alignment::Horizontal::Left => Alignment::Left,
                iced::alignment::Horizontal::Center => Alignment::Center,
                iced::alignment::Horizontal::Right => Alignment::Right,
            };
            self
        }

        pub fn align_y(mut self, alignment: impl Into<iced::alignment::Vertical>) -> Self {
            self.align_y = alignment.into();
            self
        }
    }

    impl<'a, M: 'a, T: 'a, R: 'a> From<Text<'a, T, R>> for Element<'a, M> {
        fn from(text: Text<'a, T, R>) -> Self {
            if text.ellipsis {
                return Element::new(crate::ellipsis::Ellipsized {
                    content: text.content,
                    size: text.size,
                    font: text.font,
                    width: text.width,
                    height: text.height,
                    align_x: text.align_x,
                    align_y: text.align_y,
                    class: text.class,
                });
            }
            let mut plain = iced::widget::Text::<Theme, Renderer>::new(text.content)
                .width(text.width)
                .height(text.height)
                .wrapping(text.wrapping)
                .align_x(text.align_x)
                .align_y(text.align_y);
            if let Some(size) = text.size {
                plain = plain.size(size);
            }
            if let Some(font) = text.font {
                plain = plain.font(font);
            }
            if let Some(class) = text.class {
                plain = plain.style(move |theme: &Theme| iced::widget::text::Style { color: class.color(theme) });
            }
            plain.into()
        }
    }

    /// Where text is cut short when it does not fit.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Ellipsize {
        /// Wraps or runs on; never cut short.
        None,
        /// Cut at the end, with an ellipsis, to at most this many lines.
        End(EllipsizeHeightLimit),
    }

    /// How many lines an ellipsized text may take.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum EllipsizeHeightLimit {
        Lines(usize),
        Height(f32),
    }


    fn sized<'a>(s: impl Into<Cow<'a, str>>, size: f32) -> Text<'a> {
        let s: Cow<'a, str> = s.into();
        Text {
            content: s,
            size: Some(size.into()),
            font: None,
            width: Length::Shrink,
            height: Length::Shrink,
            wrapping: Wrapping::default(),
            align_x: Alignment::Default,
            align_y: iced::alignment::Vertical::Top,
            class: None,
            ellipsis: false,
            _marker: std::marker::PhantomData,
        }
    }

    /// Body text, 14 px.
    pub fn body<'a>(s: impl Into<Cow<'a, str>>) -> Text<'a> {
        sized(s, 14.0)
    }

    /// Small text, 12 px.
    pub fn caption<'a>(s: impl Into<Cow<'a, str>>) -> Text<'a> {
        sized(s, 12.0)
    }

    // The sizes and weights are libcosmic's type scale, so the Windows player
    // sets the same text as the Linux one.

    /// A section heading: 14 px bold.
    pub fn heading<'a>(s: impl Into<Cow<'a, str>>) -> Text<'a> {
        sized(s, 14.0).font(crate::font::bold())
    }

    /// A page title: 24 px bold.
    pub fn title<'a>(s: impl Into<Cow<'a, str>>) -> Text<'a> {
        sized(s, 24.0).font(crate::font::bold())
    }

    /// 35 px semibold.
    pub fn title1<'a>(s: impl Into<Cow<'a, str>>) -> Text<'a> {
        sized(s, 35.0).font(crate::font::semibold())
    }

    /// 29 px semibold.
    pub fn title2<'a>(s: impl Into<Cow<'a, str>>) -> Text<'a> {
        sized(s, 29.0).font(crate::font::semibold())
    }

    /// 24 px bold.
    pub fn title3<'a>(s: impl Into<Cow<'a, str>>) -> Text<'a> {
        sized(s, 24.0).font(crate::font::bold())
    }

    /// 20 px bold.
    pub fn title4<'a>(s: impl Into<Cow<'a, str>>) -> Text<'a> {
        sized(s, 20.0).font(crate::font::bold())
    }
}

pub use text::Text;

// ---- text fields ----------------------------------------------------------------

pub mod text_input {
    use super::*;

    pub use iced::widget::text_input::*;

    /// The look of a text field in one state.
    pub use crate::style::TextInputAppearance as Appearance;

    /// A text field, as libcosmic's takes them: a placeholder, a value and,
    /// optionally, an icon before the text.
    pub struct TextInput<'a, M> {
        inner: iced::widget::TextInput<'a, M, Theme, Renderer>,
        leading: Option<Element<'a, M>>,
        trailing: Option<Element<'a, M>>,
    }

    impl<'a, M: Clone + 'a> TextInput<'a, M> {
        fn wrap(inner: iced::widget::TextInput<'a, M, Theme, Renderer>) -> Self {
            // Body text, 14 px, as libcosmic's fields are, not the 16 px iced default.
            Self { inner: inner.size(14.0), leading: None, trailing: None }
        }

        pub fn on_input(self, on_input: impl Fn(String) -> M + 'a) -> Self {
            Self { inner: self.inner.on_input(on_input), ..self }
        }

        /// The message sent on Enter. It is made now, from an empty value: every
        /// caller ignores the text, so the message does not depend on it.
        pub fn on_submit(self, on_submit: impl Fn(String) -> M) -> Self {
            Self { inner: self.inner.on_submit(on_submit(String::new())), ..self }
        }

        pub fn width(self, width: impl Into<Length>) -> Self {
            Self { inner: self.inner.width(width), ..self }
        }

        pub fn padding(self, padding: impl Into<Padding>) -> Self {
            Self { inner: self.inner.padding(padding.into().0), ..self }
        }

        pub fn id(self, id: impl Into<::iced_core::widget::Id>) -> Self {
            Self { inner: self.inner.id(id), ..self }
        }

        pub fn class(self, class: impl Into<theme::TextInput>) -> Self {
            Self { inner: self.inner.class(class.into()), ..self }
        }

        /// An element before the text, in a row with the field.
        pub fn leading_icon(self, icon: Element<'a, M>) -> Self {
            Self { leading: Some(icon), ..self }
        }

        /// An element after the text, in a row with the field.
        pub fn trailing_icon(self, icon: Element<'a, M>) -> Self {
            Self { trailing: Some(icon), ..self }
        }

        /// The look of the field, as libcosmic's `style` names it.
        pub fn style(self, style: impl Into<theme::TextInput>) -> Self {
            self.class(style)
        }
    }

    impl<'a, M: Clone + 'a> From<TextInput<'a, M>> for Element<'a, M> {
        fn from(field: TextInput<'a, M>) -> Self {
            if field.leading.is_none() && field.trailing.is_none() {
                return field.inner.into();
            }
            let mut row: Vec<Element<'a, M>> = Vec::with_capacity(3);
            if let Some(icon) = field.leading {
                row.push(icon);
            }
            row.push(field.inner.width(Length::Fill).into());
            if let Some(icon) = field.trailing {
                row.push(icon);
            }
            iced::widget::Row::with_children(row).spacing(8).align_y(iced::Alignment::Center).into()
        }
    }

    /// A text field with a placeholder and a value.
    pub fn text_input<'a, M>(placeholder: impl AsRef<str>, value: impl AsRef<str>) -> TextInput<'a, M>
    where
        M: Clone + 'a,
    {
        TextInput::wrap(iced::widget::text_input(placeholder.as_ref(), value.as_ref()))
    }

    /// A text field for searching. It has the same look as any other field.
    pub fn search_input<'a, M>(placeholder: impl AsRef<str>, value: impl AsRef<str>) -> TextInput<'a, M>
    where
        M: Clone + 'a,
    {
        text_input(placeholder, value)
    }

    /// Moves the keyboard focus to the field `id`.
    pub fn focus<T: Send + 'static>(id: ::iced_core::widget::Id) -> iced::Task<T> {
        ::iced_runtime::task::widget(::iced_core::widget::operation::focusable::focus(id))
    }
}

// ---- columns and rows -----------------------------------------------------------

pub mod column {
    use super::*;


    /// A column of children, with the spacing, padding and alignment a column takes.
    pub struct Column<'a, M> {
        inner: iced::widget::Column<'a, M, Theme, Renderer>,
    }

    impl<'a, M: 'a> Column<'a, M> {
        pub fn spacing(self, spacing: impl Into<iced::Pixels>) -> Self {
            Self { inner: self.inner.spacing(spacing) }
        }

        pub fn padding(self, padding: impl Into<Padding>) -> Self {
            Self { inner: self.inner.padding(padding.into().0) }
        }

        pub fn width(self, width: impl Into<Length>) -> Self {
            Self { inner: self.inner.width(width) }
        }

        pub fn height(self, height: impl Into<Length>) -> Self {
            Self { inner: self.inner.height(height) }
        }

        pub fn align_x(self, align: impl Into<iced::alignment::Horizontal>) -> Self {
            Self { inner: self.inner.align_x(align) }
        }

        pub fn push(self, child: impl Into<Element<'a, M>>) -> Self {
            Self { inner: self.inner.push(child.into()) }
        }
    }

    impl<'a, M: 'a> From<Column<'a, M>> for Element<'a, M> {
        fn from(column: Column<'a, M>) -> Self {
            column.inner.into()
        }
    }

    /// A column with room for `capacity` children.
    pub fn with_capacity<'a, M: 'a>(capacity: usize) -> Column<'a, M> {
        Column { inner: iced::widget::Column::with_capacity(capacity) }
    }
}

pub mod row {
    use super::*;


    /// A row of children, with the spacing, padding and alignment a row takes.
    pub struct Row<'a, M> {
        inner: iced::widget::Row<'a, M, Theme, Renderer>,
    }

    impl<'a, M: 'a> Row<'a, M> {
        pub fn spacing(self, spacing: impl Into<iced::Pixels>) -> Self {
            Self { inner: self.inner.spacing(spacing) }
        }

        pub fn padding(self, padding: impl Into<Padding>) -> Self {
            Self { inner: self.inner.padding(padding.into().0) }
        }

        pub fn width(self, width: impl Into<Length>) -> Self {
            Self { inner: self.inner.width(width) }
        }

        pub fn height(self, height: impl Into<Length>) -> Self {
            Self { inner: self.inner.height(height) }
        }

        pub fn align_y(self, align: impl Into<iced::alignment::Vertical>) -> Self {
            Self { inner: self.inner.align_y(align) }
        }

        pub fn push(self, child: impl Into<Element<'a, M>>) -> Self {
            Self { inner: self.inner.push(child.into()) }
        }
    }

    impl<'a, M: 'a> From<Row<'a, M>> for Element<'a, M> {
        fn from(row: Row<'a, M>) -> Self {
            row.inner.into()
        }
    }

    /// A row with room for `capacity` children.
    pub fn with_capacity<'a, M: 'a>(capacity: usize) -> Row<'a, M> {
        Row { inner: iced::widget::Row::with_capacity(capacity) }
    }
}

// ---- scrolling -------------------------------------------------------------------

pub mod scrollable {
    use super::*;

    pub use iced::widget::scrollable::*;

    /// Moves the scrollable `target` to `offset`. An axis left as `None` stays
    /// where it is.
    pub fn scroll_to<T: Send + 'static>(target: ::iced_core::widget::Id, offset: AbsoluteOffset<Option<f32>>) -> iced::Task<T> {
        ::iced_runtime::task::widget(::iced_core::widget::operation::scrollable::scroll_to(target, offset))
    }

    /// A scrollable that moves sideways, with its bar hidden.
    pub fn horizontal<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> iced::widget::Scrollable<'a, M, Theme, Renderer> {
        iced::widget::scrollable(content.into()).direction(Direction::Horizontal(Scrollbar::hidden()))
    }
}

// ---- icons and images ----------------------------------------------------------

/// Icons: SVG drawings. Names with no drawing are blank, since there is no
/// icon theme to look them up in on Windows.
pub mod icon {
    use super::*;

    /// An icon's drawing and whether it takes the theme's colour.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Handle {
        bytes: Cow<'static, [u8]>,
        symbolic: bool,
    }

    /// An icon from SVG bytes.
    pub fn from_svg_bytes(bytes: impl Into<Cow<'static, [u8]>>) -> Handle {
        Handle { bytes: bytes.into(), symbolic: false }
    }

    /// An icon by name. There is no icon theme here, so it is blank.
    pub fn from_name(_name: &str) -> Named {
        Named { handle: Handle { bytes: Cow::Borrowed(BLANK), symbolic: true } }
    }

    const BLANK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"></svg>"#;

    /// A named icon before it is turned into a handle.
    pub struct Named {
        handle: Handle,
    }

    impl Named {
        pub fn handle(self) -> Handle {
            self.handle
        }
    }

    impl Handle {
        /// Whether the drawing takes the colour of the text around it.
        pub fn symbolic(mut self, symbolic: bool) -> Self {
            self.symbolic = symbolic;
            self
        }

        /// The handle as an icon widget.
        pub fn icon(self) -> Icon {
            Icon { handle: self, size: 16, class: None }
        }
    }

    /// An icon widget, `size` pixels square, in the look it is given.
    pub struct Icon {
        handle: Handle,
        size: u16,
        class: Option<theme::Svg<'static>>,
    }

    /// An icon widget for `handle`, at the standard size.
    pub fn icon(handle: Handle) -> Icon {
        handle.icon()
    }

    impl Icon {
        pub fn size(mut self, size: u16) -> Self {
            self.size = size;
            self
        }

        /// The look of the icon. Without one, a symbolic icon takes the text colour.
        pub fn class(mut self, class: theme::Svg<'static>) -> Self {
            self.class = Some(class);
            self
        }
    }

    impl<'a, M: 'a> From<Icon> for Element<'a, M> {
        fn from(icon: Icon) -> Self {
            let size = f32::from(icon.size);
            let symbolic = icon.handle.symbolic;
            let drawing = iced::widget::svg::Handle::from_memory(icon.handle.bytes);
            let class = icon.class.unwrap_or_else(|| {
                if symbolic {
                    theme::Svg::Default
                } else {
                    theme::Svg::custom(|_| iced::widget::svg::Style { color: None })
                }
            });
            iced::widget::svg(drawing).width(size).height(size).class(class).into()
        }
    }
}

pub mod image {
    pub use iced::widget::image::*;
}

pub mod svg {
    pub use iced::widget::svg::*;
}

/// One entry of a drop-down: its place in the list and what it shows. Two
/// entries with the same text are still told apart by their place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropdownEntry {
    index: usize,
    label: String,
}

impl std::fmt::Display for DropdownEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

/// A drop-down list over `options`, with `selected` as the chosen index.
pub fn dropdown<'a, M>(options: Vec<String>, selected: Option<usize>, on_select: impl Fn(usize) -> M + 'a) -> iced::widget::PickList<'a, DropdownEntry, Vec<DropdownEntry>, DropdownEntry, M, Theme, Renderer>
where
    M: Clone + 'a,
{
    let entries: Vec<DropdownEntry> = options.into_iter().enumerate().map(|(index, label)| DropdownEntry { index, label }).collect();
    let chosen = selected.and_then(|i| entries.get(i).cloned());
    iced::widget::pick_list(entries, chosen, move |picked: DropdownEntry| on_select(picked.index))
        // libcosmic's drop-downs are body text, 14 px, not the 16 px iced default.
        .text_size(14.0)
}

/// Cards in rows that wrap to the width, as libcosmic's `flex_row` lays them.
pub fn flex_row<'a, M: 'a>(children: Vec<Element<'a, M>>) -> FlexRow<'a, M> {
    FlexRow { children, row_spacing: 0.0, column_spacing: 0.0 }
}

/// The row that `flex_row` builds.
pub struct FlexRow<'a, M> {
    children: Vec<Element<'a, M>>,
    row_spacing: f32,
    column_spacing: f32,
}

impl<'a, M: 'a> FlexRow<'a, M> {
    /// The space between one row and the next.
    pub fn row_spacing(mut self, spacing: impl Into<iced::Pixels>) -> Self {
        self.row_spacing = spacing.into().0;
        self
    }

    /// The space between neighbours in a row.
    pub fn column_spacing(mut self, spacing: impl Into<iced::Pixels>) -> Self {
        self.column_spacing = spacing.into().0;
        self
    }
}

impl<'a, M: 'a> From<FlexRow<'a, M>> for Element<'a, M> {
    fn from(flex: FlexRow<'a, M>) -> Self {
        iced::widget::Row::with_children(flex.children).spacing(flex.column_spacing).width(Length::Fill).wrap().vertical_spacing(flex.row_spacing).into()
    }
}

/// A file drop target around `content`. Drops reach the application through
/// the window's events, not through this widget, on Windows.
pub fn dnd_destination<'a, M: 'a>(content: impl Into<Element<'a, M>>, _mimes: Vec<String>) -> DndDestination<'a, M> {
    DndDestination { content: content.into() }
}

/// A file drop target. See `dnd_destination`.
pub struct DndDestination<'a, M> {
    content: Element<'a, M>,
}

impl<'a, M: 'a> DndDestination<'a, M> {
    pub fn action(self, _action: crate::iced::clipboard::dnd::DndAction) -> Self {
        self
    }

    pub fn preferred_action(self, _action: crate::iced::clipboard::dnd::DndAction) -> Self {
        self
    }

    pub fn on_finish<F>(self, _on_finish: F) -> Self
    where
        F: Fn(crate::iced::clipboard::dnd::DndAction, Vec<u8>, crate::iced::clipboard::dnd::DndAction, f64, f64) -> M + 'a,
    {
        self
    }
}

impl<'a, M: 'a> From<DndDestination<'a, M>> for Element<'a, M> {
    fn from(destination: DndDestination<'a, M>) -> Self {
        destination.content
    }
}

/// A box around one child: padding, alignment and a look.
pub struct Container<'a, M, T = Theme> {
    inner: iced::widget::Container<'a, M, Theme, Renderer>,
    /// libcosmic's theme parameter, kept for the names: the shim has one theme.
    _theme: std::marker::PhantomData<T>,
}

impl<'a, M: 'a, T> Container<'a, M, T> {
    fn wrap(inner: iced::widget::Container<'a, M, Theme, Renderer>) -> Self {
        Self { inner, _theme: std::marker::PhantomData }
    }

    pub fn width(self, width: impl Into<Length>) -> Self {
        Self::wrap(self.inner.width(width))
    }

    pub fn height(self, height: impl Into<Length>) -> Self {
        Self::wrap(self.inner.height(height))
    }

    pub fn max_width(self, max_width: impl Into<iced::Pixels>) -> Self {
        Self::wrap(self.inner.max_width(max_width))
    }

    pub fn max_height(self, max_height: impl Into<iced::Pixels>) -> Self {
        Self::wrap(self.inner.max_height(max_height))
    }

    pub fn padding(self, padding: impl Into<Padding>) -> Self {
        Self::wrap(self.inner.padding(padding.into().0))
    }

    pub fn align_x(self, alignment: impl Into<iced::alignment::Horizontal>) -> Self {
        Self::wrap(self.inner.align_x(alignment))
    }

    pub fn align_y(self, alignment: impl Into<iced::alignment::Vertical>) -> Self {
        Self::wrap(self.inner.align_y(alignment))
    }

    pub fn center_x(self, width: impl Into<Length>) -> Self {
        Self::wrap(self.inner.center_x(width))
    }

    pub fn center_y(self, height: impl Into<Length>) -> Self {
        Self::wrap(self.inner.center_y(height))
    }

    pub fn center(self, length: impl Into<Length>) -> Self {
        Self::wrap(self.inner.center(length))
    }

    pub fn clip(self, clip: bool) -> Self {
        Self::wrap(self.inner.clip(clip))
    }

    pub fn class(self, class: impl Into<theme::Container<'a>>) -> Self {
        Self::wrap(self.inner.class(class.into()))
    }
}

impl<'a, M: 'a, T> From<Container<'a, M, T>> for Element<'a, M> {
    fn from(container: Container<'a, M, T>) -> Self {
        container.inner.into()
    }
}

/// A container around `content`.
pub fn container<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Container<'a, M> {
    Container::wrap(iced::widget::container(content.into()))
}

/// An image, drawn at the size it is given.
pub struct Image {
    inner: iced::widget::Image<iced::widget::image::Handle>,
}

impl Image {
    pub fn width(self, width: impl Into<Length>) -> Self {
        Self { inner: self.inner.width(width) }
    }

    pub fn height(self, height: impl Into<Length>) -> Self {
        Self { inner: self.inner.height(height) }
    }

    /// Rounds the corners; the picture is clipped to them.
    pub fn border_radius(self, radius: impl Into<Radius>) -> Self {
        Self { inner: self.inner.border_radius(radius.into().0) }
    }

    pub fn content_fit(self, fit: iced::ContentFit) -> Self {
        Self { inner: self.inner.content_fit(fit) }
    }
}

impl<'a, M: 'a> From<Image> for Element<'a, M> {
    fn from(image: Image) -> Self {
        image.inner.into()
    }
}

/// An image from a handle: a file, bytes or pixels.
pub fn image(handle: impl Into<iced::widget::image::Handle>) -> Image {
    Image { inner: iced::widget::image(handle) }
}

/// A stack of layers, as libcosmic's `widget::Stack` names it.
pub type Stack<'a, M, T = Theme> = iced::widget::Stack<'a, M, T, Renderer>;

pub mod container {
    pub use iced::widget::container::*;
    pub use crate::style::ContainerStyle as Style;
}
