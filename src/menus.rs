// SPDX-License-Identifier: GPL-3.0-only
//! The menu bar and the video's right-click menu. libcosmic's menu widgets give
//! screen readers nothing, so the menus are named buttons laid over the window.
//! A submenu takes the place of its menu, with an item that leads back.

use cosmic::iced::{Point, Size};

use super::*;
use crate::playlists::Song;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MenuId {
    File,
    Edit,
    Media,
    View,
    Controls,
    Playlist,
    Window,
    Help,
    /// Opened by a right-click on the video, so it is not in the bar.
    Video,
    /// Opened by a right-click on a track row, so it is not in the bar.
    Track,
    /// Opened by a right-click on a card, for the songs behind it.
    Card,
    /// Opened by a right-click on a station.
    Station,
}

impl MenuId {
    const BAR: [MenuId; 8] = [MenuId::File, MenuId::Edit, MenuId::Media, MenuId::View, MenuId::Controls, MenuId::Playlist, MenuId::Window, MenuId::Help];

    /// The menus a right-click opens, which are not in the bar.
    fn is_context(self) -> bool {
        matches!(self, MenuId::Video | MenuId::Track | MenuId::Card | MenuId::Station)
    }

    fn label(self) -> &'static str {
        match self {
            MenuId::File => "File",
            MenuId::Edit => "Edit",
            MenuId::Media => "Media",
            MenuId::View => "View",
            MenuId::Controls => "Controls",
            MenuId::Playlist => "Playlist",
            MenuId::Window => "Window",
            MenuId::Help => "Help",
            MenuId::Video => "Video",
            MenuId::Track => "Track",
            MenuId::Card => "Card",
            MenuId::Station => "Station",
        }
    }

    /// Width of the button in the bar, so its menu can open right under it.
    fn width(self) -> f32 {
        match self {
            MenuId::File => 44.0,
            MenuId::Edit => 46.0,
            MenuId::View => 52.0,
            MenuId::Help => 50.0,
            MenuId::Media => 60.0,
            MenuId::Playlist => 72.0,
            MenuId::Window => 74.0,
            MenuId::Controls => 78.0,
            MenuId::Video | MenuId::Track | MenuId::Card | MenuId::Station => 0.0,
        }
    }
}

const BAR_PADDING: f32 = 8.0;
const BAR_GAP: f32 = 2.0;
const MENU_WIDTH: f32 = 300.0;

fn menu_left(id: MenuId) -> f32 {
    BAR_PADDING + MenuId::BAR.iter().take_while(|m| **m != id).map(|m| m.width() + BAR_GAP).sum::<f32>()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sub {
    Disc,
    Recent,
    Chapters,
    Speed,
    Sync,
    Playback,
    Audio,
    Subtitles,
    Video,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Menu {
    pub id: MenuId,
    pub sub: Option<Sub>,
}

enum Entry {
    /// `msg` is `None` for an item that cannot be used right now.
    Item { label: String, msg: Option<Message>, checked: bool },
    Open { label: &'static str, sub: Sub, enabled: bool },
    Line,
}

fn item(label: impl Into<String>, msg: Message) -> Entry {
    Entry::Item { label: label.into(), msg: Some(msg), checked: false }
}

fn action(label: impl Into<String>, action: Action) -> Entry {
    item(label, Message::Do(action))
}

fn when(enabled: bool, label: impl Into<String>, msg: Message) -> Entry {
    Entry::Item { label: label.into(), msg: enabled.then_some(msg), checked: false }
}

fn check(enabled: bool, checked: bool, label: impl Into<String>, msg: Message) -> Entry {
    Entry::Item { label: label.into(), msg: enabled.then_some(msg), checked }
}

fn open(label: &'static str, sub: Sub, enabled: bool) -> Entry {
    Entry::Open { label, sub, enabled }
}

/// A disc or device mpv can play, by the address it knows it by.
const SOURCES: [(&str, &str, Kind); 4] = [
    ("Audio CD", "cdda://", Kind::Audio),
    ("DVD", "dvd://", Kind::Video),
    ("Blu-ray disc", "bd://", Kind::Video),
    ("Camera", "av://v4l2:/dev/video0", Kind::Video),
];

const RECENT: usize = 10;

/// A time typed as seconds, minutes:seconds or hours:minutes:seconds.
pub(super) fn parse_time(text: &str) -> Option<f64> {
    let parts: Vec<&str> = text.trim().split(':').collect();
    if parts.len() > 3 {
        return None;
    }
    let mut total = 0.0;
    for (i, part) in parts.iter().enumerate() {
        let last = i + 1 == parts.len();
        // Only the seconds may have a fraction, and only digits are numbers here.
        if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit() || (last && c == '.')) {
            return None;
        }
        let value: f64 = part.parse().ok()?;
        if i > 0 && value >= 60.0 {
            return None;
        }
        total = total * 60.0 + value;
    }
    total.is_finite().then_some(total)
}

/// An address for a local path, as the file manager wants it.
#[cfg(unix)]
fn file_uri(path: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut uri = String::from("file://");
    for byte in path.as_os_str().as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => uri.push(char::from(*byte)),
            _ => uri.push_str(&format!("%{byte:02X}")),
        }
    }
    uri
}

/// Opens the file's folder in Explorer with the file selected. Explorer wants
/// the path in quotes after `/select,`, so the argument is passed as it is.
#[cfg(windows)]
pub(super) async fn show_in_folder(path: PathBuf) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("explorer")
        .raw_arg(format!("/select,\"{}\"", path.display()))
        .spawn();
}

