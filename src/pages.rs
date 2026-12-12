// SPDX-License-Identifier: GPL-3.0-only
//! The music pages: Listen Now, the Browse lists, the library, albums, artists
//! and playlists.

use std::sync::Arc;

use super::*;
use crate::catalog::{self, Album, AlbumKey, Group};
use crate::playlists::Song;

/// The side of a cover on a card.
const CARD: f32 = 150.0;
/// The width of the check mark column in select mode.
const CHECK_W: f32 = 28.0;
/// The picture inside a card, leaving the prototype's 6 px inset on each side.
const PICTURE: f32 = 138.0;
/// The side of the cover at the top of an album page.
const COVER: f32 = 138.0;
/// Cards on one shelf.
const SHELF: usize = 12;
/// Songs listed on a long page.
const LONG: usize = 200;
/// Albums on a shelf of albums.
const ALBUM_SHELF: usize = 60;

const NO_MUSIC: &str = "No music found yet. Put music in your Music folder, in folders named Artist/Album.";
const NO_TAGS: &str = "These lists come from the details inside your music files. Turn on \"Read titles, artists and albums from the files\" in Settings.";
const GONE: &str = "This is no longer in your library.";

/// Song list columns, as in the prototype: number, title, album, time, buttons.
/// Title takes the room left over; Album and Time can be dragged wider or
/// narrower from the edges in the heading.
const LEAD_W: f32 = 32.0;
const TRAIL_W: f32 = 68.0;
/// The Album and Time widths a new list starts with.
pub const SONG_COLUMNS: [u16; 2] = [200, 60];
const ALBUM_MIN: f32 = 48.0;
const ALBUM_MAX: f32 = 800.0;
const TIME_MIN: f32 = 40.0;
const TIME_MAX: f32 = 200.0;
/// The grab strip between two columns, which is also the gap between them.
const EDGE_W: f32 = 12.0;

/// Album and Time widths after dragging `edge` by `dx` pixels from where it
/// was when `start` were the widths. Edge 0 sits between Title and Album, so
/// moving it right narrows Album; edge 1 sits between Album and Time.
pub fn drag_columns(edge: usize, start: [u16; 2], dx: f32) -> [u16; 2] {
    let [album, time] = start.map(f32::from);
    let [album, time] = if edge == 0 {
        [(album - dx).clamp(ALBUM_MIN, ALBUM_MAX), time]
    } else {
        let moved = dx.clamp(time - TIME_MAX, time - TIME_MIN).clamp(ALBUM_MIN - album, ALBUM_MAX - album);
        [album + moved, time - moved]
    };
    [album, time].map(|w| w.round() as u16)
}

/// Album and Time widths as saved, kept within their limits in case the
/// settings file was edited by hand.
fn column_widths(saved: [u16; 2]) -> [f32; 2] {
    let [album, time] = saved.map(f32::from);
    [album.clamp(ALBUM_MIN, ALBUM_MAX), time.clamp(TIME_MIN, TIME_MAX)]
}

/// A column heading cut to one line.
fn heading_label<'a>(label: &'a str, width: Length) -> Element<'a, Message> {
    text::caption(label).width(width).ellipsize(ONE_LINE).into()
}

/// The strip between two column headings that drags the edge between them.
fn column_edge<'a>(edge: usize) -> Element<'a, Message> {
    let line = container(palette::vline()).height(Length::Fixed(14.0));
    let strip = container(line).center_x(Length::Fixed(EDGE_W)).center_y(Length::Fixed(20.0));
    lapin_ux_ui::a11y::hidden(
        widget::mouse_area(strip)
            .interaction(cosmic::iced::mouse::Interaction::ResizingHorizontally)
            .on_press(Message::ColumnGrab(edge)),
    )
}

/// The check mark column that select mode adds to a list, on the left of its rows.
fn check_cell<'a>(chosen: bool) -> Element<'a, Message> {
    container(text::body(if chosen { "✓" } else { "" })).width(Length::Fixed(CHECK_W)).into()
}

/// Column labels above a song list, lined up with the rows below.
fn song_heading<'a>(numbered: bool, select: bool, [album, time]: [f32; 2]) -> Element<'a, Message> {
    let mut labels = row::with_capacity(8).align_y(Alignment::Center);
    if select {
        labels = labels.push(widget::Space::new().width(Length::Fixed(CHECK_W)));
    }
    let labels = labels
        .push(container(text::caption(if numbered { "#" } else { "" })).width(Length::Fixed(LEAD_W)))
        .push(widget::Space::new().width(Length::Fixed(EDGE_W)))
        .push(heading_label("Title", Length::Fill))
        .push(column_edge(0))
        .push(heading_label("Album", Length::Fixed(album)))
        .push(column_edge(1))
        .push(heading_label("Time", Length::Fixed(time)));
    row::with_capacity(2)
        .spacing(4)
        .align_y(Alignment::Center)
        .push(container(labels).padding([4, 10]).width(Length::Fill).clip(true))
        .push(widget::Space::new().width(Length::Fixed(TRAIL_W)))
        .into()
}

/// A page opened on top of a sidebar section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    Album(AlbumKey),
    Artist(String),
    Genre(String),
    Year(u32),
    Composer(String),
    Folder(PathBuf),
    Playlist(u64),
    RecentlyPlayed,
    TopPicks,
}

impl From<&Track> for Song {
    fn from(t: &Track) -> Self {
        Song { title: t.title.clone(), artist: t.artist.clone(), target: t.path.to_string_lossy().into_owned(), video: t.kind == Kind::Video }
    }
}

impl From<&Item> for Song {
    fn from(i: &Item) -> Self {
        Song { title: i.title.clone(), artist: i.artist.clone(), target: i.target.clone(), video: i.kind == Kind::Video }
    }
}

