// SPDX-License-Identifier: GPL-3.0-only
//! One line of text cut short with "…" where it does not fit its box.
//! libcosmic's text does this itself; upstream iced has no ellipsis, so here
//! the line is measured and shortened before it is laid out.

use std::borrow::Cow;

use iced::advanced::text::{self as core_text, paragraph, Paragraph as _};
use iced::advanced::widget::{text as widget_text, tree, Tree};
use iced::advanced::{layout, mouse, renderer, Layout, Widget};
use iced::{alignment, Font, Length, Pixels, Rectangle, Size};

use crate::theme::{self, Theme};
use crate::Renderer;

type Paragraph = <Renderer as core_text::Renderer>::Paragraph;

pub(crate) struct Ellipsized<'a> {
    pub content: Cow<'a, str>,
    pub size: Option<Pixels>,
    pub font: Option<Font>,
    pub width: Length,
    pub height: Length,
    pub align_x: core_text::Alignment,
    pub align_y: alignment::Vertical,
    pub class: Option<theme::Text>,
}

#[derive(Default)]
struct State {
    paragraph: paragraph::Plain<Paragraph>,
    fitted: Option<Fitted>,
}

/// The last shortening, kept so that an unchanged line is not measured again.
struct Fitted {
    content: String,
    width: f32,
    size: Pixels,
    font: Font,
    shown: String,
}

/// The width of `content` set on one line.
fn measure(content: &str, size: Pixels, font: Font) -> f32 {
    Paragraph::with_text(core_text::Text {
        content,
        bounds: Size::INFINITE,
        size,
        line_height: core_text::LineHeight::default(),
        font,
        align_x: core_text::Alignment::Default,
        align_y: alignment::Vertical::Top,
        shaping: core_text::Shaping::default(),
        wrapping: core_text::Wrapping::None,
    })
    .min_bounds()
    .width
}

/// `content` when it fits in `width`; otherwise as much of its start as fits
/// with "…" after it, or nothing when not even that fits.
fn fit(content: &str, width: f32, measure: impl Fn(&str) -> f32) -> String {
    let line = content.replace(['\r', '\n'], " ");
    // a hair of slack, so a box sized to its own text is not cut by rounding
    let fits = |s: &str| measure(s) <= width + 0.5;
    if fits(&line) {
        return line;
    }
    let ends: Vec<usize> = line.char_indices().map(|(at, _)| at).collect();
    let cut = |kept: usize| format!("{}…", line[..ends[kept]].trim_end());
    if ends.is_empty() || !fits(&cut(0)) {
        return String::new();
    }
    // the most characters that still fit, found by halving
    let (mut low, mut high) = (0, ends.len() - 1);
    while low < high {
        let middle = (low + high).div_ceil(2);
        if fits(&cut(middle)) {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    cut(low)
}

impl<M> Widget<M, Theme, Renderer> for Ellipsized<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let state = tree.state.downcast_mut::<State>();
        let size = self.size.unwrap_or_else(|| core_text::Renderer::default_size(renderer));
        let font = self.font.unwrap_or_else(|| core_text::Renderer::default_font(renderer));
        let width = limits.width(self.width).max().width;
        let known = state.fitted.as_ref().is_some_and(|f| f.content == self.content && f.width == width && f.size == size && f.font == font);
        if !known {
            let shown = fit(&self.content, width, |s| measure(s, size, font));
            state.fitted = Some(Fitted { content: self.content.to_string(), width, size, font, shown });
        }
        let shown = state.fitted.as_ref().map_or("", |f| f.shown.as_str());
        widget_text::layout(
            &mut state.paragraph,
            renderer,
            limits,
            shown,
            widget_text::Format {
                width: self.width,
                height: self.height,
                size: Some(size),
                font: Some(font),
                line_height: core_text::LineHeight::default(),
                align_x: self.align_x,
                align_y: self.align_y,
                shaping: core_text::Shaping::default(),
                wrapping: core_text::Wrapping::None,
            },
        )
    }

    fn draw(&self, tree: &Tree, renderer: &mut Renderer, theme: &Theme, style: &renderer::Style, layout: Layout<'_>, _cursor: mouse::Cursor, viewport: &Rectangle) {
        let state = tree.state.downcast_ref::<State>();
        let appearance = widget_text::Style { color: self.class.and_then(|class| class.color(theme)) };
        widget_text::draw(renderer, style, layout.bounds(), state.paragraph.raw(), appearance, viewport);
    }
}

#[cfg(test)]
mod tests {
    use super::fit;

    // every character one unit wide
    fn measure(s: &str) -> f32 {
        s.chars().count() as f32
    }

    #[test]
    fn a_line_that_fits_is_left_alone() {
        assert_eq!(fit("The Show", 8.0, measure), "The Show");
    }

    #[test]
    fn a_long_line_ends_in_an_ellipsis_within_the_width() {
        assert_eq!(fit("The Show, The After Party", 10.0, measure), "The Show,…");
        // no space before the mark
        assert_eq!(fit("The Show, The After Party", 5.0, measure), "The…");
        assert_eq!(fit("héllo wörld", 6.0, measure), "héllo…");
    }

    #[test]
    fn no_room_shows_nothing() {
        assert_eq!(fit("The Show", 0.0, measure), "");
        assert_eq!(fit("The Show", 1.0, measure), "…");
    }
}