/// Opens the file's folder in the file manager with the file selected, or just
/// the folder when no file manager answers.
#[cfg(unix)]
pub(super) async fn show_in_folder(path: PathBuf) {
    let uri = file_uri(&path);
    let shown = async {
        let bus = zbus::Connection::session().await?;
        bus.call_method(
            Some("org.freedesktop.FileManager1"),
            "/org/freedesktop/FileManager1",
            Some("org.freedesktop.FileManager1"),
            "ShowItems",
            &(vec![uri.as_str()], ""),
        )
        .await?;
        Ok::<(), zbus::Error>(())
    }
    .await;
    if shown.is_err()
        && let Some(dir) = path.parent()
        && let Ok(mut child) = tokio::process::Command::new("xdg-open").arg(dir).spawn()
    {
        let _ = child.wait().await;
    }
}

impl App {
    /// The path of the item on now, when it is a file on this computer.
    pub(super) fn local_file(&self) -> Option<PathBuf> {
        self.playing.as_ref().filter(|i| !i.stream).map(|i| PathBuf::from(&i.target))
    }

    /// What Play next and Play later act on: the selected songs, or else the
    /// songs shown on the page.
    pub(super) fn chosen_songs(&self) -> Vec<Song> {
        match &self.selection {
            Some(songs) => songs.clone(),
            None => self.shown_songs(),
        }
    }

    /// Puts songs right after the one playing, or at the end of the queue.
    pub(super) fn queue_songs(&mut self, songs: Vec<Song>, next: bool) {
        self.queue_items(songs.iter().map(Item::from).collect(), next);
    }

    /// Adds items to the queue: after the one playing when `next`, else at the
    /// end. With nothing playing they start at once.
    pub(super) fn queue_items(&mut self, items: Vec<Item>, next: bool) {
        if items.is_empty() {
            return;
        }
        if self.queue.is_empty() && self.playing.is_none() {
            self.play_list(items, 0);
            return;
        }
        let count = items.len();
        // after the one playing; when that one was trashed, before the item that follows it
        let at = match (next, self.detached, self.index) {
            (true, Some(d), _) => d.min(self.queue.len()),
            (true, None, i) => i.map_or(0, |i| i + 1).min(self.queue.len()),
            (false, _, _) => self.queue.len(),
        };
        // what comes next may change, so the song loaded ahead of time goes
        self.forget_preload();
        self.queue.splice(at..at, items);
        self.notice = Some(match (count, next) {
            (1, true) => "1 item will play next.".into(),
            (1, false) => "1 item was added to the queue.".into(),
            (n, true) => format!("{n} items will play next."),
            (n, false) => format!("{n} items were added to the queue."),
        });
    }

    fn recent(&self) -> Vec<(String, u64)> {
        let mut recent: Vec<(String, u64)> = self.played.iter().map(|(path, at)| (path.clone(), *at)).collect();
        recent.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        recent.truncate(RECENT);
        recent
    }

    /// Plays a file from the recent list.
    pub(super) fn play_recent(&mut self, path: &str) {
        let item = match self.tracks.iter().find(|t| t.path.to_string_lossy() == path) {
            Some(track) => Item::from(track),
            None => {
                let file = Path::new(path);
                let title = file.file_stem().map_or_else(|| path.to_string(), |n| n.to_string_lossy().into_owned());
                Item::new(title, String::new(), path.to_string(), library::kind_of(file).unwrap_or(Kind::Audio))
            }
        };
        self.play_list(vec![item], 0);
    }

    pub(super) fn open_source(&mut self, at: usize) {
        if let Some((name, target, kind)) = SOURCES.get(at) {
            self.play_list(vec![Item::new((*name).to_string(), String::new(), (*target).to_string(), *kind)], 0);
        }
    }

    // ---- what is in each menu ----

    fn menu_entries(&self, menu: Menu) -> Vec<Entry> {
        match menu.sub {
            Some(sub) => self.sub_entries(sub),
            None => self.root_entries(menu.id),
        }
    }