impl From<&Song> for Item {
    fn from(s: &Song) -> Self {
        Item::new(s.title.clone(), s.artist.clone(), s.target.clone(), if s.video { Kind::Video } else { Kind::Audio })
    }
}

/// One line of the sidebar.
fn side_entry<'a>(icon_name: &'static str, label: String, selected: bool, message: Message) -> Element<'a, Message> {
    let glyph = crate::icons::icon(icon_name, 16).class(theme::Svg::custom(move |t| cosmic::widget::svg::Style {
        color: Some(if selected { t.cosmic().accent_color().into() } else { palette::dim() }),
    }));
    let content = row::with_capacity(2).spacing(10).align_y(Alignment::Center).push(glyph).push(text::body(label));
    button::custom(content).width(Length::Fill).padding([6, 12]).class(palette::nav(selected)).on_press(message).into()
}

pub(super) fn plural(n: usize, word: &str) -> String {
    if n == 1 { format!("1 {word}") } else { format!("{n} {word}s") }
}

/// A square with no picture: a gradient picked from its name, so one album keeps one look.
fn tile<'a>(seed: &str, side: f32, icon_name: &'static str, icon_size: u16) -> Element<'a, Message> {
    container(lapin_ux_ui::a11y::hidden(crate::icons::cover(icon_name, icon_size)))
        .width(Length::Fixed(side))
        .height(Length::Fixed(side))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .class(palette::cover(seed, 8.0))
        .into()
}

/// Cut a card's line short with "…" instead of wrapping it.
pub(crate) const ONE_LINE: cosmic::iced::core::text::Ellipsize = cosmic::iced::core::text::Ellipsize::End(cosmic::iced::core::text::EllipsizeHeightLimit::Lines(1));

/// A cover with two lines of text under it.
fn card<'a>(cover: Option<widget::image::Handle>, glyph: Option<&'static str>, title: String, sub: String, open: Message, menu: Message) -> Element<'a, Message> {
    card_chosen(cover, glyph, title, sub, open, menu, false)
}

/// Lets the tracks of a card be dragged to the queue: while the pointer is over it, a press drags them.
fn draggable<'a>(card: Element<'a, Message>, key: String, items: Arc<Vec<Item>>) -> Element<'a, Message> {
    widget::mouse_area(card).on_enter(Message::HoverItem(Some((key.clone(), items)))).on_exit(Message::LeaveItem(key)).into()
}

/// A card that can show it is the chosen one.
fn card_chosen<'a>(cover: Option<widget::image::Handle>, glyph: Option<&'static str>, title: String, sub: String, open: Message, menu: Message, chosen: bool) -> Element<'a, Message> {
    let picture: Element<'a, Message> = match cover {
        Some(h) => container(widget::image(h).width(Length::Fixed(PICTURE)).height(Length::Fixed(PICTURE)).border_radius([8.0; 4])).into(),
        // the gradient with the player's own glyph: a note, or the folder's
        None => tile(&title, PICTURE, glyph.unwrap_or("audio-x-generic-symbolic"), 48),
    };
    let face = column::with_capacity(3)
        .width(Length::Fixed(PICTURE))
        .push(container(picture).padding([0, 0, 6, 0]))
        .push(palette::strong(title).width(Length::Fixed(PICTURE)).ellipsize(ONE_LINE))
        .push(palette::caption(sub).width(Length::Fixed(PICTURE)).ellipsize(ONE_LINE));
    let class = if chosen { palette::row(false, true) } else { palette::card_button() };
    let button = button::custom(face).width(Length::Fixed(CARD)).padding(6).class(class).on_press(open);
    widget::mouse_area(button).on_right_press(menu).into()
}

/// Cards that wrap, filling the page.
fn grid<'a>(cards: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    scrollable(container(widget::flex_row(cards).row_spacing(16).column_spacing(16)).padding([4, 16, 16, 16])).height(Length::Fill).into()
}

/// A titled row of cards that scrolls sideways, with "See all" at its end.
fn shelf_row<'a>(title: &'static str, cards: Vec<Element<'a, Message>>, see_all: Option<Message>) -> Element<'a, Message> {
    let mut head = row::with_capacity(2).align_y(Alignment::Center).push(palette::h2(title).width(Length::Fill));
    if let Some(m) = see_all {
        head = head.push(button::text("See all").padding([4, 10]).class(palette::btn(false)).on_press(m));
    }
    let mut line = row::with_capacity(cards.len()).spacing(16);
    for c in cards {
        line = line.push(c);
    }
    column::with_capacity(2).spacing(8).push(head).push(scrollable::horizontal(container(line).padding([0, 0, 12, 0]))).into()
}

/// Shelves one under the other.
fn stack<'a>(parts: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    let mut col = column::with_capacity(parts.len()).spacing(16).padding([8, 16]);
    for p in parts {
        col = col.push(p);
    }
    scrollable(col).height(Length::Fill).into()
}

/// Play, Shuffle and Add to playlist for a set of songs.
fn play_actions<'a>(items: Arc<Vec<Item>>) -> Option<Element<'a, Message>> {
    if items.is_empty() {
        return None;
    }
    let songs: Vec<Song> = items.iter().map(Song::from).collect();
    Some(
        row::with_capacity(3)
            .spacing(8)
            .push(crate::palette::primary("Play").on_press(Message::PlayList(items.clone(), 0)))
            .push(crate::palette::plain("Shuffle").on_press(Message::PlayShuffled(items)))
            .push(crate::palette::plain("Add to playlist").on_press(Message::AddToPlaylist(songs)))
            .into(),
    )
}

impl App {
    // ---- moving around ----

    pub(super) fn show_section(&mut self, section: Section) {
        self.end_selection();
        self.pages.clear();
        self.confirm_delete = None;
        self.prefs.capturing = None;
        self.section = section;
        // the row under the pointer is gone; the next pointer move finds the new one
        self.hover_item = None;
    }