    fn root_entries(&self, id: MenuId) -> Vec<Entry> {
        use Entry::Line;
        let playing = self.playing.is_some();
        let video = self.video_on;
        let picture = video || self.now.has_video;
        let queue = !self.queue.is_empty();
        match id {
            MenuId::File => vec![
                action("Open file...", Action::Pick(pick::Job::File)),
                action("Open folder...", Action::Pick(pick::Job::Folder)),
                Line,
                action("Add a folder to the library...", Action::Pick(pick::Job::LibraryFolder)),
                action("Import stations...", Action::Pick(pick::Job::Stations)),
                when(!self.stations.is_empty(), "Export stations...", Message::Do(Action::Pick(pick::Job::SaveStations))),
                Line,
                action("Quit", Action::Quit),
            ],
            MenuId::Edit => {
                let mut list = vec![when(!self.shown_songs().is_empty(), "Select all", Message::SelectAll)];
                if let Some(pages::Page::Playlist(id)) = self.pages.last() {
                    list.push(item("Rename playlist...", Message::RenamePlaylist(*id)));
                    list.push(item("Delete playlist...", Message::AskDeletePlaylist(*id)));
                }
                list.extend([when(self.can_edit_tags(), "Tags and cover art...", Message::Info(info::Msg::Edit)), action("Add radio station...", Action::AddStation), Line, action("Preferences", Action::Show(Section::Settings))]);
                list
            }
            MenuId::Media => {
                let current = self.playing.as_ref().map(|i| vec![Song::from(i)]);
                vec![
                    action("Open file...", Action::Pick(pick::Job::File)),
                    action("Open folder...", Action::Pick(pick::Job::Folder)),
                    action("Open web address or stream...", Action::Prompt(Ask::Open)),
                    open("Open disc or device", Sub::Disc, true),
                    open("Recent files", Sub::Recent, !self.played.is_empty()),
                    Line,
                    when(playing, "Add to playlist...", Message::AddToPlaylist(current.unwrap_or_default())),
                    when(queue, "Save queue as playlist...", Message::Do(Action::Pick(pick::Job::SavePlaylist))),
                    Line,
                    when(self.can_show_info(), "Properties", Message::Info(info::Msg::Show)),
                    when(self.can_edit_tags(), "Tags and cover art...", Message::Info(info::Msg::Edit)),
                    when(self.local_file().is_some(), "Show in Explorer", Message::Do(Action::ShowInFolder)),
                ]
            }
            MenuId::View => vec![
                action("Library", Action::Show(Section::ListenNow)),
                when(playing, "Now playing", Message::Do(Action::NowPlaying)),
                action("Video", Action::Show(Section::Videos)),
                Line,
                check(true, self.mini, "Mini player", Message::Do(Action::ToggleMini)),
                check(picture, self.fullscreen, "Full screen", Message::Do(Action::Fullscreen)),
                when(picture, "Take a screenshot", Message::Do(Action::Screenshot)),
                Line,
                check(true, !self.hide_sidebar, "Show sidebar", Message::Do(Action::ToggleSidebar)),
                check(true, self.show_queue || self.inline_queue(), "Show queue", Message::Do(Action::ToggleQueue)),
                check(true, self.show_devices, "Output device", Message::Do(Action::ToggleDevices)),
                check(true, self.show_stats, "Statistics", Message::Info(info::Msg::ToggleStats)),
            ],
            MenuId::Controls => {
                let mut list = self.transport_entries();
                list.push(Line);
                list.extend(self.jump_entries());
                list.extend([
                    open("Chapters", Sub::Chapters, video && !self.chapters.is_empty()),
                    open("Speed", Sub::Speed, true),
                    check(video, self.loop_a && self.loop_b, video::loop_label(self.loop_a, self.loop_b), Message::AbLoop),
                    Line,
                    item(
                        match self.repeat {
                            Repeat::Off => "Repeat: off",
                            Repeat::All => "Repeat: all",
                            Repeat::One => "Repeat: one",
                        },
                        Message::Repeat,
                    ),
                    check(true, self.shuffle, "Shuffle", Message::Shuffle),
                    Line,
                    when(picture, "Next frame", Message::FrameStep(true)),
                    when(picture, "Previous frame", Message::FrameStep(false)),
                    Line,
                ]);
                list.extend(self.volume_entries());
                list.extend([
                    Line,
                    open("Audio track", Sub::Audio, video),
                    open("Subtitle track", Sub::Subtitles, video),
                    when(video, "Add subtitle file...", Message::Do(Action::Pick(pick::Job::Subtitles))),
                    open("Audio and subtitle delay", Sub::Sync, video),
                ]);
                list
            }
            MenuId::Playlist => {
                let current = self.chosen_songs();
                let any = !current.is_empty();
                let adding = self.selection.clone().or_else(|| self.playing.as_ref().map(|i| vec![Song::from(i)]));
                vec![
                    item("New playlist...", Message::NewPlaylist),
                    when(adding.is_some(), "Add to playlist...", Message::AddToPlaylist(adding.unwrap_or_default())),
                    action("Import playlist file...", Action::Pick(pick::Job::Playlist)),
                    when(queue, "Save queue as playlist...", Message::Do(Action::Pick(pick::Job::SavePlaylist))),
                    Line,
                    when(any, "Play next", Message::PlayNext),
                    when(any, "Play later", Message::PlayLater),
                    when(queue, "Clear queue", Message::Do(Action::ClearQueue)),
                ]
            }
            MenuId::Window => vec![
                action("Minimise", Action::Minimise),
                action("Maximise", Action::Maximise),
                check(true, self.mini, "Mini player", Message::Do(Action::ToggleMini)),
                check(picture, self.fullscreen, "Full screen", Message::Do(Action::Fullscreen)),
                action("Close", Action::Quit),
            ],
            MenuId::Help => vec![action("About Leapy", Action::About)],
            MenuId::Video => {
                let mut list = self.transport_entries();
                list.extend([
                    Line,
                    open("Playback", Sub::Playback, true),
                    open("Speed", Sub::Speed, true),
                    open("Chapters", Sub::Chapters, !self.chapters.is_empty()),
                    open("Audio", Sub::Audio, true),
                    open("Subtitles", Sub::Subtitles, true),
                    open("Video", Sub::Video, true),
                    when(picture, "Take a screenshot", Message::Do(Action::Screenshot)),
                    Line,
                    check(true, self.fullscreen, "Full screen", Message::Do(Action::Fullscreen)),
                    check(true, self.mini, "Mini player", Message::Do(Action::ToggleMini)),
                    check(true, self.show_queue || self.inline_queue(), "Show queue", Message::Do(Action::ToggleQueue)),
                    check(true, self.show_stats, "Statistics", Message::Info(info::Msg::ToggleStats)),
                    when(self.can_show_info(), "Properties", Message::Info(info::Msg::Show)),
                    when(self.local_file().is_some(), "Show in Explorer", Message::Do(Action::ShowInFolder)),
                ]);
                list
            }
            MenuId::Track => self.track_menu_entries(),
            MenuId::Card => self.card_menu_entries(),
            MenuId::Station => self.station_menu_entries(),
        }
    }

    /// The right-click menu for a track row. It acts on the selection, and each
    /// item is there only when it applies to that selection.
    fn track_menu_entries(&self) -> Vec<Entry> {
        use Entry::Line;
        let songs = self.chosen_songs();
        let mut groups: Vec<Vec<Entry>> = vec![vec![item("Play", Message::PlaySelection), item("Add to queue", Message::PlayLater)]];
        if !songs.is_empty() {
            let targets: Vec<String> = songs.iter().map(|s| s.target.clone()).collect();
            let all = songs.iter().all(|s| self.favourites.contains(&s.target));
            groups.push(vec![if all {
                item("Remove from favourites", Message::SetFavourites(targets, false))
            } else {
                item("Add to favourites", Message::SetFavourites(targets, true))
            }]);
        }
        if let [song] = songs.as_slice() {
            let mut one = Vec::new();
            if self.can_edit_tags() {
                one.push(item("Tags and cover art...", Message::Info(info::Msg::Edit)));
            }
            if !song.target.contains("://") {
                one.push(item("Show in folder", Message::ShowSelectedFolder));
            }
            if !one.is_empty() {
                groups.push(one);
            }
        }
        if matches!(self.pages.last(), Some(pages::Page::Playlist(_))) {
            groups.push(vec![item("Remove from playlist", Message::RemoveSelected)]);
        }
        // a station is not a file, so only files on this computer can go to the Trash
        if songs.iter().any(crate::is_local) {
            groups.push(vec![item("Move to Trash...", Message::AskTrash)]);
        }
        // a line between the groups, and none at the ends
        groups.into_iter().enumerate().flat_map(|(n, group)| (n > 0).then_some(Line).into_iter().chain(group)).collect()
    }

    /// The entries of a card's menu: its page, if it has one, and the songs behind it.
    fn card_menu_entries(&self) -> Vec<Entry> {
        use Entry::Line;
        let mut out = Vec::new();
        if let Some(page) = self.card_page.clone() {
            out.push(item("Open", Message::Open(page)));
            out.push(Line);
        }
        out.push(item("Play", Message::PlaySelection));
        out.push(item("Add to queue", Message::PlayLater));
        out.push(item("Add to playlist", Message::AddToPlaylist(self.chosen_songs())));
        out
    }

    /// The entries of a station's menu. Moving a station is offered only where
    /// the whole list is shown, as it is on the page itself.
    fn station_menu_entries(&self) -> Vec<Entry> {
        use Entry::Line;
        let Some((movable, url)) = self.station_menu.as_ref() else { return Vec::new() };
        let movable = *movable;
        // the station is found by its address, so a list that changed under the menu still names this one
        let Some(i) = self.stations.iter().position(|s| &s.url == url) else { return Vec::new() };
        let Some(s) = self.stations.get(i) else { return Vec::new() };
        let last = self.stations.len().saturating_sub(1);
        let mut out = vec![item("Play", Message::PlayStation(i)), Line];
        let fav = if s.favourite { "Remove from favourites" } else { "Add to favourites" };
        out.push(item(fav, Message::Radio(crate::radio_page::Msg::Favourite(i))));
        out.push(item("Edit station", Message::EditStation(i)));
        if movable {
            if i > 0 {
                out.push(item("Move up", Message::Radio(crate::radio_page::Msg::Move(i, true))));
            }
            if i < last {
                out.push(item("Move down", Message::Radio(crate::radio_page::Msg::Move(i, false))));
            }
        }
        out.push(Line);
        out.push(item("Delete station", Message::Radio(crate::radio_page::Msg::Delete(i))));
        out
    }

    /// Opens the Card menu for these songs. The songs become the selection, so
    /// Play, Add to queue and Add to playlist act on them.
    pub(super) fn open_card_menu(&mut self, songs: Vec<Song>, page: Option<pages::Page>) {
        if songs.is_empty() {
            return;
        }
        self.selection = Some(songs);
        self.anchor = None;
        self.card_page = page;
        self.menu_at = self.pointer;
        self.bar_menu = None;
        self.menu = Some(Menu { id: MenuId::Card, sub: None });
    }