    pub(super) fn open_page(&mut self, page: Page) {
        self.end_selection();
        self.confirm_delete = None;
        // A playlist is picked in the sidebar, so it starts afresh.
        if matches!(page, Page::Playlist(_)) {
            self.pages.clear();
        }
        if self.pages.last() != Some(&page) {
            self.pages.push(page);
        }
    }

    pub(super) fn go_back(&mut self) {
        self.end_selection();
        self.confirm_delete = None;
        self.pages.pop();
    }

    // ---- playlists ----

    /// Applies a change and saves it. Playlists that could not be read are left
    /// alone.
    pub(super) fn change_playlists(&mut self, change: impl FnOnce(&mut playlists::Playlists) -> bool) {
        if self.playlists_error.is_some() {
            self.notice = Some("Your playlists could not be read, so changes are not saved. Fix or move playlists.json in the player's settings folder.".into());
            return;
        }
        if !change(&mut self.playlists) {
            return;
        }
        if let Err(e) = self.playlists.save(&playlists_path()) {
            self.notice = Some(format!("Your playlists could not be saved: {e}"));
        }
    }

    pub(super) fn add_to_playlist(&mut self, id: u64) {
        let Some(songs) = self.adding.take() else { return };
        let Some(name) = self.playlists.get(id).map(|p| p.name.clone()) else { return };
        self.notice = Some(format!("Added {} to {name}.", plural(songs.len(), "song")));
        self.change_playlists(|p| p.add(id, &songs));
    }

    /// Makes a playlist. Songs waiting to be added go into it, otherwise it
    /// opens, ready to be filled.
    pub(super) fn create_playlist(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        let mut made = None;
        self.change_playlists(|p| {
            made = Some(p.create(name));
            true
        });
        let Some(id) = made else {
            self.adding = None;
            return;
        };
        if self.adding.is_some() {
            self.add_to_playlist(id);
        } else {
            self.open_page(Page::Playlist(id));
        }
    }

    pub(super) fn rename_playlist(&mut self, id: u64, name: &str) {
        let name = name.trim();
        if !name.is_empty() {
            self.change_playlists(|p| p.rename(id, name));
        }
    }

    pub(super) fn delete_playlist(&mut self, id: u64) {
        self.confirm_delete = None;
        self.change_playlists(|p| p.remove(id));
        if self.playlists.get(id).is_none() {
            self.pages.retain(|p| *p != Page::Playlist(id));
        }
    }

    // ---- sidebar ----