    /// The right-click menu for a track, card or station, placed where the pointer was.
    pub(super) fn context_menu_layer(&self) -> Option<Element<'_, Message>> {
        let menu = self.menu.filter(|m| m.id.is_context() && m.id != MenuId::Video)?;
        let (left, top, bottom) = place(self.menu_at, self.window_size);
        let mut placed = container(self.menu_panel(menu)).width(Length::Fill).height(Length::Fill);
        placed = match bottom {
            Some(bottom) => placed.padding([0.0, 0.0, bottom, left]).align_y(Alignment::End),
            None => placed.padding([top, 0.0, 0.0, left]),
        };
        Some(cosmic::iced::widget::stack![backdrop(), placed].width(Length::Fill).height(Length::Fill).into())
    }

    /// Chooses rows the way file managers do. Outside select mode a click only
    /// picks the row. In select mode, or with Ctrl or Shift held, a click
    /// toggles the row, and Shift takes everything from the anchor to here.
    pub(super) fn choose_row(&mut self, items: &[Item], i: usize) {
        let song = song_of(&items[i]);
        let anchor = self.anchor.as_ref().and_then(|a| items.iter().position(|it| &it.target == a));
        let shift = self.modifiers.shift();
        if !(self.select_mode || self.modifiers.control() || shift) {
            self.selection = None;
            self.anchor = Some(items[i].target.clone());
            return;
        }
        self.select_mode = true;
        if let (true, Some(a)) = (shift, anchor) {
            let (lo, hi) = (a.min(i), a.max(i));
            self.selection = Some(items[lo..=hi].iter().map(song_of).collect());
            return;
        }
        let mut songs = self.selection.clone().unwrap_or_default();
        match songs.iter().position(|s| s.target == song.target) {
            Some(p) => {
                songs.remove(p);
            }
            None => songs.push(song),
        }
        self.selection = (!songs.is_empty()).then_some(songs);
        self.anchor = Some(items[i].target.clone());
    }

    /// Ends select mode and drops the selection.
    pub(super) fn end_selection(&mut self) {
        self.select_mode = false;
        self.confirm_trash = false;
        self.selection = None;
    }

    /// The Select button of a list, which starts or ends select mode.
    pub(super) fn select_button(&self) -> Element<'_, Message> {
        let label = if self.select_mode { "Done" } else { "Select" };
        crate::palette::plain(label).name(label).on_press(Message::ToggleSelect).into()
    }

    fn transport_entries(&self) -> Vec<Entry> {
        let playing = self.playing.is_some();
        let can_play = playing || !self.queue.is_empty();
        let label = if playing && !self.now.paused { "Pause" } else { "Play" };
        vec![
            when(can_play, label, Message::Do(Action::PlayPause)),
            when(playing, "Stop", Message::Do(Action::Stop)),
            when(can_play, "Previous", Message::Do(Action::Prev)),
            when(can_play, "Next", Message::Do(Action::Next)),
        ]
    }

    fn jump_entries(&self) -> Vec<Entry> {
        // A live stream has no length, so there is nowhere to jump to.
        let seekable = self.playing.is_some() && self.now.dur > 0.0;
        [
            ("Jump back 10 seconds", Action::Back10),
            ("Jump forward 10 seconds", Action::Fwd10),
            ("Jump back 1 minute", Action::Back60),
            ("Jump forward 1 minute", Action::Fwd60),
            ("Go to time...", Action::Prompt(Ask::GoTo)),
        ]
        .into_iter()
        .map(|(label, a)| when(seekable, label, Message::Do(a)))
        .collect()
    }

    fn volume_entries(&self) -> Vec<Entry> {
        vec![action("Louder", Action::VolUp), action("Quieter", Action::VolDown), check(true, self.muted, "Mute", Message::Do(Action::Mute))]
    }

    fn track_entries(&self, kind: engine::TrackKind, off: bool) -> Vec<Entry> {
        let tracks: Vec<&engine::Track> = self.media_tracks.iter().filter(|t| t.kind == kind).collect();
        let mut list = Vec::with_capacity(tracks.len() + 1);
        if off {
            list.push(check(true, !tracks.iter().any(|t| t.selected), "Off", Message::PickTrack(kind, None)));
        }
        for (i, t) in tracks.iter().enumerate() {
            list.push(check(true, t.selected, video::track_label(t, i + 1), Message::PickTrack(kind, Some(t.id))));
        }
        list
    }

    fn tune_entries(&self, tune: video::Tune, name: &str, less: &str, more: &str) -> Vec<Entry> {
        let at = TUNES.iter().position(|t| *t == tune).unwrap_or(0);
        vec![
            item(format!("{name}: {less}"), Message::Tune(tune, -1)),
            item(format!("{name}: {more}"), Message::Tune(tune, 1)),
            item(format!("{name}: reset (now {})", tune.label(self.tune[at])), Message::Tune(tune, 0)),
        ]
    }

    fn sub_entries(&self, sub: Sub) -> Vec<Entry> {
        use Entry::Line;
        match sub {
            Sub::Disc => SOURCES.iter().enumerate().map(|(i, s)| item(s.0, Message::OpenSource(i))).collect(),
            Sub::Recent => self
                .recent()
                .into_iter()
                .map(|(path, _)| {
                    let name = Path::new(&path).file_name().map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned());
                    item(name, Message::PlayRecent(path))
                })
                .collect(),
            Sub::Chapters => self
                .chapters
                .iter()
                .enumerate()
                .map(|(i, (title, start))| check(true, self.chapter == i as i64, video::chapter_label(title, *start, i + 1), Message::PickChapter(i as i64)))
                .collect(),
            Sub::Speed => {
                let mut list = vec![action("Faster", Action::Faster), action("Slower", Action::Slower), action("Normal speed", Action::NormalSpeed), Line];
                list.extend(video::SPEEDS.iter().map(|&s| check(true, (self.speed - s).abs() < 0.001, video::speed_label(s), Message::SetSpeed(s))));
                list
            }
            Sub::Sync => {
                let mut list = self.tune_entries(video::Tune::AudioDelay, "Audio delay", "earlier", "later");
                list.push(Line);
                list.extend(self.tune_entries(video::Tune::SubDelay, "Subtitle delay", "earlier", "later"));
                list
            }
            Sub::Playback => {
                let mut list = self.jump_entries();
                list.extend([
                    Line,
                    check(true, self.loop_a && self.loop_b, video::loop_label(self.loop_a, self.loop_b), Message::AbLoop),
                    item("Next frame", Message::FrameStep(true)),
                    item("Previous frame", Message::FrameStep(false)),
                ]);
                list
            }
            Sub::Audio => {
                let mut list = self.track_entries(engine::TrackKind::Audio, true);
                // The Controls menu has delay, volume and output of its own.
                if self.menu.is_some_and(|m| m.id == MenuId::Video) {
                    list.push(Line);
                    list.extend(self.tune_entries(video::Tune::AudioDelay, "Audio delay", "earlier", "later"));
                    list.push(Line);
                    list.extend(self.volume_entries());
                    list.push(check(true, self.show_devices, "Output device", Message::Do(Action::ToggleDevices)));
                }
                list
            }
            Sub::Subtitles => {
                let mut list = self.track_entries(engine::TrackKind::Subtitle, true);
                if self.menu.is_some_and(|m| m.id == MenuId::Video) {
                    list.extend([Line, action("Add subtitle file...", Action::Pick(pick::Job::Subtitles)), Line]);
                    list.extend(self.tune_entries(video::Tune::SubDelay, "Delay", "earlier", "later"));
                    list.extend(self.tune_entries(video::Tune::SubScale, "Size", "smaller", "larger"));
                    list.extend(self.tune_entries(video::Tune::SubPos, "Position", "higher", "lower"));
                }
                list
            }
            Sub::Video => {
                let mut list = self.track_entries(engine::TrackKind::Video, false);
                let aspect = video::ASPECTS.get(self.aspect).map_or("", |a| a.0);
                let scaling = video::SCALINGS[video::scaling_index(&self.settings.scaling)].0;
                list.extend([
                    Line,
                    item(format!("Picture shape: {aspect}"), Message::CycleAspect),
                    item(format!("Rotate (now {} degrees)", self.rotation), Message::Rotate),
                    item(format!("Scaling: {scaling}"), Message::CycleScaling),
                    check(true, self.settings.deinterlace, "Deinterlace", Message::Toggle(Switch::Deinterlace)),
                    item("Picture settings...", Message::Bar(BarMenu::Picture)),
                ]);
                list
            }
        }
    }

    // ---- drawing ----

    pub(super) fn menu_bar(&self) -> Element<'_, Message> {
        let mut bar = row::with_capacity(MenuId::BAR.len()).spacing(BAR_GAP);
        for id in MenuId::BAR {
            let current = self.menu.is_some_and(|m| m.id == id);
            bar = bar.push(
                button::custom(container(text::body(id.label())).width(Length::Fill).align_x(Alignment::Center))
                    .name(id.label())
                    .width(Length::Fixed(id.width()))
                    .padding([6, 0])
                    .class(crate::palette::nav(current))
                    .on_press(Message::Menu(id)),
            );
        }
        let bar = column::with_capacity(2).push(container(bar).padding([4.0, BAR_PADDING]).width(Length::Fill)).push(crate::palette::line());
        lapin_ux_ui::a11y::group("Menu bar", bar)
    }

    fn menu_panel(&self, menu: Menu) -> Element<'_, Message> {
        let entries = self.menu_entries(menu);
        let mut col = column::with_capacity(entries.len() + 1).spacing(2);
        let row_button = |label: String, name: String, enabled: bool, msg: Message| {
            let class = crate::palette::nav(false);
            button::custom(text::body(label)).name(name).width(Length::Fill).padding([6, 12]).class(class).on_press_maybe(enabled.then_some(msg))
        };
        if menu.sub.is_some() {
            col = col.push(row_button("‹  Back".into(), "Back".into(), true, Message::SubMenu(None)));
        }
        let empty = entries.is_empty();
        for entry in entries {
            col = match entry {
                Entry::Line => col.push(container(crate::palette::line()).padding([4, 6])),
                Entry::Open { label, sub, enabled } => col.push(row_button(format!("{label}  ›"), format!("{label}, submenu"), enabled, Message::SubMenu(Some(sub)))),
                Entry::Item { label, msg, checked } => {
                    let name = if checked { format!("{label}, on") } else { label.clone() };
                    let shown = if checked { format!("✓  {label}") } else { label };
                    let enabled = msg.is_some();
                    let msg = msg.map_or(Message::CloseMenu, |m| Message::Choose(Box::new(m)));
                    col.push(row_button(shown, name, enabled, msg))
                }
            };
        }
        if empty {
            col = col.push(container(text::caption("Nothing here")).padding([6, 12]));
        }
        let panel = container(scrollable(col)).padding(6).width(Length::Fixed(MENU_WIDTH)).class(crate::palette::menu(8.0));
        // A press between the items stays in the menu.
        let panel = cosmic::widget::mouse_area(panel).on_press(Message::Activity);
        lapin_ux_ui::a11y::group(format!("{} menu", menu.id.label()), panel)
    }

    /// Lays the open menu from the bar over the rest of the window.
    pub(super) fn with_bar_menu<'a>(&'a self, below: Element<'a, Message>) -> Element<'a, Message> {
        // Always a stack, so that opening a menu does not reset the page under
        // it, such as how far it is scrolled.
        let mut layers = cosmic::iced::widget::stack![below];
        if let Some(menu) = self.menu.filter(|m| !m.id.is_context()) {
            let placed = container(self.menu_panel(menu)).padding([0.0, 0.0, 8.0, menu_left(menu.id)]).width(Length::Fill).height(Length::Fill);
            layers = layers.push(backdrop()).push(placed);
        }
        layers.width(Length::Fill).height(Length::Fill).into()
    }

    /// Lays the right-click menu over the video, opening away from the nearer
    /// edges so that it stays inside the picture area.
    pub(super) fn with_video_menu<'a>(&'a self, mut layers: cosmic::iced::widget::Stack<'a, Message, cosmic::Theme, cosmic::Renderer>) -> cosmic::iced::widget::Stack<'a, Message, cosmic::Theme, cosmic::Renderer> {
        // Reports the size of the picture area. It is empty, so it hides nothing
        // from screen readers.
        let size = cosmic::iced::widget::sensor(widget::Space::new().width(Length::Fill).height(Length::Fill)).on_show(Message::AreaSize).on_resize(Message::AreaSize);
        layers = layers.push(size);
        let Some(menu) = self.menu.filter(|m| m.id == MenuId::Video) else { return layers };
        let (left, top, bottom) = place(self.menu_at, self.area);
        let mut placed = container(self.menu_panel(menu)).width(Length::Fill).height(Length::Fill);
        placed = match bottom {
            Some(bottom) => placed.padding([0.0, 0.0, bottom, left]).align_y(Alignment::End),
            None => placed.padding([top, 0.0, 0.0, left]),
        };
        layers.push(backdrop()).push(placed)
    }

    /// Closes the menu. Outside select mode, a menu's songs were only its own
    /// selection, so they go with it.
    pub(super) fn dismiss_menu(&mut self) {
        if !self.select_mode {
            self.selection = None;
        }
        self.menu = None;
    }

    /// Escape closes the submenu first, then the menu.
    pub(super) fn close_menu_step(&mut self) -> bool {
        match &mut self.menu {
            Some(menu) if menu.sub.is_some() => menu.sub = None,
            Some(_) => self.dismiss_menu(),
            None => return false,
        }
        true
    }

    /// "N items selected", with what can be done with them, at the foot of
    /// the window over the status bar.
    pub(super) fn selection_bar(&self) -> Option<Element<'_, Message>> {
        if !self.select_mode {
            return None;
        }
        let songs = self.selection.clone().unwrap_or_default();
        let any = !songs.is_empty();
        let count = match songs.len() {
            0 => "No items selected".to_string(),
            1 => "1 item selected".to_string(),
            n => format!("{n} items selected"),
        };
        if self.confirm_trash {
            // a file listed twice (a playlist can hold it twice) is one file to move
            let local = songs.iter().filter(|s| crate::is_local(s)).map(|s| s.target.as_str()).collect::<std::collections::HashSet<_>>().len();
            let question = format!("Move {} to the Trash? You can put them back from the Trash folder. Playlists and favourites forget them.", pages::plural(local, "file"));
            let bar = row::with_capacity(3)
                .spacing(8)
                .align_y(Alignment::Center)
                .push(text::body(question).width(Length::Fill))
                .push(crate::palette::plain("Keep").on_press(Message::CancelTrash))
                .push(button::destructive("Move to Trash").on_press(Message::TrashSelected));
            return Some(lapin_ux_ui::a11y::group("Selection", container(bar).padding([4, 16]).width(Length::Fill)));
        }
        let favourites: Vec<String> = songs.iter().filter(|s| self.favourites.contains(&s.target)).map(|s| s.target.clone()).collect();
        let local = songs.iter().any(crate::is_local);
        let mut bar = row::with_capacity(8)
            .spacing(8)
            .align_y(Alignment::Center)
            .push(text::body(count).width(Length::Fill))
            .push(crate::palette::plain("Play next").on_press_maybe(any.then_some(Message::PlayNext)))
            .push(crate::palette::plain("Play later").on_press_maybe(any.then_some(Message::PlayLater)))
            .push(crate::palette::plain("Add to playlist").on_press_maybe(any.then_some(Message::AddToPlaylist(songs.clone()))));
        if matches!(self.pages.last(), Some(pages::Page::Playlist(_))) {
            bar = bar.push(crate::palette::plain("Remove from playlist").on_press_maybe(any.then_some(Message::RemoveSelected)));
        }
        if !favourites.is_empty() {
            bar = bar.push(crate::palette::plain("Remove from favourites").on_press(Message::SetFavourites(favourites, false)));
        }
        if local {
            bar = bar.push(crate::palette::plain("Move to Trash...").on_press(Message::AskTrash));
        }
        let bar = bar.push(button::text("Clear selection").on_press_maybe(any.then_some(Message::ClearSelection)));
        Some(lapin_ux_ui::a11y::group("Selection", container(bar).padding([4, 16]).width(Length::Fill)))
    }
}