    pub(super) fn sidebar(&self) -> Element<'_, Message> {
        let in_playlist = matches!(self.pages.first(), Some(Page::Playlist(_)));
        let entry = |s: Section| side_entry(s.icon(), s.label().to_string(), self.section == s && !in_playlist, Message::Show(s));
        let heading = |t: &'static str| container(palette::caption(t)).padding([8, 12, 2, 12]);
        let mut nav = column::with_capacity(20 + self.playlists.lists.len()).spacing(2);
        // the theme's magnifier and clear icons swapped for the player's own
        let mut search = text_input::search_input("Search", &self.search)
            .on_input(Message::Search)
            .leading_icon(container(crate::icons::icon("system-search-symbolic", 16)).padding(8).into())
            .style(palette::search_field());
        if !self.search.is_empty() {
            let clear = button::custom(crate::icons::icon("edit-clear-symbolic", 16)).padding(8).class(theme::Button::Icon).name("Clear the search").on_press(Message::Search(String::new()));
            search = search.trailing_icon(clear.into());
        }
        // the search stays above the list, so the list's scrollbar never covers it
        let search_row = container(search).padding([0, 0, 6, 0]);
        nav = nav.push(entry(Section::ListenNow));
        nav = nav.push(heading("Browse"));
        for s in [Section::Genres, Section::Years, Section::Composers, Section::Folders] {
            nav = nav.push(entry(s));
        }
        nav = nav.push(container(entry(Section::Radio)).padding([8, 0, 0, 0]));
        nav = nav.push(heading("Library"));
        for s in [Section::RecentlyAdded, Section::Artists, Section::Albums, Section::Songs, Section::Favourites, Section::Videos, Section::MadeForYou] {
            nav = nav.push(entry(s));
        }
        nav = nav.push(heading("Playlists"));
        for p in &self.playlists.lists {
            let open = self.pages.first() == Some(&Page::Playlist(p.id));
            nav = nav.push(side_entry("view-list-symbolic", p.name.clone(), open, Message::Open(Page::Playlist(p.id))));
        }
        nav = nav.push(side_entry("list-add-symbolic", "New playlist".to_string(), false, Message::NewPlaylist));
        let settings = container(entry(Section::Settings)).padding([8, 0, 0, 0]);
        let page = column::with_capacity(4).push(search_row).push(scrollable(nav).height(Length::Fill)).push(palette::line()).push(settings);
        container(lapin_ux_ui::a11y::group("Library", page)).width(Length::Fixed(230.0)).padding(8).into()
    }

    // ---- parts of a page ----

    /// A page title, with Back when the page was opened from another one.
    fn titled<'a>(&'a self, title: String, extra: Option<Element<'a, Message>>, content: Element<'a, Message>) -> Element<'a, Message> {
        let mut head = row::with_capacity(3).spacing(12).align_y(Alignment::Center);
        let root_playlist = self.pages.len() == 1 && matches!(self.pages[0], Page::Playlist(_));
        if !self.pages.is_empty() && !root_playlist {
            head = head.push(
                button::custom(crate::icons::icon("go-previous-symbolic", 16))
                    .padding(6)
                    .class(palette::flat())
                    .name("Back")
                    .on_press(Message::Back),
            );
        }
        head = head.push(palette::h1(title).width(Length::Fill));
        if let Some(extra) = extra {
            head = head.push(extra);
        }
        column::with_capacity(2).push(container(head).padding([12, 16, 4, 16])).push(content).height(Length::Fill).into()
    }

    pub(super) fn empty(&self, msg: &str) -> Element<'_, Message> {
        container(text::body(msg.to_string())).center(Length::Fill).into()
    }

    fn cover_of(&self, songs: &[usize]) -> Option<widget::image::Handle> {
        if !self.settings.show_covers {
            return None;
        }
        songs.iter().filter_map(|&i| self.tracks.get(i)).find_map(|t| t.path.parent().and_then(|d| self.covers.get(d))).cloned()
    }

    /// The album picture of the playing song, when it is in the library.
    pub(super) fn playing_cover(&self) -> Option<widget::image::Handle> {
        if self.on_radio() {
            return None;
        }
        let target = &self.playing.as_ref()?.target;
        let i = self.tracks.iter().position(|t| t.path.to_string_lossy() == target.as_str())?;
        self.cover_of(&[i])
    }

    fn tracks_at(&self, songs: &[usize]) -> Vec<&Track> {
        songs.iter().filter_map(|&i| self.tracks.get(i)).collect()
    }

    /// Whether any of these songs matches the search.
    fn shows(&self, songs: &[usize]) -> bool {
        songs.iter().filter_map(|&i| self.tracks.get(i)).any(|t| library::matches(t, &self.search))
    }

    fn items_of(&self, songs: &[usize]) -> Arc<Vec<Item>> {
        Arc::new(self.tracks_at(songs).into_iter().map(Item::from).collect())
    }

    /// An album card. `scope` names where it is shown, so the same album in two places is chosen separately.
    fn album_card<'a>(&'a self, album: &'a Album, scope: &str) -> Element<'a, Message> {
        let sub = if album.artist.is_empty() { plural(album.tracks.len(), "song") } else { album.artist.clone() };
        let page = Page::Album(album.key.clone());
        // quoted as a list, so a ':' inside a name cannot make two albums one key
        let fields = serde_json::to_string(&(&album.key.name, &album.key.artist, album.key.folder.display().to_string())).unwrap_or_default();
        let key = format!("album:{scope}:{fields}");
        let chosen = self.picked.as_deref() == Some(key.as_str());
        let items = self.items_of(&album.tracks);
        let card = card_chosen(self.cover_of(&album.tracks), None, album.key.name.clone(), sub, Message::PickOpen(key.clone(), page.clone()), Message::CardMenu(page), chosen);
        draggable(card, key, items)
    }

    fn artist_card<'a>(&'a self, artist: &'a Group) -> Element<'a, Message> {
        let page = Page::Artist(artist.name.clone());
        let key = format!("artist:{}", artist.name);
        let chosen = self.picked.as_deref() == Some(key.as_str());
        let items = self.items_of(&artist.tracks);
        let card = card_chosen(self.cover_of(&artist.tracks), None, artist.name.clone(), plural(artist.tracks.len(), "song"), Message::PickOpen(key.clone(), page.clone()), Message::CardMenu(page), chosen);
        draggable(card, key, items)
    }

    /// A card per song. Each plays the list from its own place.
    fn song_cards<'a>(&'a self, songs: &[usize], scope: &str) -> Vec<Element<'a, Message>> {
        let items = self.items_of(songs);
        self.tracks_at(songs)
            .into_iter()
            .enumerate()
            .map(|(i, t)| {
                let key = format!("card:{scope}:{}", items[i].target);
                let chosen = self.picked.as_deref() == Some(key.as_str());
                let single = Arc::new(vec![items[i].clone()]);
                let card = card_chosen(self.cover_of(&[songs[i]]), None, t.title.clone(), t.artist.clone(), Message::PickItem(key.clone(), items.clone(), i), Message::RowMenu(items[i].clone()), chosen);
                draggable(card, key, single)
            })
            .collect()
    }

    fn is_playing(&self, target: &str) -> bool {
        self.playing.as_ref().is_some_and(|p| p.target == target)
    }

    /// Songs as lines: number, title and artist, album, time, then the favourite
    /// and add buttons. Track numbers replace the row number on an album page.
    fn song_column<'a>(&'a self, tracks: &[&'a Track], numbered: bool, list: &str) -> Element<'a, Message> {
        let items: Arc<Vec<Item>> = Arc::new(tracks.iter().map(|&t| Item::from(t)).collect());
        let widths = column_widths(self.settings.song_columns);
        let [album_w, time_w] = widths;
        let mut col = column::with_capacity(tracks.len() + 1).spacing(2).push(song_heading(numbered, self.select_mode, widths));
        // which rows are chosen, looked up by name rather than searched for each row
        let chosen_now: std::collections::HashSet<&str> = self.selection.iter().flatten().map(|s| s.target.as_str()).collect();
        for (i, &t) in tracks.iter().enumerate() {
            let lead: Element<'a, Message> = if numbered {
                let n = if t.meta.number > 0 { t.meta.number as usize } else { i + 1 };
                container(text::body(n.to_string()).ellipsize(ONE_LINE)).width(Length::Fixed(LEAD_W)).into()
            } else {
                let kind = if t.kind == Kind::Video { "video-x-generic-symbolic" } else { "audio-x-generic-symbolic" };
                container(crate::icons::icon(kind, 16)).width(Length::Fixed(LEAD_W)).into()
            };
            let title = row::with_capacity(2)
                .spacing(6)
                .align_y(Alignment::Center)
                .push(text::body(t.title.clone()).ellipsize(ONE_LINE))
                .push(text::caption(t.artist.clone()).ellipsize(ONE_LINE));
            let time = if t.meta.duration > 0 { crate::fmt_time(f64::from(t.meta.duration)) } else { String::new() };
            let content = row::with_capacity(4)
                .spacing(EDGE_W)
                .align_y(Alignment::Center)
                .push(lead)
                .push(container(title).width(Length::Fill).clip(true))
                .push(text::caption(t.album.clone()).width(Length::Fixed(album_w)).ellipsize(ONE_LINE))
                .push(text::caption(time).width(Length::Fixed(time_w)).ellipsize(ONE_LINE));
            let key = t.path.to_string_lossy().into_owned();
            let fav = self.favourites.contains(&key);
            let target = items[i].target.clone();
            let pick = format!("{list}:{i}:{target}");
            let chosen = self.picked.as_deref() == Some(pick.as_str());
            let play = button::custom(container(content).clip(true)).width(Length::Fill).padding([6, 10]).class(palette::row(self.is_playing(&target), chosen)).on_press(Message::PickItem(pick.clone(), items.clone(), i));
            let play = cosmic::widget::mouse_area(play).on_enter(Message::HoverItem(Some((pick.clone(), Arc::new(vec![items[i].clone()]))))).on_exit(Message::LeaveItem(pick)).on_right_press(Message::RowMenu(items[i].clone()));
            let star = button::icon(crate::icons::get(if fav { "starred-symbolic" } else { "non-starred-symbolic" }))
                .name(if fav { "Remove from favourites" } else { "Add to favourites" })
                .on_press(Message::ToggleFavourite(key));
            let add = button::icon(crate::icons::get("list-add-symbolic")).name("Add to playlist").on_press(Message::AddToPlaylist(vec![Song::from(t)]));
            let trail = row::with_capacity(2).spacing(4).align_y(Alignment::Center).push(star).push(add);
            let mut line = row::with_capacity(3).spacing(4).align_y(Alignment::Center);
            if self.select_mode {
                line = line.push(check_cell(chosen_now.contains(items[i].target.as_str())));
            }
            col = col.push(line.push(play).push(container(trail).width(Length::Fixed(TRAIL_W))));
        }
        col.into()
    }

    pub(super) fn track_rows<'a>(&'a self, list: &'static str, tracks: Vec<&'a Track>) -> Element<'a, Message> {
        if tracks.is_empty() {
            return self.empty(if self.scanning { "Looking for your music and videos..." } else { "Nothing here yet. Put music in your Music folder or videos in Videos, or use File > Open." });
        }
        scrollable(container(self.song_column(&tracks, false, list)).padding([0, 16])).height(Length::Fill).into()
    }

    pub(super) fn visible_tracks(&self, kind: Kind) -> Vec<&Track> {
        self.tracks.iter().filter(|t| t.kind == kind && library::matches(t, &self.search)).collect()
    }

    /// The songs the page on screen lists, in its order: what Select all picks.
    /// Pages that show cards or stations list none.
    pub(super) fn shown_songs(&self) -> Vec<Song> {
        match self.pages.last() {
            // the rows on a folder page are its own songs; the songs below are behind its folder cards
            Some(Page::Folder(dir)) => self.tracks_at(&catalog::folder(&self.tracks, dir).1).into_iter().map(Song::from).collect(),
            Some(page) => self.songs_of(page),
            None => {
                let tracks = match self.section {
                    Section::Songs => self.visible_tracks(Kind::Audio),
                    Section::Favourites => self.favourite_tracks(),
                    Section::Videos if !self.video_on => self.visible_tracks(Kind::Video),
                    _ => Vec::new(),
                };
                tracks.into_iter().map(Song::from).collect()
            }
        }
    }

    /// The songs a page lists, in its order.
    pub(super) fn songs_of(&self, page: &Page) -> Vec<Song> {
        let numbers = match page {
            Page::Album(key) => self.catalog.album(key).map(|a| a.tracks.clone()),
            Page::Artist(name) => catalog::group(&self.catalog.artists, name).map(|g| g.tracks.clone()),
            Page::Genre(name) => catalog::group(&self.catalog.genres, name).map(|g| g.tracks.clone()),
            Page::Year(year) => catalog::group(&self.catalog.years, &year.to_string()).map(|g| g.tracks.clone()),
            Page::Composer(name) => catalog::group(&self.catalog.composers, name).map(|g| g.tracks.clone()),
            // as the folder page's Play does: the songs below it, in subfolders too
            Page::Folder(dir) => Some(catalog::under(&self.tracks, dir)),
            Page::Playlist(id) => return self.playlists.get(*id).map(|p| p.songs.clone()).unwrap_or_default(),
            Page::RecentlyPlayed => Some(catalog::recently_played(&self.tracks, &self.played)),
            Page::TopPicks => Some(self.top_picks(LONG)),
        };
        self.tracks_at(&numbers.unwrap_or_default()).into_iter().map(Song::from).collect()
    }

    fn favourite_tracks(&self) -> Vec<&Track> {
        self.visible_tracks(Kind::Audio).into_iter().filter(|t| self.favourites.contains(t.path.to_string_lossy().as_ref())).collect()
    }

    /// The most played songs, most played first.
    fn top_picks(&self, n: usize) -> Vec<usize> {
        let count = |t: &Track| self.plays.get(t.path.to_string_lossy().as_ref()).copied().unwrap_or(0);
        let mut songs: Vec<(u32, usize)> = self.tracks.iter().enumerate().filter(|(_, t)| t.kind == Kind::Audio).map(|(i, t)| (count(t), i)).filter(|(c, _)| *c > 0).collect();
        songs.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        songs.into_iter().take(n).map(|(_, i)| i).collect()
    }

    /// A list of songs on a page, cut short when it is very long.
    fn limited<'a>(&'a self, songs: &[usize], numbered: bool, list: &str) -> Element<'a, Message> {
        let shown = self.tracks_at(&songs[..songs.len().min(LONG)]);
        let list_column = self.song_column(&shown, numbered, list);
        if songs.len() <= LONG {
            return list_column;
        }
        column::with_capacity(2)
            .spacing(8)
            .push(list_column)
            .push(text::caption(format!("Showing the first {LONG} of {} songs. Play includes every song.", songs.len())))
            .into()
    }

    // ---- sections ----

    /// The sidebar sections that are about music.
    pub(super) fn library_section(&self) -> Element<'_, Message> {
        let title = self.section.label().to_string();
        match self.section {
            Section::ListenNow => self.listen_now(),
            Section::Genres => self.groups(title, &self.catalog.genres, |g| Page::Genre(g.name.clone())),
            Section::Years => self.groups(title, &self.catalog.years, |g| Page::Year(g.name.parse().unwrap_or(0))),
            Section::Composers => self.groups(title, &self.catalog.composers, |g| Page::Composer(g.name.clone())),
            Section::Folders => self.titled(title, None, self.library_folders()),
            Section::RecentlyAdded => self.titled(title, Some(self.select_button()), self.recently_added()),
            Section::Artists => {
                let cards: Vec<_> = self.catalog.artists.iter().filter(|a| self.shows(&a.tracks)).map(|a| self.artist_card(a)).collect();
                self.titled(title, None, self.cards_or_empty(cards))
            }
            Section::Albums => {
                let cards: Vec<_> = self.catalog.albums.iter().filter(|a| self.shows(&a.tracks)).map(|a| self.album_card(a, "all-albums")).collect();
                self.titled(title, None, self.cards_or_empty(cards))
            }
            Section::Songs => self.titled(title, Some(self.select_button()), self.track_rows("songs", self.visible_tracks(Kind::Audio))),
            Section::Favourites => self.titled(title, Some(self.select_button()), self.track_rows("favourites", self.favourite_tracks())),
            // The others draw their own pages.
            _ => self.empty(""),
        }
    }

    fn cards_or_empty<'a>(&'a self, cards: Vec<Element<'a, Message>>) -> Element<'a, Message> {
        if cards.is_empty() {
            return self.empty(if self.scanning { "Looking for your music..." } else { NO_MUSIC });
        }
        grid(cards)
    }

    /// Genres, years and composers, which only the files themselves know.
    fn groups<'a>(&'a self, title: String, groups: &'a [Group], page: impl Fn(&Group) -> Page) -> Element<'a, Message> {
        let content = if !self.settings.use_tags {
            self.empty(NO_TAGS)
        } else {
            let cards: Vec<_> = groups
                .iter()
                .filter(|g| self.shows(&g.tracks))
                .map(|g| {
                    let key = format!("group:{}", g.name);
                    let chosen = self.picked.as_deref() == Some(key.as_str());
                    let items = self.items_of(&g.tracks);
                    let card = card_chosen(self.cover_of(&g.tracks), None, g.name.clone(), plural(g.tracks.len(), "song"), Message::PickOpen(key.clone(), page(g)), Message::CardMenu(page(g)), chosen);
                    draggable(card, key, items)
                })
                .collect();
            if cards.is_empty() {
                self.empty(if self.scanning { "Looking for your music..." } else { "None of your music says yet." })
            } else {
                grid(cards)
            }
        };
        self.titled(title, None, content)
    }

    fn folder_card<'a>(&'a self, dir: &Path, name: String, songs: usize) -> Element<'a, Message> {
        let page = Page::Folder(dir.to_path_buf());
        let key = format!("folder:{}", dir.display());
        let items = self.items_of(&catalog::under(&self.tracks, dir));
        let chosen = self.picked.as_deref() == Some(key.as_str());
        let card = card_chosen(None, Some("folder-symbolic"), name, plural(songs, "song"), Message::PickOpen(key.clone(), page.clone()), Message::CardMenu(page), chosen);
        draggable(card, key, items)
    }

    fn library_folders(&self) -> Element<'_, Message> {
        let cards: Vec<Element<'_, Message>> = self
            .settings
            .roots()
            .iter()
            .map(|dir| (dir.clone(), catalog::under(&self.tracks, dir).len()))
            .filter(|(_, n)| *n > 0)
            .map(|(dir, n)| self.folder_card(&dir, dir.file_name().map_or_else(|| dir.display().to_string(), |f| f.to_string_lossy().into_owned()), n))
            .collect();
        self.cards_or_empty(cards)
    }

    fn recently_added(&self) -> Element<'_, Message> {
        let albums: Vec<_> = self.catalog.recent_albums().into_iter().filter(|a| self.shows(&a.tracks)).take(ALBUM_SHELF).map(|a| self.album_card(a, "recent-shelf")).collect();
        let songs: Vec<usize> = self.catalog.recent.iter().copied().filter(|&i| self.tracks.get(i).is_some_and(|t| library::matches(t, &self.search))).take(LONG).collect();
        let mut parts = Vec::with_capacity(2);
        if !albums.is_empty() {
            parts.push(shelf_row("Albums", albums, None));
        }
        if !songs.is_empty() {
            parts.push(column::with_capacity(2).spacing(8).push(palette::h2("Songs")).push(self.song_column(&self.tracks_at(&songs), false, "recent")).into());
        }
        if parts.is_empty() {
            return self.empty(if self.scanning { "Looking for your music..." } else { NO_MUSIC });
        }
        stack(parts)
    }

    fn listen_now(&self) -> Element<'_, Message> {
        let mut parts: Vec<Element<'_, Message>> = Vec::new();
        let favourites: Vec<_> = self.stations.iter().enumerate().filter(|(_, s)| s.favourite).collect();
        if !favourites.is_empty() {
            let mut col = column::with_capacity(favourites.len() + 1).spacing(2).push(palette::h2("Favourite stations"));
            for (i, s) in favourites {
                col = col.push(widget::mouse_area(side_entry("network-wireless-symbolic", s.name.clone(), false, Message::PlayStation(i))).on_right_press(Message::StationMenu(i, false)));
            }
            parts.push(col.into());
        }
        let top = self.top_picks(SHELF);
        if !top.is_empty() {
            parts.push(shelf_row("Top Picks", self.song_cards(&top, "top-picks"), Some(Message::Open(Page::TopPicks))));
        }
        let mut played = catalog::recently_played(&self.tracks, &self.played);
        played.truncate(SHELF);
        if !played.is_empty() {
            parts.push(shelf_row("Recently Played", self.song_cards(&played, "recently-played"), Some(Message::Open(Page::RecentlyPlayed))));
        }
        let albums: Vec<_> = self.catalog.recent_albums().into_iter().take(SHELF).map(|a| self.album_card(a, "listen-now-albums")).collect();
        let added = if albums.is_empty() { self.song_cards(&self.catalog.recent[..self.catalog.recent.len().min(SHELF)], "listen-now-songs") } else { albums };
        if !added.is_empty() {
            parts.push(shelf_row("Recently Added", added, Some(Message::Show(Section::RecentlyAdded))));
        }
        let content = if parts.is_empty() {
            self.empty(if self.scanning { "Looking for your music..." } else { "Welcome. Put music in your Music folder, add a radio station, or use File > Open." })
        } else {
            stack(parts)
        };
        let settings = button::icon(crate::icons::get("preferences-system-symbolic")).name("Settings").on_press(Message::Show(Section::Settings));
        self.titled("Listen Now".to_string(), Some(settings.into()), content)
    }

    // ---- pages ----

    pub(super) fn page_view<'a>(&'a self, page: &'a Page) -> Element<'a, Message> {
        match page {
            Page::Album(key) => match self.catalog.album(key) {
                Some(album) => self.album_page(album),
                None => self.gone(key.name.clone()),
            },
            Page::Artist(name) => match catalog::group(&self.catalog.artists, name) {
                Some(g) => self.group_page(g, true, "artist"),
                None => self.gone(name.clone()),
            },
            Page::Genre(name) => match catalog::group(&self.catalog.genres, name) {
                Some(g) => self.group_page(g, true, "genre"),
                None => self.gone(name.clone()),
            },
            Page::Year(year) => match catalog::group(&self.catalog.years, &year.to_string()) {
                Some(g) => self.group_page(g, true, "year"),
                None => self.gone(year.to_string()),
            },
            Page::Composer(name) => match catalog::group(&self.catalog.composers, name) {
                Some(g) => self.group_page(g, false, "composer"),
                None => self.gone(name.clone()),
            },
            Page::Folder(dir) => self.folder_page(dir),
            Page::Playlist(id) => self.playlist_page(*id),
            Page::RecentlyPlayed => self.song_page("Recently Played", catalog::recently_played(&self.tracks, &self.played)),
            Page::TopPicks => self.song_page("Top Picks", self.top_picks(usize::MAX)),
        }
    }

    fn gone(&self, title: String) -> Element<'_, Message> {
        self.titled(title, None, self.empty(GONE))
    }

    fn album_page<'a>(&'a self, album: &'a Album) -> Element<'a, Message> {
        let picture: Element<'a, Message> = match self.cover_of(&album.tracks) {
            Some(h) => container(widget::image(h).width(Length::Fixed(COVER)).height(Length::Fixed(COVER))).class(palette::card()).into(),
            None => tile(&album.key.name, COVER, "media-optical-symbolic", 64),
        };
        let mut about = column::with_capacity(3).spacing(8);
        if catalog::group(&self.catalog.artists, &album.artist).is_some() {
            about = about.push(button::text(album.artist.clone()).on_press(Message::Open(Page::Artist(album.artist.clone()))));
        } else if !album.artist.is_empty() {
            // "Various artists", or an album artist no song is filed under
            about = about.push(text::body(album.artist.clone()));
        }
        let count = plural(album.tracks.len(), "song");
        about = about.push(text::body(if album.year > 0 { format!("{} · {count}", album.year) } else { count }));
        if let Some(actions) = play_actions(self.items_of(&album.tracks)) {
            about = about.push(actions);
        }
        let head = row::with_capacity(2).spacing(16).push(picture).push(about);
        let parts = vec![head.into(), self.limited(&album.tracks, true, &format!("album:{}:{}:{}", album.key.name, album.key.artist, album.key.folder.display()))];
        self.titled(album.key.name.clone(), Some(self.select_button()), stack(parts))
    }

    /// An artist, genre, year or composer: their albums and songs.
    fn group_page<'a>(&'a self, group: &'a Group, with_albums: bool, kind: &str) -> Element<'a, Message> {
        let mut parts: Vec<Element<'a, Message>> = Vec::with_capacity(3);
        parts.extend(play_actions(self.items_of(&group.tracks)));
        if with_albums {
            let albums: Vec<_> = self.catalog.albums_with(&group.tracks).into_iter().take(ALBUM_SHELF).map(|a| self.album_card(a, "group-albums")).collect();
            if !albums.is_empty() {
                parts.push(shelf_row("Albums", albums, None));
            }
        }
        parts.push(self.limited(&group.tracks, false, &format!("{kind}:{}", group.name)));
        self.titled(group.name.clone(), Some(self.select_button()), stack(parts))
    }

    fn folder_page<'a>(&'a self, dir: &'a Path) -> Element<'a, Message> {
        let (folders, songs) = catalog::folder(&self.tracks, dir);
        let name = |d: &Path| d.file_name().map_or_else(|| d.display().to_string(), |f| f.to_string_lossy().into_owned());
        if folders.is_empty() && songs.is_empty() {
            return self.gone(name(dir));
        }
        let mut parts: Vec<Element<'a, Message>> = Vec::with_capacity(3);
        parts.extend(play_actions(self.items_of(&catalog::under(&self.tracks, dir))));
        if !folders.is_empty() {
            let cards = folders.iter().map(|(d, n)| self.folder_card(d, name(d), *n)).collect();
            parts.push(widget::flex_row(cards).row_spacing(16).column_spacing(16).into());
        }
        if !songs.is_empty() {
            parts.push(self.limited(&songs, false, &format!("folder:{}", dir.display())));
        }
        self.titled(name(dir), Some(self.select_button()), stack(parts))
    }

    fn song_page<'a>(&'a self, title: &'static str, songs: Vec<usize>) -> Element<'a, Message> {
        let content = if songs.is_empty() {
            self.empty("Nothing has been played yet.")
        } else {
            let mut parts: Vec<Element<'a, Message>> = Vec::with_capacity(2);
            parts.extend(play_actions(self.items_of(&songs)));
            parts.push(self.limited(&songs, false, &format!("songs:{title}")));
            stack(parts)
        };
        self.titled(title.to_string(), Some(self.select_button()), content)
    }

    fn playlist_page(&self, id: u64) -> Element<'_, Message> {
        let Some(list) = self.playlists.get(id) else {
            return self.titled("Playlist".to_string(), None, self.empty("This playlist is gone."));
        };
        let items: Arc<Vec<Item>> = Arc::new(list.songs.iter().map(Item::from).collect());
        let mut actions = row::with_capacity(4).spacing(8);
        if !items.is_empty() {
            actions = actions
                .push(crate::palette::primary("Play").on_press(Message::PlayList(items.clone(), 0)))
                .push(crate::palette::plain("Shuffle").on_press(Message::PlayShuffled(items.clone())));
        }
        actions = actions
            .push(crate::palette::plain("Rename").on_press(Message::RenamePlaylist(id)))
            .push(crate::palette::plain("Delete").on_press(Message::AskDeletePlaylist(id)));
        let mut parts: Vec<Element<'_, Message>> = vec![actions.into()];
        if self.confirm_delete == Some(id) {
            parts.push(
                row::with_capacity(3)
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(text::body("Delete this playlist? Your files are not removed."))
                    .push(button::destructive("Delete").on_press(Message::DeletePlaylist(id)))
                    .push(crate::palette::plain("Keep").on_press(Message::KeepPlaylist))
                    .into(),
            );
        }
        if list.songs.is_empty() {
            parts.push(text::body("This playlist is empty. Use \"Add to playlist\" beside any song.").into());
        } else {
            let mut col = column::with_capacity(list.songs.len()).spacing(2);
            let last = list.songs.len() - 1;
            for (i, song) in list.songs.iter().enumerate() {
                let content = row::with_capacity(3)
                    .spacing(12)
                    .align_y(Alignment::Center)
                    .push(crate::icons::icon(if song.video { "video-x-generic-symbolic" } else { "audio-x-generic-symbolic" }, 16))
                    .push(text::body(song.title.clone()).width(Length::FillPortion(3)))
                    .push(text::caption(song.artist.clone()).width(Length::FillPortion(2)));
                let target = items[i].target.clone();
                let key = format!("playlist:{id}:{i}:{target}");
                let chosen = self.picked.as_deref() == Some(key.as_str());
                let play = button::custom(content).width(Length::Fill).padding([6, 12]).class(palette::row(self.is_playing(&target), chosen)).on_press(Message::PickItem(key.clone(), items.clone(), i));
                let play = cosmic::widget::mouse_area(play).on_enter(Message::HoverItem(Some((key.clone(), Arc::new(vec![items[i].clone()]))))).on_exit(Message::LeaveItem(key)).on_right_press(Message::RowMenu(items[i].clone()));
                let up = button::icon(crate::icons::get("go-up-symbolic")).name("Move up").on_press_maybe((i > 0).then_some(Message::MoveSong(id, i, true)));
                let down = button::icon(crate::icons::get("go-down-symbolic")).name("Move down").on_press_maybe((i < last).then_some(Message::MoveSong(id, i, false)));
                let remove = button::icon(crate::icons::get("list-remove-symbolic")).name("Remove from playlist").on_press(Message::RemoveSong(id, i));
                let mut line = row::with_capacity(5).spacing(4).align_y(Alignment::Center);
                if self.select_mode {
                    line = line.push(check_cell(self.selection.iter().flatten().any(|s| s.target == items[i].target)));
                }
                col = col.push(line.push(play).push(up).push(down).push(remove));
            }
            parts.push(col.into());
        }
        self.titled(list.name.clone(), Some(self.select_button()), stack(parts))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_name_gets_the_same_tint() {
        assert_eq!(palette::cover_colours("Kind of Blue"), palette::cover_colours("Kind of Blue"));
    }

    #[test]
    fn different_names_usually_get_different_tints() {
        assert_ne!(palette::cover_colours("Kind of Blue"), palette::cover_colours("Abbey Road"));
    }

    #[test]
    fn tints_are_valid_colours() {
        for name in ["", "a", "Unknown artist", "日本語"] {
            let (top, bottom) = palette::cover_colours(name);
            for channel in [top.r, top.g, top.b, bottom.r, bottom.g, bottom.b] {
                assert!((0.0..=1.0).contains(&channel), "{name}: {channel}");
            }
        }
    }

    #[test]
    fn column_edges_drag_within_limits() {
        // edge 0 moves Album's left side: right is narrower
        assert_eq!(drag_columns(0, [200, 60], 50.0), [150, 60]);
        assert_eq!(drag_columns(0, [200, 60], 1000.0), [48, 60]);
        // edge 1 trades width between Album and Time
        assert_eq!(drag_columns(1, [200, 60], 30.0), [220, 40]);
        assert_eq!(drag_columns(1, [200, 60], -100.0), [100, 160]);
        assert_eq!(drag_columns(1, [60, 60], -100.0), [48, 72]);
    }
}