/// The rest of the window while a menu is open: a press there closes it.
fn backdrop<'a>() -> Element<'a, Message> {
    cosmic::widget::mouse_area(widget::Space::new().width(Length::Fill).height(Length::Fill))
        .on_press(Message::CloseMenu)
        .on_right_press(Message::CloseMenu)
        .into()
}

/// Where the right-click menu goes: its left edge, and either its top edge or
/// its distance from the bottom.
fn place(at: Point, area: Size) -> (f32, f32, Option<f32>) {
    let left = if at.x + MENU_WIDTH > area.width { (at.x - MENU_WIDTH).max(0.0) } else { at.x };
    if at.y > area.height / 2.0 { (left, 0.0, Some((area.height - at.y).max(0.0))) } else { (left, at.y, None) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        <App as cosmic::Application>::init(Core::default(), crate::Launch { files: Vec::new(), action: None }).0
    }

    #[test]
    fn adding_songs_takes_back_the_preloaded_one() {
        let mut app = app();
        let song = |t: &str| Song { title: t.into(), artist: String::new(), target: format!("/music/{t}.flac"), video: false };
        let (a, b) = (Item::from(&song("a")), Item::from(&song("b")));
        // b plays, and a was loaded ahead of time (repeat all)
        app.queue = vec![a.clone(), b.clone()];
        app.index = Some(1);
        app.playing = Some(b);
        app.preloaded = Some((0, a.target.clone()));
        app.queue_songs(vec![song("x")], false);
        assert_eq!(app.preloaded, None);
        assert!(!app.adopt_preloaded());
        assert_eq!(app.queue.len(), 3);
    }

    #[test]
    fn typed_times_are_read() {
        assert_eq!(parse_time("83"), Some(83.0));
        assert_eq!(parse_time(" 1:23 "), Some(83.0));
        assert_eq!(parse_time("1:02:03"), Some(3723.0));
        assert_eq!(parse_time("90:00"), Some(5400.0));
        assert_eq!(parse_time("0:07.5"), Some(7.5));
        for bad in ["", "a", "1:", ":5", "1:60", "1:2:3:4", "-3", "1.5:00", "inf", "1e3"] {
            assert_eq!(parse_time(bad), None, "{bad}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn paths_become_addresses_with_odd_characters_escaped() {
        assert_eq!(file_uri(Path::new("/m/A b#1%.mp3")), "file:///m/A%20b%231%25.mp3");
        assert_eq!(file_uri(Path::new("/m/é")), "file:///m/%C3%A9");
    }

    #[test]
    fn the_right_click_menu_stays_inside_the_picture() {
        let area = Size::new(1000.0, 600.0);
        assert_eq!(place(Point::new(100.0, 100.0), area), (100.0, 100.0, None));
        assert_eq!(place(Point::new(900.0, 500.0), area), (600.0, 0.0, Some(100.0)));
        // too narrow for either side: the left edge
        assert_eq!(place(Point::new(200.0, 100.0), Size::new(400.0, 600.0)).0, 0.0);
    }

    #[test]
    fn the_track_menu_offers_only_what_applies() {
        fn labels(entries: Vec<Entry>) -> Vec<String> {
            entries.into_iter().filter_map(|e| match e {
                Entry::Item { label, .. } => Some(label),
                _ => None,
            }).collect()
        }
        let mut app = app();
        let one = Song { title: "A".into(), artist: "B".into(), target: "/music/a.flac".into(), video: false };
        let two = Song { target: "/music/b.flac".into(), ..one.clone() };
        app.selection = Some(vec![one.clone()]);
        let single = labels(app.track_menu_entries());
        assert!(single.contains(&"Show in folder".to_string()));
        assert!(!single.contains(&"Remove from playlist".to_string()));
        app.selection = Some(vec![one.clone(), two]);
        let several = labels(app.track_menu_entries());
        assert!(!several.contains(&"Show in folder".to_string()));
        assert!(!several.contains(&"Tags and cover art...".to_string()));
        app.pages = vec![pages::Page::Playlist(1)];
        assert!(labels(app.track_menu_entries()).contains(&"Remove from playlist".to_string()));
        // a stream has no folder to show
        app.pages.clear();
        app.selection = Some(vec![Song { target: "https://radio.example/stream".into(), ..one }]);
        assert!(!labels(app.track_menu_entries()).contains(&"Show in folder".to_string()));
    }

    #[test]
    fn a_card_menu_offers_open_only_when_the_card_has_a_page() {
        let first_label = |entries: Vec<Entry>| match entries.into_iter().next() {
            Some(Entry::Item { label, .. }) => label,
            _ => String::new(),
        };
        let mut app = app();
        app.selection = Some(vec![Song { title: "A".into(), artist: "B".into(), target: "/music/a.flac".into(), video: false }]);
        app.card_page = Some(pages::Page::Genre("Rock".into()));
        assert_eq!(first_label(app.card_menu_entries()).as_str(), "Open");
        // a Made for You list has no page of its own
        app.card_page = None;
        assert_eq!(first_label(app.card_menu_entries()).as_str(), "Play");
    }

    #[test]
    fn every_menu_has_items_and_labels_do_not_repeat() {
        let app = app();
        let subs = [Sub::Disc, Sub::Speed, Sub::Sync, Sub::Playback, Sub::Audio, Sub::Subtitles, Sub::Video];
        let roots = MenuId::BAR.into_iter().chain([MenuId::Video]).map(|id| Menu { id, sub: None });
        for menu in roots.chain(subs.into_iter().map(|sub| Menu { id: MenuId::Video, sub: Some(sub) })) {
            let labels: Vec<String> = app
                .menu_entries(menu)
                .into_iter()
                .filter_map(|e| match e {
                    Entry::Item { label, .. } => Some(label),
                    Entry::Open { label, .. } => Some(label.to_string()),
                    Entry::Line => None,
                })
                .collect();
            assert!(!labels.is_empty(), "{menu:?}");
            let mut unique = labels.clone();
            unique.sort();
            unique.dedup();
            assert_eq!(unique.len(), labels.len(), "{menu:?}: {labels:?}");
        }
    }

    #[test]
    fn songs_play_next_or_later() {
        let song = |name: &str| Song { title: name.into(), artist: String::new(), target: format!("/m/{name}.mp3"), video: false };
        let mut app = app();
        app.queue = vec![Item::from(&song("a")), Item::from(&song("b"))];
        app.index = Some(0);
        app.playing = app.queue.first().cloned();
        app.queue_songs(vec![song("next")], true);
        app.queue_songs(vec![song("later")], false);
        let titles: Vec<&str> = app.queue.iter().map(|i| i.title.as_str()).collect();
        assert_eq!(titles, ["a", "next", "b", "later"]);
        assert_eq!(app.index, Some(0));
    }

    #[test]
    fn escape_leaves_a_submenu_before_the_menu() {
        let mut app = app();
        app.menu = Some(Menu { id: MenuId::Controls, sub: Some(Sub::Speed) });
        assert!(app.close_menu_step());
        assert_eq!(app.menu, Some(Menu { id: MenuId::Controls, sub: None }));
        assert!(app.close_menu_step());
        assert_eq!(app.menu, None);
        assert!(!app.close_menu_step());
    }
}
