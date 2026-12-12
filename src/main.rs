// SPDX-License-Identifier: GPL-3.0-only
//! Leapy (#222): music library, radio and video, on an mpv engine.
//! It follows the light or dark choice of the session like every other Lapin
//! window. The network is used only when the user asks: playing an address or
//! a station, searching or updating from the station directory, or saving a
//! station that has a logo.
// A desktop program: Windows opens no console window behind the player.
#![cfg_attr(windows, windows_subsystem = "windows")]

// Computers with two graphics chips give a program the power-saving one unless
// it asks for the other, with these two names. The system's graphics settings
// can still choose otherwise for this program.
#[cfg(windows)]
#[unsafe(no_mangle)]
#[used]
#[allow(non_upper_case_globals)]
pub static NvOptimusEnablement: u32 = 1;
#[cfg(windows)]
#[unsafe(no_mangle)]
#[used]
#[allow(non_upper_case_globals)]
pub static AmdPowerXpressRequestHighPerformance: u32 = 1;

mod advanced;
mod catalog;
mod folder_watch;
#[cfg(unix)]
#[path = "direct_none.rs"]
mod direct;
#[cfg(not(unix))]
#[path = "direct_windows.rs"]
mod direct;
mod engine;
#[cfg(windows)]
mod edge;
mod formats;
#[cfg(windows)]
#[path = "handover_windows.rs"]
mod handover;
#[cfg(unix)]
#[path = "handover_unix.rs"]
mod handover;
#[cfg(windows)]
mod file_types_windows;
mod icons;
mod info;
mod keys;
mod library;
mod menus;
mod mpv_ffi;
mod mpris;
mod pages;
mod palette;
mod pick;
mod playlists;
mod popup;
mod positions;
mod prefs;
mod radio;
mod radio_page;
mod settings;
mod sizer;
#[cfg(unix)]
mod trash;
#[cfg(windows)]
#[path = "trash_windows.rs"]
mod trash;
mod tags;
mod video;

use std::path::{Path, PathBuf};

use cosmic::app::{Settings, Task};
use cosmic::iced::{Alignment, Length, Point, Size, Subscription};
use cosmic::widget::{self, button, column, container, row, scrollable, slider, text, text_input};
use cosmic::{ApplicationExt, Core, Element, theme};
use serde_json::json;

use menus::{Menu, MenuId};

use library::{Kind, Station, Track};

const APP_ID: &str = "dev.lapinux.Leapy";
/// The action a second launch sends to the running copy, with the files it names.
const OPEN_ACTION: &str = "open";

/// What a launch brings: the files named on the command line, and the action a
/// running copy is asked for (none just brings its window forward).
#[derive(Clone)]
struct Launch {
    files: Vec<String>,
    action: Option<String>,
}

impl cosmic::app::CosmicFlags for Launch {
    type SubCommand = String;
    type Args = Vec<String>;

    fn action(&self) -> Option<&String> {
        self.action.as_ref()
    }

    fn args(&self) -> Vec<&str> {
        self.files.iter().map(String::as_str).collect()
    }
}

const STALE_SUBTITLE: &str = "Another file started playing, so that subtitle file was not added.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    ListenNow,
    Genres,
    Years,
    Composers,
    Folders,
    RecentlyAdded,
    Artists,
    Albums,
    Songs,
    Favourites,
    Videos,
    Radio,
    MadeForYou,
    /// Not in the library list: opened from the gear at the bottom of the sidebar.
    Settings,
}

impl Section {
    fn label(self) -> &'static str {
        match self {
            Section::ListenNow => "Listen Now",
            Section::Genres => "Genres",
            Section::Years => "Years",
            Section::Composers => "Composers",
            Section::Folders => "Folders",
            Section::RecentlyAdded => "Recently Added",
            Section::Artists => "Artists",
            Section::Albums => "Albums",
            Section::Songs => "Songs",
            Section::Favourites => "Favourite Songs",
            Section::Videos => "Videos",
            Section::Radio => "Radio",
            Section::MadeForYou => "Made for You",
            Section::Settings => "Settings",
        }
    }
    fn icon(self) -> &'static str {
        match self {
            Section::ListenNow => "media-playback-start-symbolic",
            Section::Genres => "folder-music-symbolic",
            Section::Years => "x-office-calendar-symbolic",
            Section::Composers => "avatar-default-symbolic",
            Section::Folders => "folder-symbolic",
            Section::RecentlyAdded => "document-open-recent-symbolic",
            Section::Artists => "avatar-default-symbolic",
            Section::Albums => "media-optical-symbolic",
            Section::Songs => "audio-x-generic-symbolic",
            Section::Favourites => "emblem-favorite-symbolic",
            Section::Videos => "video-x-generic-symbolic",
            Section::Radio => "network-wireless-symbolic",
            Section::MadeForYou => "starred-symbolic",
            Section::Settings => "preferences-system-symbolic",
        }
    }
}

/// One line of the Now Playing bar. It stays one line high; when the text is
/// wider than the bar it scrolls sideways (see `MarqueeTick`).
fn marquee<'a>(i: usize, line: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let scroll = cosmic::iced::widget::scrollable(line)
        .id(cosmic::widget::Id::new(["now-title", "now-sub"][i]))
        .direction(cosmic::iced::widget::scrollable::Direction::Horizontal(cosmic::iced::widget::scrollable::Scrollbar::hidden()))
        .width(Length::Shrink)
        .on_scroll(move |view| Message::MarqueeScroll(i, view));
    container(scroll).width(Length::Fill).align_x(Alignment::Start).into()
}

/// Right-aligns a panel above the video control bar.
/// An icon button on the video bar; its label is what a screen reader hears.
fn bar_icon<'a>(name: &'static str, label: impl Into<std::borrow::Cow<'a, str>>, msg: Message, selected: bool) -> Element<'a, Message> {
    // The glyph is white on purpose: it sits on the video bar's dark backing in both themes.
    let glyph = crate::icons::icon(name, 16).class(cosmic::theme::Svg::custom(|_| cosmic::widget::svg::Style { color: Some(cosmic::iced::Color::WHITE) }));
    button::custom(glyph).name(label).on_press(msg).class(palette::bar_button(selected)).width(Length::Fixed(BAR_ICON_W)).into()
}

/// A small text button inside a panel: the −, + and value buttons of its rows.
fn step_button<'a>(label: impl Into<String>, name: impl Into<String>, msg: Message) -> Element<'a, Message> {
    button::custom(text::body(label.into())).name(name.into()).padding([4, 10]).class(palette::bar_button(false)).on_press(msg).into()
}

/// Puts a panel over the video bar, its left edge set so that it is centred on
/// the button it opens from, kept inside the picture's `area` width.
fn above_host<'a>(panel: Element<'a, Message>, host: f32, width: f32, area: f32) -> Element<'a, Message> {
    let left = (host - width / 2.0).clamp(8.0, (area - width - 8.0).max(8.0));
    container(panel).width(Length::Fill).padding([0.0, 0.0, 0.0, left]).into()
}

/// The mini player's window: the title bar (41 px) and the music bar (about
/// 106 px). The bar fills whatever height is left, so a pixel or two either way
/// never shows as a gap.
const MINI_SIZE: Size = Size::new(760.0, 150.0);
/// The full player's window when it opens or comes back from the mini player.
const FULL_SIZE: Size = Size::new(1100.0, 720.0);

/// Steps of the Windows mini player switch, one every 16 ms.
const ANIM_STEPS: u32 = 12;

/// The mini player switch in progress: where the window is going and how far it has got.
#[derive(Clone, Copy, Debug)]
struct Anim {
    from: Size,
    to: Size,
    from_at: Option<cosmic::iced::Point>,
    to_at: Option<cosmic::iced::Point>,
    step: u32,
}


/// The smallest the full player's window can be made.
const FULL_LEAST: Size = Size::new(720.0, 420.0);

/// The queue beside the page: how wide it starts, and the narrowest and widest
/// it can be dragged. It never takes more than half the window.
pub(crate) const QUEUE_WIDTH: u16 = 260;
const QUEUE_LEAST: f32 = 200.0;
const QUEUE_MOST: f32 = 640.0;
/// The grab strip on the queue's left edge.
const QUEUE_EDGE: f32 = 8.0;
/// What file managers and browsers offer when files or links are dragged.
const DROP_MIME: &str = "text/uri-list";
/// The output device list under the headphones button, and how far its right
/// edge sits from the window's: the bar's padding, the queue button and the
/// gap between them.
const DRAWER_WIDTH: f32 = 300.0;
const DRAWER_RIGHT: f32 = 12.0 + 30.0 + 4.0;

/// Below this window width the transport bar is laid out as the mini
/// player's: it keeps mute and the volume slider, and leaves the output device
/// and queue buttons to the View menu.
const NARROW_WIDTH: f32 = 900.0;
/// Files opened from outside this close together are one selection.
const OPENED_TOGETHER: std::time::Duration = std::time::Duration::from_secs(2);
/// How many of the most played songs the Made for You list holds.
const MOST_PLAYED: usize = 25;
const TUNES: [video::Tune; 4] = [video::Tune::SubDelay, video::Tune::AudioDelay, video::Tune::SubScale, video::Tune::SubPos];
/// The video bar's buttons before its spacer are this wide, with this gap, so the
/// panels can open over their buttons.
const BAR_ICON_W: f32 = 36.0;
const BAR_GAP_W: f32 = 6.0;

/// The panels that open above the video control bar, one at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BarMenu {
    Audio,
    Subtitles,
    Video,
    Chapters,
    Speed,
    Adjust,
    Picture,
}

/// A panel row: what it is, and a button showing the choice that moves to the next one.
fn cycle_row<'a>(label: &'static str, value: String, msg: Message) -> Element<'a, Message> {
    row::with_capacity(2).spacing(4).align_y(Alignment::Center).push(text::body(label).width(Length::Fill)).push(step_button(value, label.to_string(), msg)).into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ask {
    Open,
    ImportPlaylist,
    ExportPlaylist,
    ImportStations,
    ExportStations,
    LibraryFolder,
    NewPlaylist,
    RenamePlaylist(u64),
    /// A subtitle file, for the playback it was asked during.
    Subtitles(u64),
    /// A time in what is playing.
    GoTo,
}

impl Ask {
    fn label(self) -> &'static str {
        match self {
            Ask::Open => "Web address or file path to play",
            Ask::ImportPlaylist => "Playlist file (.m3u, .m3u8, .pls)",
            Ask::ExportPlaylist => "Save the queue as (.m3u)",
            Ask::ImportStations => "Stations file (.m3u or .json)",
            Ask::ExportStations => "Save stations as (.json or .m3u)",
            Ask::LibraryFolder => "Folder to add to the library",
            Ask::Subtitles(_) => "Subtitle file (.srt, .ass, .vtt, .sub)",
            Ask::NewPlaylist => "Name of the new playlist",
            Ask::RenamePlaylist(_) => "New name for the playlist",
            Ask::GoTo => "Time to go to, such as 1:23 or 83",
        }
    }

    /// The title of the window it is asked in.
    fn title(self) -> &'static str {
        match self {
            Ask::Open => "Open address or path",
            Ask::ImportPlaylist => "Import playlist",
            Ask::ExportPlaylist => "Save queue",
            Ask::ImportStations => "Import stations",
            Ask::ExportStations => "Export stations",
            Ask::LibraryFolder => "Add folder to library",
            Ask::Subtitles(_) => "Load subtitles",
            Ask::NewPlaylist => "New playlist",
            Ask::RenamePlaylist(_) => "Rename playlist",
            Ask::GoTo => "Go to time",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Prompt(Ask),
    /// A file dialog from the desktop portal.
    Pick(pick::Job),
    Quit,
    AddStation,
    PlayPause,
    Stop,
    Next,
    Prev,
    ToggleQueue,
    ToggleDevices,
    ToggleMini,
    Show(Section),
    Back10,
    Fwd10,
    Faster,
    Slower,
    NormalSpeed,
    VolUp,
    VolDown,
    Mute,
    ClearQueue,
    Fullscreen,
    About,
    Back60,
    Fwd60,
    NowPlaying,
    ToggleSidebar,
    ShowInFolder,
    Minimise,
    Maximise,
    Screenshot,
    NextSubtitles,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Repeat {
    Off,
    All,
    One,
}

/// A track being dragged from a row: it goes to the queue if let go over it.
#[derive(Debug, Clone)]
struct TrackDrag {
    items: std::sync::Arc<Vec<Item>>,
    from: Point,
    moved: bool,
}

#[derive(Debug, Clone)]
struct Item {
    title: String,
    artist: String,
    target: String,
    /// An address on the network, not a file. Never recorded in the play counts.
    stream: bool,
    #[allow(dead_code)]
    kind: Kind,
}

impl Item {
    fn new(title: String, artist: String, target: String, kind: Kind) -> Item {
        let stream = target.contains("://");
        Item { title, artist, target, stream, kind }
    }
}

impl From<&Track> for Item {
    fn from(t: &Track) -> Self {
        Item::new(t.title.clone(), t.artist.clone(), t.path.to_string_lossy().into_owned(), t.kind)
    }
}

/// Decode `%20` style escapes in a `file://` address.
fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 3 <= b.len() {
            if let (Some(h), Some(l)) = ((b[i + 1] as char).to_digit(16), (b[i + 2] as char).to_digit(16)) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A command line argument or typed address as something mpv can open:
/// `file://` addresses become decoded paths, everything else is kept.
fn open_target(arg: &str) -> String {
    match arg.strip_prefix("file://") {
        Some(rest) => {
            // file://localhost/path and file:///path both mean /path
            let rest = rest.strip_prefix("localhost").unwrap_or(rest);
            percent_decode(rest)
        }
        None => arg.to_string(),
    }
}

/// The items for addresses and paths handed to the player: a folder gives every
/// song in it, and anything that is neither music, video nor a station is left out.
fn items_for_targets(targets: Vec<String>) -> Vec<Item> {
    let mut items = Vec::new();
    for target in targets {
        if library::valid_stream_url(&target) {
            items.push(Item::new(target.clone(), String::new(), target, Kind::Audio));
            continue;
        }
        let path = PathBuf::from(&target);
        if path.is_dir() {
            items.extend(library::scan(&path).iter().map(Item::from));
        } else if let Some(kind) = library::kind_of(&path).filter(|_| path.is_file()) {
            let title = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            items.push(Item::new(title, String::new(), target, kind));
        }
    }
    items
}

/// Each playlist file (.m3u, .m3u8, .pls) replaced by the targets it lists, read
/// the way the playlist import reads them. Other targets pass through, and a
/// playlist that cannot be read is left as it is, so it is then not played.
fn expand_playlists(targets: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for target in targets {
        let path = Path::new(&target);
        let playlist = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "m3u" | "m3u8" | "pls"));
        let text = if playlist { std::fs::read_to_string(path).ok() } else { None };
        match text {
            Some(text) => out.extend(library::parse_playlist(&text, path.parent().unwrap_or(Path::new("/")))),
            None => out.push(target),
        }
    }
    out
}

/// The launch arguments as the running copy should see them. A path is made
/// absolute here, since the running copy has its own working folder.
fn launch_path(target: String) -> String {
    if library::valid_stream_url(&target) || !Path::new(&target).is_relative() {
        return target;
    }
    std::path::absolute(&target).map(|p| p.to_string_lossy().into_owned()).unwrap_or(target)
}

/// The addresses in a `text/uri-list` drop, as `open_target` would take them:
/// one per line, with `#` comment lines and blank lines left out.
fn dropped_targets(data: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(data)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(open_target)
        .collect()
}

/// Expand a leading `~` or `~/` only, never `~name`.
fn expand_tilde(s: &str) -> PathBuf {
    if s == "~" {
        return dirs::home_dir().unwrap_or_else(|| PathBuf::from(s));
    }
    if let Some(rest) = s.strip_prefix("~/") {
        if let Some(h) = dirs::home_dir() {
            return h.join(rest);
        }
    }
    PathBuf::from(s)
}

/// A local path made absolute so an exported playlist works from anywhere.
fn absolute_target(t: &str) -> String {
    if t.contains("://") {
        return t.to_string();
    }
    let p = Path::new(t);
    if p.is_absolute() {
        return t.to_string();
    }
    match std::env::current_dir() {
        Ok(d) => d.join(p).to_string_lossy().into_owned(),
        Err(_) => t.to_string(),
    }
}

#[derive(Debug, Default, Clone)]
struct Now {
    title: String,
    artist: String,
    album: String,
    stream_title: String,
    pos: f64,
    dur: f64,
    paused: bool,
    has_video: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Engine(engine::Event),
    Video(video::Out),
    /// A picture is on the graphics card and can be shown: its number, the picture, what keeps it there, and the
    /// engine's ticket, held until then so the engine waits for slow uploads too.
    FrameReady(u64, video::Picture, Option<cosmic::iced::runtime::image::Allocation>, std::sync::Arc<video::Ticket>),
    /// Properties, tags, cover art and statistics.
    Info(info::Msg),
    /// Mouse moved or a key was pressed over a playing video.
    Activity,
    ToggleFullscreen,
    ToggleVideoView,
    LeaveFullscreen,
    /// Title bar: drag the window, minimise, maximise or close it.
    WindowDrag,
    WindowMinimise,
    WindowMaximise,
    WindowClose,
    /// Opens or closes one of the menus above the control bar.
    Bar(BarMenu),
    Tune(video::Tune, i8),
    /// Chooses a track; `None` turns audio-less choices off (subtitles).
    PickTrack(engine::TrackKind, Option<i64>),
    PickChapter(i64),
    SetSpeed(f64),
    /// Sets the start of the A-B loop, then its end, then clears it.
    AbLoop,
    SubColor(usize),
    CycleAspect,
    CycleEncoding,
    Rotate,
    /// Lowers (-1), raises (1) or resets (0) the colour control at this place in `video::COLOURS`.
    Colour(usize, i8),
    CycleScaling,
    /// One frame forward (true) or back; pauses the video.
    FrameStep(bool),
    /// Redraws the picture page so the control bar can hide by itself.
    Tick,
    /// Moves the Now Playing lines that are wider than the bar, one step.
    MarqueeTick,
    /// Reports how far Now Playing line `usize` is wider than the bar.
    MarqueeScroll(usize, cosmic::iced::widget::scrollable::Viewport),
    Mpris(mpris::Cmd),
    SetDevice(String),
    Menu(MenuId),
    Do(Action),
    Show(Section),
    Search(String),
    Open(pages::Page),
    Back,
    PlayShuffled(std::sync::Arc<Vec<Item>>),
    /// Songs waiting for a playlist to be picked.
    AddToPlaylist(Vec<playlists::Song>),
    AddTo(u64),
    AddToNew,
    CancelAdd,
    NewPlaylist,
    RenamePlaylist(u64),
    AskDeletePlaylist(u64),
    DeletePlaylist(u64),
    KeepPlaylist,
    MoveSong(u64, usize, bool),
    RemoveSong(u64, usize),
    /// The list is shared, so building a row does not copy the whole queue.
    PlayList(std::sync::Arc<Vec<Item>>, usize),
    /// A row was pressed: it is highlighted, and a second press on it within
    /// half a second plays the list from there.
    PickItem(String, std::sync::Arc<Vec<Item>>, usize),
    /// The pointer came onto or left a track row, so a drag can start from it.
    HoverItem(Option<(String, std::sync::Arc<Vec<Item>>)>),
    /// The pointer left a track row: hover is cleared only if it is still on that row.
    LeaveItem(String),
    /// The pointer came into or left the queue.
    QueueHover(bool),
    /// Pointer moved, left button pressed or let go, while a row is under the
    /// pointer or a drag is on.
    TrackMove(Point),
    /// A track row was pressed down: a drag from it may start.
    TrackPress,
    TrackRelease,
    /// A track row was right-clicked: the menu opens for the selection it is in.
    RowMenu(Item),
    /// A card was right-clicked: the songs of its page, for the Card menu.
    CardMenu(pages::Page),
    /// A Made for You list was right-clicked: the most played (`false`) or the mix (`true`).
    MadeMenu(bool),
    /// A station was right-clicked: its index, and whether the list lets it move.
    StationMenu(usize, bool),
    /// Songs were added to (`true`) or taken off the favourites.
    SetFavourites(Vec<String>, bool),
    /// The pointer moved anywhere in the window, so a menu opens beside it.
    CursorAt(Point),
    /// The Track menu's items, for the selection.
    PlaySelection,
    RemoveSelected,
    ShowSelectedFolder,
    /// The Ctrl or Shift key went down or up, for choosing several rows.
    Modifiers(cosmic::iced::keyboard::Modifiers),
    PlayStation(usize),
    PickStation(usize),
    PickCard(String, std::sync::Arc<Vec<Item>>),
    PickOpen(String, crate::pages::Page),
    PlayPause,
    Next,
    Prev,
    Shuffle,
    Repeat,
    SeekDrag(f32),
    SeekRelease,
    Volume(f32),
    /// The tracks found, and how many folders or files could not be read.
    Scanned(u64, Vec<Track>, usize),
    /// The same tracks with titles, artists and albums from the files' own tags.
    Tagged(u64, Vec<Track>),
    /// A small picture for each folder that has one: (folder, picture file).
    Covers(u64, Vec<(PathBuf, PathBuf)>),
    /// A switch on the Settings page.
    Toggle(Switch),
    RemoveFolder(usize),
    Rescan,
    /// The library folders have settled after a change.
    LibraryChanged,
    ResetPlays,
    /// A file dialog answered: the job, and the chosen path or why it could not open.
    Picked(pick::Job, u64, pick::Picked),
    AskInput(String),
    AskSubmit,
    AskCancel,
    /// Star or unstar a song, by file path.
    ToggleFavourite(String),
    Radio(radio_page::Msg),
    /// Edit a station from a menu: the Radio page holds its form, so it is shown first.
    EditStation(usize),
    /// The size of the picture area.
    AreaSize(Size),
    /// A window was resized. Narrow windows fold the volume slider away. Only
    /// the player's own window counts, not the statistics window.
    WindowResized(cosmic::iced::window::Id, Size),
    /// A window event (moved, resized and so on) from the app's windows.
    WindowEvent(cosmic::iced::window::Id, cosmic::iced::window::Event),
    /// Puts the main window at its place for the mode it is in, kept on the monitor:
    /// the place, the size it will have, and the monitor's size.
    PlaceWindow(cosmic::iced::window::Id, Option<cosmic::iced::Point>, Size, Option<Size>),
    /// `sizer` asked for this size, the one `ToggleMini` wanted.
    WindowSized(Size),
    /// Wakes the window so `sizer` sees the next update.
    Nudge,
    /// One step of the Windows mini player switch.
    AnimTick,
    /// Windows: shows the window again after the switch to the full player.
    Reveal,
    /// Windows: a press on an edge or corner starts resizing the window from there.
    ResizeFrom(cosmic::iced::window::Direction),
    /// Windows: the pointer moved during a resize from an edge.
    #[cfg(windows)]
    EdgeDragTick,


    /// Gives up waiting for the window to reach the size of switch number `n`.
    ReleaseLimits(u32),
    /// Shows or hides the volume slider of a narrow window.
    /// A small window's title bar was taken hold of.
    PopupDrag(popup::Popup),
    /// A small window was closed from outside, as its close button would.
    PopupClosed(popup::Popup),
    /// A song list column edge was grabbed: 0 is between Title and Album, 1
    /// between Album and Time.
    ColumnGrab(usize),
    /// The pointer moved while a column edge is held, at this window x.
    ColumnMove(f32),
    /// The column edge was let go.
    ColumnDrop,
    /// The queue's left edge was taken hold of.
    QueueGrab,
    /// Tags and lengths read for files in the queue: path and what was found.
    QueueRead(Vec<(String, tags::Tags)>),
    /// Files or addresses dropped on the window, with where across they landed.
    Dropped(f32, Vec<u8>),
    /// The files dropped on the window one by one have all arrived.
    DropsLanded,
    /// Files a second launch handed over: the running window plays them.
    Forwarded(Vec<String>),
    /// A press outside the output device list.
    CloseDevices,
    /// The pointer moved over the picture.
    Pointer(Point),
    /// A menu entry was chosen: the menu closes, then the message is handled.
    Choose(Box<Message>),
    CloseMenu,
    SubMenu(Option<menus::Sub>),
    OpenSource(usize),
    PlayRecent(String),
    SelectAll,
    /// The Select button of a list: starts or ends select mode.
    ToggleSelect,
    /// Asks, in the footer, before moving the selected files to the Trash.
    AskTrash,
    CancelTrash,
    TrashSelected,
    ClearSelection,
    PlayNext,
    PlayLater,
    Pref(prefs::Msg),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Switch {
    UseTags,
    ShowCovers,
    GpuVideo,
    Deinterlace,
}

struct App {
    core: Core,
    engine: Option<engine::Engine>,
    problem: Option<String>,
    notice: Option<String>,
    /// The last play could not be written down. Kept apart from `notice`,
    /// which clears as soon as the file loads.
    history_problem: Option<String>,
    tracks: Vec<Track>,
    scanning: bool,
    /// A library folder changed while a scan was running: scan again when it ends.
    rescan_due: bool,
    /// Look again was asked for: read the tags of every file, not only new ones.
    full_rescan: bool,
    stations: Vec<Station>,
    section: Section,
    menu: Option<Menu>,
    /// Where the right-click menu opens.
    menu_at: Point,
    /// The page a card's menu was opened from, for its Open item.
    card_page: Option<pages::Page>,
    /// The address of the station a station's menu was opened for, and whether the list lets it move.
    station_menu: Option<(bool, String)>,
    /// The whole window's size, to place the Track menu.
    window_size: Size,
    /// Keys held down, for choosing several rows with Ctrl or Shift.
    modifiers: cosmic::iced::keyboard::Modifiers,
    /// The track a selection grew from, for Shift-click.
    anchor: Option<String>,
    /// Where the pointer last was over the picture, and the size of that area.
    pointer: Point,
    area: Size,
    selection: Option<Vec<playlists::Song>>,
    hide_sidebar: bool,
    search: String,
    queue: Vec<Item>,
    index: Option<usize>,
    /// The item on an engine or held for one. Clearing the queue leaves it playing.
    playing: Option<Item>,
    /// The item that was playing was moved to the Trash and plays on to its end.
    /// This is where the queue goes next: the position of the item after it.
    detached: Option<usize>,
    /// Station being played, so the star and the stream title can follow it.
    station: Option<usize>,
    show_queue: bool,
    /// Width of the window. Under `NARROW_WIDTH` the bar is laid out as the mini player's.
    window_width: f32,
    /// The song list column edge being dragged, the pointer x where the drag
    /// began (known from the first move) and the widths at that point.
    col_drag: Option<(usize, Option<f32>, [u16; 2])>,
    /// The queue's edge being dragged: the pointer x where the drag began and
    /// the width then.
    queue_drag: Option<(Option<f32>, u16)>,
    /// The footer is asking whether to move the selected files to the Trash.
    confirm_trash: bool,
    /// Whether the list is in select mode: rows get check marks, a click toggles
    /// a row, and the selection footer shows. Off, a click only picks a row.
    select_mode: bool,
    /// The row last pressed (shown as chosen), and when it was pressed.
    picked: Option<String>,
    last_pick: Option<(String, std::time::Instant)>,
    /// The track under the pointer, the drag from it, and where the pointer is.
    hover_item: Option<(String, std::sync::Arc<Vec<Item>>)>,
    track_drag: Option<TrackDrag>,
    cursor: Point,
    /// Files dropped on the window, gathered until the last one has arrived.
    drops: Vec<String>,
    /// Where those files were let go, as near as the window system tells.
    drop_x: f32,
    /// Whether a pointer move since the drop has already set `drop_x`.
    drop_seen: bool,
    queue_hover: bool,
    /// What the queue shows for each file, by path: title, artist and length in
    /// seconds. Taken from the library, or read once from a file outside it.
    queue_info: std::collections::HashMap<String, (String, String, u32)>,
    /// Properties or the tag editor, in a window of its own.
    panel: Option<info::Panel>,
    /// Tells a late answer for an earlier panel apart.
    info_seq: u64,
    /// Tags are being written.
    saving: bool,
    show_stats: bool,
    /// Each small window that is open, by `popup::Popup::index`, with the
    /// title it was given. The statistics have one while they are on and no
    /// video picture is on screen to lay them over.
    popups: [Option<(cosmic::iced::window::Id, String)>; 4],
    /// What each engine last reported for the statistics, by mpv property.
    stats_music: std::collections::BTreeMap<String, String>,
    stats_video: std::collections::BTreeMap<String, String>,
    /// The person closed the playlist beside the video list.
    hide_video_queue: bool,
    /// The picture is hidden while the video keeps playing, so the lists show again.
    video_hidden: bool,
    /// A library folder was added, so the next message handler looks again.
    scan_wanted: bool,
    /// Sound outputs mpv found: (name, description). `device` is the one in use.
    devices: Vec<(String, String)>,
    device: String,
    show_devices: bool,
    /// The remembered output, waiting for mpv to list it.
    pending_device: Option<String>,
    mini: bool,
    /// Window size waiting for the view's `sizer` to ask for it.
    pending_size: Option<Size>,
    /// The size the window was last seen at, and the mini player switch in progress.
    shown_size: Option<Size>,
    anim: Option<Anim>,
    /// Windows: the window is cloaked for the switch to the full player and is shown
    /// again once it has been drawn at its new size.
    reveal_pending: bool,
    /// Windows: a resize from an edge or corner in progress.
    #[cfg(windows)]
    edge_drag: Option<edge::Drag>,


    /// Where the main window was last seen, and the place each mode last left it at.
    window_at: Option<cosmic::iced::Point>,
    mini_at: Option<cosmic::iced::Point>,
    full_at: Option<cosmic::iced::Point>,
    /// Size the window's minimum and maximum are fixed to until it gets there.
    held_size: Option<Size>,
    /// Counts mini player switches, so a late `ReleaseLimits` is ignored.
    size_switch: u32,
    shuffle: bool,
    /// The song handed to the engine ahead of time for a gapless step: its place
    /// in the queue and its file.
    preloaded: Option<(usize, String)>,
    /// The next start is the engine's own step to `preloaded`, so nothing is loaded.
    adopting: bool,
    /// Pages opened on top of the section, newest last.
    pages: Vec<pages::Page>,
    /// The scanned files grouped into albums, artists and the Browse lists.
    catalog: catalog::Catalog,
    playlists: playlists::Playlists,
    /// The playlists file could not be read, so it is never written over.
    playlists_error: Option<String>,
    /// When each local file was last played, in seconds since 1970.
    played: std::collections::HashMap<String, u64>,
    adding: Option<Vec<playlists::Song>>,
    confirm_delete: Option<u64>,
    repeat: Repeat,
    now: Now,
    volume: f64,
    muted: bool,
    drag: Option<f32>,
    ask: Option<(Ask, String)>,
    /// Counts what has been played, so a late subtitle choice is not given to another video.
    playback: u64,
    /// Why videos open in their own window. Kept apart from the notices about single files.
    fallback: Option<String>,
    radio: radio_page::State,
    about: bool,
    start: Vec<String>,
    /// Number of times each file was played, for Made for You.
    plays: std::collections::HashMap<String, u32>,
    /// Paths of the songs the user starred.
    favourites: std::collections::HashSet<String>,
    /// A load was sent and mpv has not said it started yet, so an end-of-file
    /// that arrives now belongs to the file being replaced.
    awaiting_start: bool,
    /// Set while the item on now is held for an engine that is still starting;
    /// the value says whether starting it counts as a play.
    waiting: Option<bool>,
    /// Files in a row that failed to play, so the queue stops instead of looping.
    fail_streak: usize,
    /// Last position mpv reported, to go back to when it refuses a seek.
    confirmed_pos: f64,
    /// stations.json exists but could not be read, so it is never overwritten.
    stations_error: bool,
    settings: settings::Settings,
    prefs: prefs::State,
    /// Album pictures, by the folder they belong to.
    covers: std::collections::HashMap<PathBuf, widget::image::Handle>,
    /// Which scan the answers belong to, so a slow older scan cannot replace a newer one.
    scan_id: u64,
    /// The video engine inside this window (libmpv). `None` until it starts, or
    /// when it could not, in which case videos open in mpv's own window.
    video: Option<engine::Engine>,
    /// The video engine could not start, so the old own-window path is used.
    video_failed: bool,
    /// The item being played is shown by the video engine, not the music one.
    video_on: bool,
    /// Scroll position, overflow and end pause of the two Now Playing lines (title, artist line).
    marquee_x: [f32; 2],
    marquee_overflow: [f32; 2],
    marquee_wait: [u16; 2],
    /// The queue from the command line starts once both engines have answered.
    begun: bool,
    /// When files were last opened from outside the window.
    opened_at: Option<std::time::Instant>,
    /// Newest picture from the video engine.
    frame: Option<video::Picture>,
    /// Keeps the shown picture on the graphics card.
    frame_held: Option<cosmic::iced::runtime::image::Allocation>,
    /// Number given to the last picture sent for upload.
    frame_sent: u64,
    /// Number of the shown picture, or of the last one sent when the picture was cleared: older ones are dropped.
    frame_shown: u64,
    /// The video engine draws on the graphics card (the experimental setting).
    direct: bool,
    /// Windows: the graphics card drawing video, none when the processor does.
    #[cfg(windows)]
    drawer: Option<String>,
    /// Set while in full screen, read by the video engine's thread.
    full_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// Size of the picture area in pixels, read by the video engine's thread.
    video_size: std::sync::Arc<std::sync::atomic::AtomicU64>,
    /// Last mouse move or key press while a video plays, for the control bar.
    last_activity: std::time::Instant,
    fullscreen: bool,
    /// Audio, subtitle and video tracks of the playing video, and which menu is open.
    media_tracks: Vec<engine::Track>,
    bar_menu: Option<BarMenu>,
    /// Chapters (title, start) and the one playing; the ends of the A-B loop that are set.
    chapters: Vec<(String, f64)>,
    chapter: i64,
    loop_a: bool,
    loop_b: bool,
    /// Playback speed, the chosen subtitle colour (index into `video::SUB_COLORS`), and the Adjust panel values.
    speed: f64,
    sub_color: usize,
    /// Picture shape, subtitle text encoding (indexes into `video::ASPECTS` and `video::ENCODINGS`) and the user's turn in degrees.
    aspect: usize,
    encoding: usize,
    rotation: u16,
    /// The turns the decoded pictures and the file ask for, as the video engine reports them.
    frame_rotation: u16,
    track_rotation: u16,
    /// Colour controls, in the order of `video::COLOURS`.
    colours: [i16; 5],
    /// The picture filter the video engine was last given; `None` once it
    /// refused that one, so the next change sends it again.
    sent_filter: Option<String>,
    /// Tells the answers to successive filters apart.
    filter_seq: u64,
    tune: [f64; 4],
}

fn fmt_time(s: f64) -> String {
    let s = s.max(0.0) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

fn plays_path() -> PathBuf {
    engine::config_dir().join("plays.json")
}

fn device_path() -> PathBuf {
    engine::config_dir().join("output-device")
}

fn favourites_path() -> PathBuf {
    engine::config_dir().join("favourites.json")
}

fn playlists_path() -> PathBuf {
    engine::config_dir().join("playlists.json")
}

fn played_path() -> PathBuf {
    engine::config_dir().join("played.json")
}

/// Writes one of the play history files, making the folder first.
fn write_history<T: serde::Serialize>(path: &std::path::Path, value: &T) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, serde_json::to_string(value)?)
}

/// Where a queue item goes while the two engines may still be starting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Route {
    Video,
    Music,
    /// Held until the engine it needs has started or failed.
    Wait,
}

/// Videos belong to the video engine. They go to the music process, which opens
/// mpv's own window, only once the video engine has failed. Music never waits.
fn route(video_file: bool, video_ready: bool, video_failed: bool, music_pending: bool) -> Route {
    if !video_file {
        Route::Music
    } else if video_ready {
        Route::Video
    } else if !video_failed || music_pending {
        Route::Wait
    } else {
        Route::Music
    }
}

fn pseudo_random(n: usize) -> usize {
    use std::time::{SystemTime, UNIX_EPOCH};
    let t = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_nanos() as usize).unwrap_or(7);
    (t ^ (t >> 7)).wrapping_mul(2654435761) % n.max(1)
}

/// The tracks found, and how many folders or files could not be read.
fn run_scan(roots: Vec<PathBuf>) -> (Vec<Track>, usize) {
    let mut out: Vec<Track> = Vec::new();
    let mut skipped = 0;
    let mut seen: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();
    for d in roots {
        let (t, s) = library::scan_report(&d);
        // folders may overlap (Music inside a folder that was added too)
        for x in t {
            if seen.insert(x.path.clone()) {
                out.push(x);
            }
        }
        skipped += s;
    }
    (out, skipped)
}

impl App {
    /// Whether this press is the second click of a double-click on `key`. The first
    /// press is noted, so the next one can be compared with it.
    fn double_pick(&mut self, key: &str) -> bool {
        let now = std::time::Instant::now();
        let double = self.last_pick.take().is_some_and(|(k, at)| k == key && now.duration_since(at) < std::time::Duration::from_millis(500));
        if !double {
            self.last_pick = Some((key.to_string(), now));
        }
        double
    }

    fn play_index(&mut self, i: usize) {
        self.dispatch(i, true);
    }

    /// Starts item `i` of the queue on the engine it belongs to. `count` is false
    /// when the same play is started again on the other engine.
    fn dispatch(&mut self, i: usize, count: bool) {
        let Some(item) = self.queue.get(i).cloned() else { return };
        self.start_item(Some(i), item, count);
    }

    /// As `dispatch`, for an item that may have left the queue (`at` is then `None`).
    fn start_item(&mut self, at: Option<usize>, item: Item, count: bool) {
        self.note_position();
        // loading a file replaces the engine's list, so nothing stays queued
        if !self.adopting {
            self.preloaded = None;
        }
        // a newer choice replaces a held one
        if self.waiting.is_some() {
            self.finish_playback();
        }
        let route = route(item.kind == Kind::Video, self.video.is_some(), self.video_failed, self.music_pending());
        if route == Route::Wait {
            return self.hold(at, item, count);
        }
        let use_video = route == Route::Video;
        if use_video {
            // a video started by choice is shown
            self.video_hidden = false;
        }
        let Some(engine) = (if use_video { self.video.clone() } else { self.engine.clone() }) else {
            self.notice = Some(self.problem.clone().unwrap_or_else(|| "The player engine is still starting.".into()));
            return;
        };
        if use_video {
            // wherever the video was started from, show where its picture is
            self.show_section(Section::Videos);
        }
        if use_video != self.video_on {
            // the other engine stops, and its last events are ignored from here on
            if let Some(other) = if use_video { &self.engine } else { &self.video } {
                other.stop();
            }
            self.video_on = use_video;
            self.clear_media();
        }
        // the last picture is not this item's, even when the engine stays the same
        self.clear_frame();
        self.playback += 1;
        self.radio.forget();
        self.index = at;
        self.detached = None;
        self.playing = Some(item.clone());
        // A station keeps its star and stream title whichever way it was reached
        // (queue, next, previous); anything else is not a station.
        self.station = if item.stream { self.stations.iter().position(|s| s.url == item.target) } else { None };
        self.notice = notice_for_next_item(self.notice.take(), self.mini);
        self.now = Now { title: item.title.clone(), artist: item.artist.clone(), ..Default::default() };
        self.confirmed_pos = 0.0;
        self.awaiting_start = true;
        if !std::mem::take(&mut self.adopting) {
            engine.load(&item.target);
            // The pause state outlives the file, so a track loaded while paused would
            // stay paused. Starting a track by choice always plays it.
            engine.command(vec![json!("set"), json!("pause"), json!("no")]);
        }
        // Only files on this computer are counted; an address typed in or a
        // station is never written to disk.
        if count && !item.stream {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            self.played.insert(item.target.clone(), now);
            *self.plays.entry(item.target).or_insert(0) += 1;
            // the second file is written even when the first one fails
            let saved = write_history(&plays_path(), &self.plays).and(write_history(&played_path(), &self.played));
            self.history_problem = saved.err().map(|e| format!("Your play history could not be saved: {e}"));
        }
    }

    /// Takes a newer reading of the library. An open album page follows its
    /// files, whose album may go by another name or artist now.
    fn set_tracks(&mut self, tracks: Vec<Track>) {
        let catalog = catalog::Catalog::build(&tracks);
        for page in &mut self.pages {
            let pages::Page::Album(key) = page else { continue };
            let Some(old) = self.catalog.album(key) else { continue };
            let files: std::collections::HashSet<_> = old.tracks.iter().map(|&i| self.tracks[i].path.as_path()).collect();
            // the key stays only while it still names some of the same files
            if catalog.album(key).is_some_and(|a| a.tracks.iter().any(|&i| files.contains(tracks[i].path.as_path()))) {
                continue;
            }
            if let Some(new) = catalog.album_holding(&tracks, &files) {
                *key = new.key.clone();
            }
        }
        self.catalog = catalog;
        self.tracks = tracks;
        // the queue looks its files up again in the new library
        self.queue_info.clear();
    }

    /// Drops files that were moved to the Trash from the library, the playlists,
    /// the favourites and the queue.
    fn forget_files(&mut self, gone: &std::collections::HashSet<String>) {
        let kept: Vec<Track> = self.tracks.iter().filter(|t| !gone.contains(t.path.to_string_lossy().as_ref())).cloned().collect();
        self.set_tracks(kept);
        self.change_playlists(|p| {
            let mut changed = false;
            for list in &mut p.lists {
                let before = list.songs.len();
                list.songs.retain(|s| !gone.contains(&s.target));
                changed |= list.songs.len() != before;
            }
            changed
        });
        self.favourites.retain(|f| !gone.contains(f));
        self.save_favourites();
        self.drop_from_queue(gone);
    }

    /// Takes the trashed files out of the queue. The playing position is kept
    /// by its occurrence, or, when the playing file itself went, its successor.
    fn drop_from_queue(&mut self, gone: &std::collections::HashSet<String>) {
        // the engine may hold the next song from before the queue changed
        self.forget_preload();
        // before[p] is how many entries before position p stay in the queue, so
        // each position can be followed by its place among the kept entries
        let mut before = Vec::with_capacity(self.queue.len() + 1);
        let mut kept_count = 0;
        for item in &self.queue {
            before.push(kept_count);
            if !gone.contains(&item.target) {
                kept_count += 1;
            }
        }
        before.push(kept_count);
        let moved = |p: usize| before.get(p).copied().unwrap_or(kept_count);
        let playing_gone = self.index.is_some_and(|i| self.queue.get(i).is_some_and(|item| gone.contains(&item.target)));
        match self.index {
            // the file playing was trashed: it plays on to its end, and the next
            // item of the queue is the one that follows it
            Some(i) if playing_gone => self.detached = Some(moved(i)),
            Some(i) => self.index = Some(moved(i)),
            None => self.detached = self.detached.map(moved),
        }
        if playing_gone {
            self.index = None;
        }
        self.queue.retain(|i| !gone.contains(&i.target));
    }

    /// The music process has neither started nor failed yet.
    fn music_pending(&self) -> bool {
        self.engine.is_none() && self.problem.is_none()
    }

    /// Keeps `item` as the one on now until the engine it needs has started.
    fn hold(&mut self, at: Option<usize>, item: Item, count: bool) {
        for e in [&self.engine, &self.video].into_iter().flatten() {
            e.stop();
        }
        self.finish_playback();
        self.index = at;
        self.station = None;
        self.radio.forget();
        self.now = Now { title: item.title.clone(), artist: item.artist.clone(), ..Default::default() };
        self.playing = Some(item);
        self.confirmed_pos = 0.0;
        self.awaiting_start = true;
        self.waiting = Some(count);
        let starting = if self.video_failed {
            "The player engine is still starting."
        } else {
            self.show_section(Section::Videos);
            "The video engine is starting."
        };
        self.notice = Some(starting.into());
    }

    /// Starts the held item once there is an engine, or none, for it to go to.
    fn resume(&mut self) {
        let (Some(count), Some(item)) = (self.waiting, self.playing.clone()) else { return };
        if route(item.kind == Kind::Video, self.video.is_some(), self.video_failed, self.music_pending()) != Route::Wait {
            self.start_item(self.index, item, count);
        }
    }

    fn play_list(&mut self, items: Vec<Item>, at: usize) {
        self.queue = items;
        self.fail_streak = 0;
        self.play_index(at);
        if self.video_on {
            self.show_section(Section::Videos);
        }
    }

    /// Nothing is playing any more: the picture goes and Videos shows the library again.
    fn finish_playback(&mut self) {
        self.note_position();
        self.preloaded = None;
        self.playback += 1;
        self.radio.forget();
        self.index = None;
        self.detached = None;
        self.playing = None;
        self.now = Now::default();
        self.video_on = false;
        self.clear_frame();
        self.clear_media();
        if self.waiting.take().is_some() {
            self.notice = None;
        }
    }

    /// Hands the engine the song that comes next, shortly before this one ends,
    /// so it can go on without a gap. Only songs from files on this computer, and
    /// not when this one repeats.
    fn maybe_preload(&mut self) {
        if !self.settings.gapless || self.preloaded.is_some() || self.video_on || self.waiting.is_some() || self.awaiting_start || self.repeat == Repeat::One {
            return;
        }
        let (Some(i), Some(engine)) = (self.index, self.engine.clone()) else { return };
        let n = self.queue.len();
        let plain = |item: &Item| !item.stream && item.kind == Kind::Audio;
        if self.on_radio() || !self.queue.get(i).is_some_and(plain) || self.now.dur < 20.0 || self.now.dur - self.now.pos > 12.0 {
            return;
        }
        let next = if self.shuffle && n > 1 {
            let j = pseudo_random(n);
            if j == i { (j + 1) % n } else { j }
        } else if i + 1 < n {
            i + 1
        } else if self.repeat == Repeat::All {
            0
        } else {
            return;
        };
        let Some(item) = self.queue.get(next).filter(|item| plain(item)) else { return };
        engine.preload(&item.target);
        self.preloaded = Some((next, item.target.clone()));
    }

    /// What comes next may have changed (the queue, shuffle, repeat or the
    /// gapless setting): the engine lets go of the song it was given ahead of
    /// time, and keeps playing this one. A new one is chosen near the end again.
    fn forget_preload(&mut self) {
        if self.preloaded.take().is_some() {
            if let Some(engine) = &self.engine {
                engine.drop_preload();
            }
        }
    }

    /// The engine went on to the song it was given ahead of time: follow it
    /// without loading anything. False when there is none, or the queue changed
    /// since, and the usual step is taken.
    fn adopt_preloaded(&mut self) -> bool {
        let Some((j, target)) = self.preloaded.take() else { return false };
        if self.index.is_none() || self.on_radio() || self.queue.get(j).is_none_or(|item| item.target != target) {
            return false;
        }
        self.adopting = true;
        self.dispatch(j, true);
        self.adopting = false;
        true
    }

    /// Move to another item. `ended` means the current one finished by itself;
    /// `failed` that it could not be played, which never repeats it.
    fn step(&mut self, forward: bool, ended: bool, failed: bool) {
        let n = self.queue.len();
        if let Some(next) = self.detached.take() {
            // the song that was playing is gone from the queue; `next` is the first
            // item that comes after its place, and the one before it goes back
            if forward {
                if next < n {
                    return self.play_index(next);
                }
                if n > 0 && (self.repeat == Repeat::All || !ended) {
                    return self.play_index(0);
                }
                return self.finish_playback();
            }
            if n > 0 {
                let prev = if next == 0 { n - 1 } else { next - 1 };
                return self.play_index(prev);
            }
            return self.finish_playback();
        }
        let Some(i) = self.index else {
            // the queue was cleared while this was playing
            if ended {
                self.finish_playback();
            }
            return;
        };
        if n == 0 {
            return;
        }
        if failed {
            self.fail_streak += 1;
            if self.fail_streak >= n {
                // every item failed in a row: stop, and leave the notice up
                self.finish_playback();
                return;
            }
        }
        if self.on_radio() && ended {
            return; // a station that ended dropped; the notice says so
        }
        if ended && !failed && self.repeat == Repeat::One {
            return self.play_index(i);
        }
        let next = if self.shuffle && n > 1 {
            let mut j = pseudo_random(n);
            if j == i {
                j = (j + 1) % n;
            }
            Some(j)
        } else if forward {
            if i + 1 < n { Some(i + 1) } else if self.repeat == Repeat::All || !ended { Some(0) } else { None }
        } else if i > 0 {
            Some(i - 1)
        } else {
            Some(n - 1)
        };
        match next {
            Some(j) => {
                let keep = if failed { self.notice.clone() } else { None };
                self.play_index(j);
                if keep.is_some() {
                    self.notice = keep; // play_index clears it, the error should stay readable
                }
            }
            None => self.finish_playback(),
        }
    }

    fn engine_event(&mut self, e: engine::Event) {
        use engine::Event as E;
        match e {
            E::Ready(eng) => {
                eng.set("volume", json!(self.volume));
                eng.set("mute", json!(self.muted));
                // The saved output is applied only once mpv lists it (E::Devices);
                // if it is gone, mpv keeps its automatic choice.
                self.pending_device = std::fs::read_to_string(device_path()).ok().map(|d| d.trim().to_string()).filter(|d| !d.is_empty() && d != "auto");
                self.prepare_engine(&eng);
                self.engine = Some(eng);
                self.problem = None;
                self.resume();
                self.start_queue();
            }
            E::Pause(p) => self.now.paused = p,
            E::Time(t) => {
                self.now.pos = t;
                self.confirmed_pos = t;
                self.note_progress();
                self.maybe_preload();
            }
            E::Started => {
                self.awaiting_start = false;
                self.reset_tune();
                self.clear_media();
                self.start_speed();
            }
            E::Tracks(t) => self.media_tracks = t,
            E::Chapters(c) => self.chapters = c,
            E::Chapter(c) => self.chapter = c,
            E::LoopPoint(b, set) => {
                if b {
                    self.loop_b = set;
                } else {
                    self.loop_a = set;
                }
            }
            E::Rejected { id, why } => {
                if (engine::OPTION_ID..=engine::SHOT_ID).contains(&id) {
                    self.engine_refused(id, &why);
                } else if id == engine::SEEK_ID {
                    self.now.pos = self.confirmed_pos;
                    self.notice = Some(format!("The player did not accept that jump ({why})."));
                } else if id == engine::SUB_ID {
                    self.notice = Some(format!("That subtitle file could not be loaded ({why})."));
                } else if id >= engine::FILTER_ID {
                    // a late answer about an older filter says nothing about the newest one
                    if id == engine::FILTER_ID + self.filter_seq {
                        self.notice = Some(format!("That picture setting could not be applied ({why})."));
                        self.sent_filter = None;
                    }
                }
            }
            E::FrameRotation(degrees) => {
                self.frame_rotation = degrees;
                self.apply_filter();
            }
            E::TrackRotation(degrees) => {
                self.track_rotation = degrees;
                self.apply_filter();
            }
            E::Duration(d) => self.now.dur = d,
            E::Volume(v) => self.volume = v,
            E::Mute(m) => self.muted = m,
            E::Speed(v) => self.speed = v,
            E::Devices(d) => {
                if let Some(want) = self.pending_device.take() {
                    if d.iter().any(|(n, _)| *n == want) {
                        for eng in [&self.engine, &self.video].into_iter().flatten() {
                            eng.set("audio-device", json!(want));
                        }
                        self.device = want;
                    }
                }
                self.devices = d;
            }
            E::Device(d) => self.device = d,
            // kept by `handle`, which knows which engine sent it
            E::Stat(..) => {}
            E::Title(t) => {
                // a station keeps its saved name; what it sends is often a file name
                if !t.is_empty() && self.now.title.is_empty() {
                    self.now.title = t;
                }
            }
            E::Artist(a) => {
                if !a.is_empty() && !self.on_radio() {
                    self.now.artist = a;
                }
            }
            E::Album(a) => {
                if !self.on_radio() {
                    self.now.album = a;
                }
            }
            E::StreamTitle(t) => self.now.stream_title = t,
            E::HasVideo(v) => {
                if v && !self.now.has_video {
                    self.hide_video_queue = false;
                }
                self.now.has_video = v;
            }
            E::Loaded => {
                self.awaiting_start = false;
                self.notice = notice_for_next_item(self.notice.take(), self.mini);
                self.fail_streak = 0;
                self.station_loaded();
                self.continue_where_left();
            }
            E::ShotSaved => self.shot_saved(),
            // The end of the file that was just replaced, not of the new one.
            E::Ended { .. } if self.awaiting_start => {}
            E::Ended { error: Some(why) } => {
                // a station that was playing is tried again, and says so itself
                if self.station_dropped() {
                    return;
                }
                self.notice = Some(match self.station {
                    Some(i) => format!("{} could not be played ({why}). Check the address in Radio.", self.stations.get(i).map(|s| s.name.as_str()).unwrap_or("The station")),
                    None => format!("{} could not be played ({why}).", self.now.title),
                });
                // the queue is never stepped past a station
                if !self.on_radio() {
                    self.step(true, true, true);
                }
            }
            E::Ended { error: None } => {
                if self.adopt_preloaded() {
                    return;
                }
                if !self.station_dropped() {
                    self.step(true, true, false);
                }
            }
            E::Failed(why) => {
                self.engine = None;
                self.stats_music.clear();
                self.problem = Some(why);
                self.resume();
                self.start_queue();
            }
        }
    }

    /// The engine that plays what is on now: the video one while a video is shown.
    fn active(&self) -> Option<engine::Engine> {
        // a held item is on no engine yet
        if self.waiting.is_some() {
            return None;
        }
        if self.video_on { self.video.clone() } else { self.engine.clone() }
    }

    /// Plays what was given on the command line, once each engine has either
    /// started or given up, so a video file named at launch lands in the right
    /// one, and still plays when only the other engine could not start.
    fn start_queue(&mut self) {
        if self.begun || self.music_pending() || (self.video.is_none() && !self.video_failed) {
            return;
        }
        self.begun = true;
        if !self.start.is_empty() {
            self.opened_at = Some(std::time::Instant::now());
        }
        for target in std::mem::take(&mut self.start) {
            let p = Path::new(&target);
            let item = Item::new(p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or(target.clone()), String::new(), target.clone(), library::kind_of(p).unwrap_or(Kind::Audio));
            self.queue.push(item);
            self.forget_preload();
        }
        // something already on, even if it has left the queue, is not replaced
        if !self.queue.is_empty() && self.playing.is_none() {
            self.play_index(0);
        }
    }

    /// Something from the video engine.
    fn video_out(&mut self, out: video::Out) -> Task<Message> {
        use engine::Event as E;
        match out {
            video::Out::Event(E::Ready(eng)) => {
                eng.set("volume", json!(self.volume));
                eng.set("mute", json!(self.muted));
                if !self.device.is_empty() {
                    eng.set("audio-device", json!(self.device));
                }
                self.video = Some(eng);
                self.video_failed = false;
                self.fallback = None;
                // a new engine knows nothing of the turn or filter the last one had
                self.frame_rotation = 0;
                self.track_rotation = 0;
                self.sent_filter = Some(String::new());
                self.apply_picture_settings();
                if let Some(e) = self.video.clone() {
                    self.prepare_engine(&e);
                }
                self.resume();
                self.start_queue();
            }
            video::Out::Event(E::Failed(why)) => self.video_gone(&why),
            video::Out::Unavailable(why) => self.video_gone(&why),
            video::Out::Event(e) => {
                // the turn is followed even when nothing plays, so the next file cannot inherit a stale one,
                // and a refused filter is reported even when it was sent between files
                if self.video_on || matches!(e, E::FrameRotation(_) | E::TrackRotation(_)) || matches!(e, E::ShotSaved | E::Rejected { id: engine::OPTION_ID..=engine::SHOT_ID, .. }) || matches!(e, E::Rejected { id, .. } if id >= engine::FILTER_ID) {
                    self.engine_event(e);
                }
            }
            video::Out::Direct(on) => self.direct = on,
            #[cfg(windows)]
            video::Out::Drawer(card) => self.drawer = card,
            video::Out::Frame(picture, ticket) => {
                // until the new file starts, a picture on its way belongs to the one before
                if self.video_on && !self.awaiting_start {
                    self.frame_sent += 1;
                    let seq = self.frame_sent;
                    match picture {
                        // A big picture (a full-screen one) is copied to the graphics card on another thread, and a
                        // redraw before that is done shows nothing: the black flash. The last picture stays until
                        // this one is there.
                        video::Picture::Image(handle) => {
                            return cosmic::iced::runtime::image::allocate(handle.clone()).map(move |done| cosmic::Action::App(Message::FrameReady(seq, video::Picture::Image(handle.clone()), done.ok(), ticket.clone())));
                        }
                    }
                }
            }
        }
        Task::none()
    }

    /// Shows a picture once it is on the graphics card, unless a newer one is already shown or it belongs to an
    /// earlier file.
    fn frame_ready(&mut self, seq: u64, picture: video::Picture, held: Option<cosmic::iced::runtime::image::Allocation>) {
        if seq > self.frame_shown && self.video_on && !self.awaiting_start {
            self.frame_shown = seq;
            self.frame = Some(picture);
            self.frame_held = held;
        }
    }

    /// Forgets the shown picture and any still on their way to the graphics card.
    fn clear_frame(&mut self) {
        self.frame = None;
        self.frame_held = None;
        self.frame_shown = self.frame_sent;
    }

    /// The video engine could not start or stopped: videos open in mpv's own window.
    fn video_gone(&mut self, why: &str) {
        self.video = None;
        self.stats_video.clear();
        self.video_failed = true;
        self.note_position();
        let interrupted = if self.video_on { self.playing.take() } else { None };
        let at = self.index;
        if self.video_on {
            self.finish_playback();
        }
        self.fallback = Some(format!("Video cannot be shown inside this window ({why}). Videos open in their own window instead."));
        match interrupted {
            // the same play, started again from the beginning in mpv's own window
            Some(item) => self.start_item(at, item, false),
            None => self.resume(),
        }
        self.start_queue();
    }

    fn set_fullscreen(&mut self, on: bool) -> Task<Message> {
        let on = on && self.video_on;
        // full screen shows the picture, so it is no longer put aside for the list
        if on {
            self.video_hidden = false;
        }
        if self.fullscreen == on {
            return Task::none();
        }
        self.fullscreen = on;
        self.full_flag.store(on, std::sync::atomic::Ordering::Relaxed);
        self.last_activity = std::time::Instant::now();
        match self.core.main_window_id() {
            Some(id) => cosmic::iced::window::set_mode(id, if on { cosmic::iced::window::Mode::Fullscreen } else { cosmic::iced::window::Mode::Windowed }),
            None => Task::none(),
        }
    }

    fn do_action(&mut self, a: Action) -> Task<Message> {
        let eng = self.active();
        let send = |f: &dyn Fn(&engine::Engine)| {
            if let Some(e) = &eng {
                f(e)
            }
        };
        match a {
            Action::Prompt(k) => self.ask = Some((k, String::new())),
            Action::Pick(job) => {
                let playback = self.playback;
                return Task::future(async move { cosmic::Action::App(Message::Picked(job, playback, pick::pick(job).await)) });
            }
            Action::Quit => {
                self.shutdown();
                return cosmic::iced::exit();
            }
            Action::AddStation => {
                self.show_section(Section::Radio);
                self.radio.form = Some(Default::default());
            }
            Action::PlayPause => {
                // Same as the button in the bar: with a queue and nothing
                // playing it starts the first item, otherwise it pauses or resumes.
                if self.playing.is_none() && !self.queue.is_empty() {
                    self.fail_streak = 0;
                    self.play_index(0);
                } else {
                    send(&|e| e.toggle("pause"));
                }
            }
            Action::Stop => {
                send(&|e| e.stop());
                self.awaiting_start = false;
                self.station = None;
                self.finish_playback();
            }
            Action::Next => {
                self.fail_streak = 0;
                self.step(true, false, false)
            }
            Action::Prev => {
                if self.now.pos > 3.0 {
                    send(&|e| e.seek_to(0.0));
                } else {
                    self.fail_streak = 0;
                    self.step(false, false, false)
                }
            }
            Action::ToggleQueue => {
                if self.show_queue {
                    self.show_queue = false;
                    self.hide_video_queue = true;
                } else if self.inline_queue() {
                    self.hide_video_queue = true;
                } else {
                    self.show_queue = true;
                    self.hide_video_queue = false;
                }
            }
            Action::ToggleDevices => self.show_devices = !self.show_devices,
            Action::ToggleMini => {
                // Each mode keeps the place it was last left at, so coming back finds it again.
                if self.mini {
                    self.mini_at = self.window_at;
                } else {
                    self.full_at = self.window_at;
                }
                self.mini = !self.mini;
                if let Some(id) = self.core.main_window_id() {
                    // The view's `sizer` asks for the size and holds the window's
                    // limits to it (see sizer.rs and `WindowSized`). A maximised
                    // window ignores a new size.
                    let size = if self.mini { MINI_SIZE } else { FULL_SIZE };
                    self.pending_size = Some(size);
                    self.size_switch = self.size_switch.wrapping_add(1);
                    let at = if self.mini { self.mini_at } else { self.full_at };
                    if !cfg!(unix) {
                        // Windows steps the window to its new size and place over a short
                        // time, so the switch is not a jump. The minimum is lowered meanwhile,
                        // so the steps are not held back; the end puts the usual limits back.
                        if !self.mini {
                            // a switch to mini still stepping down is called off
                            self.anim = None;
                            // Going to the full player is immediate: `PlaceWindow` gives the window its
                            // size and place in one call, with no hide, fade or steps in between.
                            // Windows shows a grown window before the app can draw into it, so the
                            // window is cloaked meanwhile: it keeps drawing but is not shown. It is
                            // shown again once it has been drawn at its new size (`WindowResized`),
                            // or after a short while at most.
                            no_window_fade();
                            set_cloaked(true);
                            self.reveal_pending = true;
                            let unlimit = cosmic::iced::window::set_max_size(id, None);
                            let place = cosmic::iced::window::monitor_size(id).map(move |m| cosmic::Action::App(Message::PlaceWindow(id, at, size, m)));
                            let at_most = Task::future(async {
                                tokio::time::sleep(std::time::Duration::from_millis(300)).await;
                                cosmic::Action::App(Message::Reveal)
                            });
                            return Task::batch([unlimit.chain(place), at_most]);
                        }
                        // Going to mini steps the window down to its new size, which uncovers nothing.
                        let from = self.shown_size.unwrap_or(size);
                        self.anim = Some(Anim { from, to: size, from_at: self.window_at, to_at: at, step: 0 });
                        let loosen = cosmic::iced::window::set_min_size(id, Some(Size::new(1.0, 1.0))).chain(cosmic::iced::window::set_max_size(id, None));
                        let start = Task::done(cosmic::Action::App(Message::AnimTick));
                        return cosmic::iced::window::maximize(id, false).chain(loosen).chain(start);
                    }
                    // Wayland resizes through the sizer.
                    let nudge = Task::done(cosmic::Action::App(Message::Nudge));
                    let place = cosmic::iced::window::monitor_size(id).map(move |m| cosmic::Action::App(Message::PlaceWindow(id, at, size, m)));
                    let switch = if self.mini { cosmic::iced::window::maximize(id, false).chain(nudge) } else { nudge };
                    return switch.chain(place);
                }
            }
            Action::Show(s) => self.show_section(s),
            Action::Back10 => send(&|e| e.seek_by(-10.0)),
            Action::Back60 => send(&|e| e.seek_by(-60.0)),
            Action::Fwd60 => send(&|e| e.seek_by(60.0)),
            Action::Fwd10 => send(&|e| e.seek_by(10.0)),
            Action::Faster => send(&|e| e.command(vec![json!("multiply"), json!("speed"), json!(1.1)])),
            Action::Slower => send(&|e| e.command(vec![json!("multiply"), json!("speed"), json!(1.0 / 1.1)])),
            Action::NormalSpeed => send(&|e| e.set("speed", json!(1.0))),
            Action::VolUp => self.set_volume((self.volume + 5.0).min(130.0)),
            Action::VolDown => self.set_volume((self.volume - 5.0).max(0.0)),
            Action::Mute => {
                // both engines, so what is muted stays muted when playback moves between them
                self.muted = !self.muted;
                for e in [&self.engine, &self.video].into_iter().flatten() {
                    e.set("mute", json!(self.muted));
                }
            }
            Action::ClearQueue => {
                if self.waiting.is_some() {
                    self.finish_playback();
                }
                self.forget_preload();
                self.queue.clear();
                self.index = None;
                // the song playing on ends the queue: there is no continuation left
                self.detached = None;
            }
            Action::Fullscreen => {
                if self.video_on {
                    return self.set_fullscreen(!self.fullscreen);
                }
                send(&|e| e.toggle("fullscreen"))
            }
            Action::About => self.about = !self.about,
            Action::NowPlaying => {
                if self.video_on {
                    self.show_section(Section::Videos);
                } else {
                    self.show_queue = true;
                    self.hide_video_queue = false;
                }
            }
            Action::ToggleSidebar => self.hide_sidebar = !self.hide_sidebar,
            Action::Screenshot => self.take_screenshot(),
            Action::NextSubtitles => send(&|e| e.command(vec![json!("cycle"), json!("sub")])),
            Action::ShowInFolder => {
                if let Some(path) = self.local_file() {
                    return cosmic::iced::Task::future(menus::show_in_folder(path)).discard();
                }
            }
            Action::Minimise => {
                if let Some(id) = self.core.main_window_id() {
                    return cosmic::iced::window::minimize(id, true);
                }
            }
            Action::Maximise if self.mini => {}
            Action::Maximise => {
                if let Some(id) = self.core.main_window_id() {
                    return cosmic::iced::window::toggle_maximize(id);
                }
            }
        }
        Task::none()
    }

    /// The notices and errors shown in the status bar, most important first.
    fn messages(&self) -> impl Iterator<Item = &String> {
        self.problem.as_ref().or(self.notice.as_ref()).into_iter().chain(self.fallback.as_ref()).chain(self.history_problem.as_ref())
    }

    /// Every notice and error that is up, shown or not, to tell when a new one comes.
    fn all_messages(&self) -> impl Iterator<Item = &String> {
        [&self.problem, &self.notice, &self.fallback, &self.history_problem].into_iter().flatten()
    }

    /// Whether the playlist opens beside the video list while a video plays.
    fn inline_queue(&self) -> bool {
        self.pages.is_empty() && self.section == Section::Videos && self.now.has_video && !self.show_queue && !self.hide_video_queue && !self.queue.is_empty()
    }

    fn set_volume(&mut self, v: f64) {
        self.volume = v;
        for e in [&self.engine, &self.video].into_iter().flatten() {
            e.set("volume", json!(v));
        }
    }

    fn submit_ask(&mut self) {
        // an empty answer keeps the window open, its field still waiting
        if self.ask.as_ref().is_none_or(|(_, value)| value.trim().is_empty()) {
            return;
        }
        let Some((kind, value)) = self.ask.take() else { return };
        self.apply_ask(kind, value.trim().to_string());
    }

    /// A file dialog answered. A dialog that could not open (no portal) falls
    /// back to typing the path, so nothing is lost.
    /// Looks through the library folders again. Titles and pictures follow once
    /// the files are listed, so the lists show up first.
    fn start_scan(&mut self) -> Task<Message> {
        self.scan_id += 1;
        self.scanning = true;
        let id = self.scan_id;
        let roots = self.settings.roots();
        Task::future(async move {
            let (found, skipped) = tokio::task::spawn_blocking(move || run_scan(roots)).await.unwrap_or_default();
            cosmic::Action::App(Message::Scanned(id, found, skipped))
        })
    }

    /// Titles and pictures for the files just listed, in the background.
    fn enrich(&self, tracks: &[Track]) -> Task<Message> {
        let id = self.scan_id;
        let mut jobs = Vec::new();
        if self.settings.use_tags {
            let t = tracks.to_vec();
            jobs.push(Task::future(async move {
                let tagged = tokio::task::spawn_blocking(move || tags::apply(t)).await;
                match tagged {
                    Ok(v) => cosmic::Action::App(Message::Tagged(id, v)),
                    Err(_) => cosmic::Action::App(Message::Tagged(id, Vec::new())),
                }
            }));
        }
        if self.settings.show_covers {
            let t = tracks.to_vec();
            jobs.push(Task::future(async move {
                let found = tokio::task::spawn_blocking(move || tags::covers(&t)).await.unwrap_or_default();
                cosmic::Action::App(Message::Covers(id, found))
            }));
        }
        Task::batch(jobs)
    }

    fn save_settings(&mut self) {
        if let Err(e) = self.settings.save() {
            tracing::warn!("could not save settings: {e}");
            self.notice = Some("The settings could not be saved, so they will be back as they were next time.".into());
        }
    }

    fn add_library_folder(&mut self, dir: &str) {
        if !Path::new(dir).is_dir() {
            self.notice = Some(format!("{dir} is not a folder."));
            return;
        }
        if self.settings.add_folder(dir) {
            self.save_settings();
            self.scan_wanted = true;
        } else {
            self.notice = Some("That folder is already in the library.".into());
        }
    }

    fn picked(&mut self, job: pick::Job, playback: u64, r: pick::Picked) {
        use pick::Job;
        if matches!(job, Job::Subtitles) && playback != self.playback {
            if !matches!(r, Ok(None)) {
                self.notice = Some(STALE_SUBTITLE.into());
            }
            return;
        }
        let kind = match job {
            Job::LibraryFolder => {
                match r {
                    Ok(Some(dir)) => self.add_library_folder(&dir),
                    Ok(None) => {}
                    Err(why) => {
                        tracing::warn!("file dialog unavailable: {why}");
                        self.notice = Some("The file dialog could not open, so type the path instead.".into());
                        self.ask = Some((Ask::LibraryFolder, String::new()));
                    }
                }
                return;
            }
            Job::ShotFolder => {
                match r {
                    Ok(Some(dir)) => self.picked_shot_folder(dir),
                    Ok(None) => {}
                    Err(why) => {
                        tracing::warn!("file dialog unavailable: {why}");
                        self.notice = Some("The file dialog could not open, so the screenshot folder is unchanged.".into());
                    }
                }
                return;
            }
            Job::File | Job::Folder => Ask::Open,
            Job::Playlist => Ask::ImportPlaylist,
            Job::Stations => Ask::ImportStations,
            Job::SavePlaylist => Ask::ExportPlaylist,
            Job::SaveStations => Ask::ExportStations,
            Job::Subtitles => Ask::Subtitles(playback),
            // the tag editor asks for its own picture
            Job::Cover => return,
        };
        match r {
            Ok(Some(path)) => self.apply_ask(kind, path),
            Ok(None) => {}
            Err(why) => {
                tracing::warn!("file dialog unavailable: {why}");
                self.notice = Some("The file dialog could not open, so type the path instead.".into());
                self.ask = Some((kind, String::new()));
            }
        }
    }

    fn clear_media(&mut self) {
        self.media_tracks.clear();
        self.chapters.clear();
        self.chapter = -1;
        self.loop_a = false;
        self.loop_b = false;
        self.bar_menu = None;
    }

    /// The video picture is on screen: in full screen, or on the Videos page
    /// of the full player.
    fn picture_on_screen(&self) -> bool {
        self.video_on && !self.video_hidden && (self.fullscreen || (!self.mini && self.pages.is_empty() && self.section == Section::Videos))
    }

    /// Gives the video engine the turn and colour filter, when it differs from what it has.
    fn apply_filter(&mut self) {
        let Some(e) = &self.video else { return };
        if self.direct {
            // drawing on the graphics card, mpv turns and colours the picture itself
            e.set("video-rotate", json!(self.rotation));
            for (colour, value) in video::COLOURS.iter().zip(self.colours) {
                e.set(colour.property(), json!(value));
            }
            return;
        }
        let turn = video::picture_turn(video::file_turn(self.frame_rotation, self.track_rotation), self.rotation);
        let filter = video::picture_filter(turn, &self.colours);
        if self.sent_filter.as_ref() != Some(&filter) {
            self.filter_seq += 1;
            e.set_filter(&filter, self.filter_seq);
            self.sent_filter = Some(filter);
        }
    }

    /// The picture settings kept from one run to the next: deinterlacing and scaling.
    fn apply_picture_settings(&self) {
        let Some(e) = &self.video else { return };
        e.set("deinterlace", json!(if self.settings.deinterlace { "yes" } else { "no" }));
        let (_, zimg, scaler) = video::SCALINGS[video::scaling_index(&self.settings.scaling)];
        e.set("sws-allow-zimg", json!(zimg));
        e.set("sws-scaler", json!(scaler));
    }

    /// mpv keeps delays, subtitle size and filters from one file to the next; each new file starts from the defaults.
    fn reset_tune(&mut self) {
        let aspect = settings::index_of(&video::ASPECTS, &self.settings.aspect);
        let encoding = settings::index_of(&video::ENCODINGS, &self.settings.encoding);
        if let Some(e) = &self.video {
            if self.aspect != aspect {
                e.set("video-aspect-override", json!(video::ASPECTS[aspect].1));
            }
            if self.encoding != encoding {
                e.set("sub-codepage", json!(video::ENCODINGS[encoding].1));
            }
        }
        self.aspect = aspect;
        self.encoding = encoding;
        self.rotation = 0;
        self.colours = self.settings.picture_colours();
        self.apply_filter();
        if self.sub_color != 0 {
            self.sub_color = 0;
            if let Some(e) = &self.video {
                e.set("sub-color", json!(video::SUB_COLORS[0].1));
            }
        }
        for (i, t) in TUNES.iter().enumerate() {
            let value = self.tune_default(*t);
            if self.tune[i] != value {
                self.tune[i] = value;
                if let Some(e) = &self.video {
                    e.set(t.property(), json!(value));
                }
            }
        }
    }

    fn go_to(&mut self, typed: &str) {
        match (menus::parse_time(typed), self.active()) {
            (Some(at), Some(e)) => e.seek_to(at),
            (None, _) => self.notice = Some("That time could not be read. Type it like 1:23 or 83.".into()),
            _ => {}
        }
    }

    fn apply_ask(&mut self, kind: Ask, value: String) {
        if value.is_empty() {
            return;
        }
        // names, not paths
        match kind {
            Ask::NewPlaylist => return self.create_playlist(&value),
            Ask::RenamePlaylist(id) => return self.rename_playlist(id, &value),
            Ask::GoTo => return self.go_to(&value),
            _ => {}
        }
        let path = expand_tilde(&open_target(&value));
        match kind {
            Ask::NewPlaylist | Ask::RenamePlaylist(_) | Ask::GoTo => {}
            Ask::LibraryFolder => self.add_library_folder(&path.to_string_lossy()),
            Ask::Subtitles(playback) if playback != self.playback => self.notice = Some(STALE_SUBTITLE.into()),
            Ask::Subtitles(_) => match (&self.video, path.is_file()) {
                (Some(e), true) => e.add_subtitle(&path.to_string_lossy()),
                (_, false) => self.notice = Some("That subtitle file was not found.".into()),
                _ => {}
            },
            Ask::Open => {
                if library::valid_stream_url(&value) {
                    self.station = None;
                    self.play_list(vec![Item::new(value.clone(), String::new(), value, Kind::Audio)], 0);
                } else if path.is_dir() {
                    let found = library::scan(&path);
                    if found.is_empty() {
                        self.notice = Some("No music or videos found in that folder.".into());
                    } else {
                        self.play_list(found.iter().map(Item::from).collect(), 0);
                    }
                } else if path.is_file() && path.to_str().is_none() {
                    self.notice = Some("That file name is not plain text, so the player cannot open it from here.".into());
                } else if path.is_file() {
                    let kind = library::kind_of(&path).unwrap_or(Kind::Audio);
                    let title = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    self.play_list(vec![Item::new(title, String::new(), path.to_string_lossy().into_owned(), kind)], 0);
                } else {
                    self.notice = Some(format!("{value} was not found."));
                }
            }
            Ask::ImportPlaylist => match std::fs::read_to_string(&path) {
                Ok(text) => {
                    let base = path.parent().unwrap_or(Path::new("."));
                    let items: Vec<Item> = library::parse_playlist(&text, base)
                        .into_iter()
                        .map(|t| Item::new(Path::new(&t).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or(t.clone()), String::new(), t.clone(), library::kind_of(Path::new(&t)).unwrap_or(Kind::Audio)))
                        .collect();
                    if items.is_empty() {
                        self.notice = Some("That playlist has nothing in it.".into());
                    } else {
                        self.show_queue = true;
                        self.play_list(items, 0);
                    }
                }
                Err(e) => self.notice = Some(format!("The playlist could not be read: {e}")),
            },
            Ask::ExportPlaylist => {
                // the file is always M3U, so a .pls name would hold the wrong contents
                let path = if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("pls")) { path.with_extension("m3u") } else { path };
                let list: Vec<(String, String)> = self.queue.iter().map(|i| (i.title.clone(), absolute_target(&i.target))).collect();
                self.notice = Some(match library::write_m3u(&list) {
                    Ok(text) => match std::fs::write(&path, text) {
                        Ok(()) => format!("Saved {}.", path.display()),
                        Err(e) => format!("The playlist could not be saved: {e}"),
                    },
                    Err(why) => format!("The playlist was not saved: {why}"),
                });
            }
            Ask::ImportStations => match std::fs::read_to_string(&path) {
                Ok(text) => {
                    let mut added = 0;
                    for s in library::import_stations(&text) {
                        if !self.stations.iter().any(|x| x.url == s.url) {
                            self.stations.push(s);
                            added += 1;
                        }
                    }
                    self.save_stations();
                    self.load_logos();
                    if self.notice.is_none() {
                        self.notice = Some(format!("Added {added} station{}.", if added == 1 { "" } else { "s" }));
                    }
                }
                Err(e) => self.notice = Some(format!("The stations file could not be read: {e}")),
            },
            Ask::ExportStations => {
                let body = if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("m3u") || e.eq_ignore_ascii_case("m3u8")) {
                    library::write_m3u(&self.stations.iter().map(|s| (s.name.clone(), s.url.clone())).collect::<Vec<_>>())
                } else {
                    Ok(serde_json::to_string_pretty(&self.stations).unwrap_or_default())
                };
                self.notice = Some(match body {
                    Ok(body) => match std::fs::write(&path, body) {
                        Ok(()) => format!("Saved {}.", path.display()),
                        Err(e) => format!("The stations could not be saved: {e}"),
                    },
                    Err(why) => format!("The stations were not saved: {why}"),
                });
            }
        }
    }

    fn toggle_favourite(&mut self, path: String) {
        if !self.favourites.remove(&path) {
            self.favourites.insert(path);
        }
        self.save_favourites();
    }

    fn save_favourites(&mut self) {
        if let Some(dir) = favourites_path().parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let mut sorted: Vec<&String> = self.favourites.iter().collect();
        sorted.sort();
        if let Err(e) = std::fs::write(favourites_path(), serde_json::to_string(&sorted).unwrap_or_default()) {
            self.notice = Some(format!("Your favourite songs could not be saved: {e}"));
        }
    }

    fn save_stations(&mut self) {
        if self.stations_error {
            // stations.json is there but could not be read: keep it as it is
            // instead of replacing it with an empty list.
            self.notice = Some("Your saved stations could not be read, so changes are not saved. Fix or move stations.json in the player's settings folder.".into());
            return;
        }
        if let Err(e) = library::save_stations(&self.stations) {
            self.notice = Some(format!("The stations could not be saved: {e}"));
        }
    }

    // ---- views ----

    fn transport(&self) -> Element<'_, Message> {
        // the prototype's `.ctl`: a 30 px disc with a 14 px glyph; play is 38 px
        let ctl = |name: &'static str, label: &'static str, msg: Message, side: f32, glyph: u16, class: theme::Button| {
            button::custom(container(crate::icons::icon(name, glyph)).width(Length::Fill).height(Length::Fill).align_x(Alignment::Center).align_y(Alignment::Center))
                .width(Length::Fixed(side))
                .height(Length::Fixed(side))
                .padding(0)
                .name(label)
                .on_press(msg)
                .class(class)
        };
        let icon_btn = |name: &'static str, label: &'static str, msg: Message| ctl(name, label, msg, 30.0, 14, palette::disc(false));
        let play_icon = if self.now.paused || self.playing.is_none() { "media-playback-start-symbolic" } else { "media-playback-pause-symbolic" };
        let left = row::with_capacity(5)
            .spacing(6)
            .align_y(Alignment::Center)
            .push(icon_btn("media-playlist-shuffle-symbolic", if self.shuffle { "Shuffle, on" } else { "Shuffle, off" }, Message::Shuffle).class(palette::disc(self.shuffle)))
            .push(icon_btn("media-skip-backward-symbolic", "Previous", Message::Prev))
            .push(ctl(play_icon, if self.now.paused { "Play" } else { "Pause" }, Message::PlayPause, 38.0, 16, palette::play_disc()))
            .push(icon_btn("media-skip-forward-symbolic", "Next", Message::Next))
            .push(icon_btn(
                if self.repeat == Repeat::One { "media-playlist-repeat-song-symbolic" } else { "media-playlist-repeat-symbolic" },
                match self.repeat {
                    Repeat::Off => "Repeat, off",
                    Repeat::All => "Repeat, all",
                    Repeat::One => "Repeat, one",
                },
                Message::Repeat,
            ).class(palette::disc(self.repeat != Repeat::Off)));

        let shown = self.shown();
        let title = if self.playing.is_some() || self.station.is_some() { shown.title.clone() } else { "Nothing playing".to_string() };
        let sub = shown.sub.clone();
        let shown = self.drag.map(f64::from).unwrap_or(if self.now.dur > 0.0 { self.now.pos / self.now.dur } else { 0.0 });
        let live = self.on_radio() && self.now.dur <= 0.0;
        use cosmic::iced::widget::text::Wrapping;
        let mut centre = column::with_capacity(3)
            .spacing(2)
            .push(marquee(0, palette::strong(title.clone()).wrapping(Wrapping::None)))
            .push(marquee(1, palette::caption(sub).wrapping(Wrapping::None)));
        if !live {
            let seek = slider(0.0..=1.0f32, shown as f32, Message::SeekDrag)
                .name("Seek")
                .class(palette::video_slider())
                .step(0.001f32)
                .on_release(Message::SeekRelease)
                .width(Length::Fill);
            let time = |s: String, align: Alignment| container(palette::caption(s)).width(Length::Fixed(38.0)).align_x(align);
            centre = centre.push(
                row::with_capacity(3)
                    .spacing(8)
                    .padding([4, 0, 0, 0])
                    .align_y(Alignment::Center)
                    .push(time(fmt_time(shown * self.now.dur), Alignment::Start))
                    .push(seek)
                    .push(time(format!("-{}", fmt_time(self.now.dur - shown * self.now.dur)), Alignment::End)),
            );
        } else {
            centre = centre.push(container(palette::caption("Live")).padding([4, 0, 0, 0]));
        }
        let mut card = row::with_capacity(3).spacing(12).align_y(Alignment::Center);
        let art: Element<'_, Message> = match self.station_logo().or_else(|| self.playing_cover()) {
            Some(picture) => lapin_ux_ui::a11y::hidden(cosmic::widget::image(picture).width(40).height(40)),
            None => container(crate::icons::cover("audio-x-generic-symbolic", 20))
                .width(Length::Fixed(40.0))
                .height(Length::Fixed(40.0))
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .class(palette::cover(&title, 6.0))
                .into(),
        };
        card = card.push(art);
        card = card.push(centre.width(Length::Fill));
        if let Some(i) = self.station {
            let fav = self.stations.get(i).is_some_and(|s| s.favourite);
            card = card.push(icon_btn(if fav { "starred-symbolic" } else { "non-starred-symbolic" }, if fav { "Remove from favourites" } else { "Add to favourites" }, Message::Radio(radio_page::Msg::Favourite(i))));
        }
        if !self.on_radio() {
            if let Some(item) = &self.playing {
                let fav = self.favourites.contains(&item.target);
                card = card.push(icon_btn(if fav { "starred-symbolic" } else { "non-starred-symbolic" }, if fav { "Remove from favourites" } else { "Add to favourites" }, Message::ToggleFavourite(item.target.clone())));
            }
        }
        let volume = slider(0.0..=100.0f32, self.volume.min(100.0) as f32, Message::Volume).name("Volume").class(palette::video_slider()).width(Length::Fixed(110.0));
        let vol_icon = if self.muted || self.volume <= 0.0 { "audio-volume-muted-symbolic" } else { "audio-volume-high-symbolic" };
        // a narrow window lays the bar out as the mini player does: mute and the
        // slider stay, and the output device and queue are in the View menu
        let narrow = self.mini || self.window_width < NARROW_WIDTH;
        let mut right = row::with_capacity(4).spacing(4).align_y(Alignment::Center).push(icon_btn(vol_icon, "Mute", Message::Do(Action::Mute))).push(volume);
        // full screen shows only the picture and these controls, so there is no
        // panel to open
        if !self.fullscreen && !narrow {
            right = right
                .push(icon_btn("audio-headphones-symbolic", "Output device", Message::Do(Action::ToggleDevices)).class(palette::disc(self.show_devices)))
                .push(icon_btn("view-list-symbolic", "Queue", Message::Do(Action::ToggleQueue)).class(palette::disc(self.show_queue || self.inline_queue())));
        }
        let controls = row::with_capacity(3).spacing(12).align_y(Alignment::Center).push(left).push(container(card).width(Length::Fill).padding([8, 12]).class(palette::now_card())).push(right);
        let bar = container(controls).padding([8, 12]).width(Length::Fill).class(palette::panel());
        if self.mini {
            // the bar is the whole window below the title bar
            return lapin_ux_ui::a11y::group("Playback controls", bar.height(Length::Fill).align_y(Alignment::Center));
        }
        lapin_ux_ui::a11y::group("Playback controls", column::with_capacity(2).push(bar).push(palette::line()))
    }

    /// The section picked in the sidebar, when no page is open over it.
    fn section_view(&self) -> Element<'_, Message> {
        match self.section {
            Section::Videos => {
                if self.video_on && !self.video_hidden {
                    // the picture, with the playlist beside it
                    let mut r = row::with_capacity(2).push(container(self.video_page()).width(Length::Fill).height(Length::Fill));
                    if self.inline_queue() {
                        r = r.push(self.queue_panel());
                    }
                    r.into()
                } else {
                    // the video list has no title, so its Select button sits above it
                    let mut header = row::with_capacity(3).spacing(8).push(widget::Space::new().width(Length::Fill));
                    // a video that is playing with its picture hidden comes back from here
                    if self.video_on {
                        header = header.push(crate::palette::plain("Show video").on_press(Message::ToggleVideoView));
                    }
                    let header = header.push(self.select_button());
                    let list = column::with_capacity(2).height(Length::Fill).push(container(header).padding([8, 16, 0, 16])).push(self.track_rows("videos", self.visible_tracks(Kind::Video)));
                    let list: Element<'_, Message> = list.into();
                    // without the in-window player the picture is in mpv's own window
                    if self.inline_queue() {
                        row::with_capacity(2).push(container(list).width(Length::Fill)).push(self.queue_panel()).into()
                    } else {
                        list
                    }
                }
            }
            Section::Radio => self.radio_page(),
            Section::MadeForYou => self.made_for_you(),
            Section::Settings => self.settings_page(),
            _ => self.library_section(),
        }
    }

    /// Made for You: mixes from how often you played things, kept on this computer.
    /// The audio that has been played, most played first.
    fn played_ranked(&self) -> Vec<&Track> {
        let count = |t: &Track| self.plays.get(&t.path.to_string_lossy().into_owned()).copied().unwrap_or(0);
        let mut played: Vec<&Track> = self.tracks.iter().filter(|t| t.kind == Kind::Audio && count(t) > 0).collect();
        played.sort_by_key(|t| std::cmp::Reverse(count(t)));
        played
    }

    fn made_for_you(&self) -> Element<'_, Message> {
        let played = self.played_ranked();
        if played.is_empty() {
            return self.empty("Play some music and your mixes will show up here. Everything stays on this computer.");
        }
        let mut col = column::with_capacity(4).spacing(12).padding(16);
        let most: Vec<Item> = played.iter().take(MOST_PLAYED).map(|t| Item::from(*t)).collect();
        col = col.push(palette::h2("Most played"));
        let play_most = crate::palette::primary("Play the most played").on_press(Message::PlayList(std::sync::Arc::new(most), 0));
        col = col.push(widget::mouse_area(play_most).on_right_press(Message::MadeMenu(false)));
        if let Some(top) = played.first().map(|t| t.artist.clone()).filter(|a| !a.is_empty()) {
            let mix: Vec<Item> = self.tracks.iter().filter(|t| t.kind == Kind::Audio && t.artist == top).map(Item::from).collect();
            col = col.push(palette::h2(format!("More from {top}")));
            let play_mix = crate::palette::plain("Play this mix").on_press(Message::PlayList(std::sync::Arc::new(mix), 0));
            col = col.push(widget::mouse_area(play_mix).on_right_press(Message::MadeMenu(true)));
        }
        scrollable(col).height(Length::Fill).into()
    }

    /// The sound outputs, in a list that drops down under the headphones
    /// button. It scrolls when the window is too short to show them all.
    fn device_drawer(&self) -> Element<'_, Message> {
        let mut col = column::with_capacity(self.devices.len() + 1).spacing(2);
        if self.devices.is_empty() {
            col = col.push(container(text::caption("No sound outputs found")).padding([6, 12]));
        }
        for (name, desc) in &self.devices {
            let current = *name == self.device;
            col = col.push(button::custom(text::body(desc.clone()).ellipsize(pages::ONE_LINE)).width(Length::Fill).padding([6, 12]).class(palette::nav(current)).on_press(Message::SetDevice(name.clone())));
        }
        let panel = container(scrollable(col)).padding(6).width(Length::Fixed(DRAWER_WIDTH)).class(palette::menu(8.0));
        // a press between the outputs stays in the list
        let panel = widget::mouse_area(panel).on_press(Message::Activity);
        lapin_ux_ui::a11y::group("Output device", panel)
    }

    /// The picture, with the control bar laid over it. The bar is drawn over the
    /// picture (not beside it), so hiding it never changes the picture's size.
    fn video_page(&self) -> Element<'_, Message> {
        let size = self.video_size.clone();
        let frame = self.frame.clone();
        let show_bar = video::bar_visible(self.now.paused, self.last_activity.elapsed());
        let paused = self.now.paused;
        let title = if self.playing.is_some() || self.station.is_some() { self.shown().title } else { "Nothing playing".to_string() };
        let shown = self.drag.map(f64::from).unwrap_or(if self.now.dur > 0.0 { self.now.pos / self.now.dur } else { 0.0 });
        let live = self.on_radio() && self.now.dur <= 0.0;
        let fullscreen = self.fullscreen;
        let of_kind = |k: engine::TrackKind| self.media_tracks.iter().filter(move |t| t.kind == k).collect::<Vec<_>>();
        let audio = of_kind(engine::TrackKind::Audio);
        let subs = of_kind(engine::TrackKind::Subtitle);
        let videos = of_kind(engine::TrackKind::Video);
        let picture = cosmic::widget::responsive(move |sz| {
            size.store(video::pack_size(sz.width as u32, sz.height as u32), std::sync::atomic::Ordering::Relaxed);
            let inner: Element<'_, Message> = match &frame {
                // The last picture stretches into the box while the window
                // changes size, instead of sitting in black bars until the new one arrives.
                // mpv already letterboxes the picture itself, so steady playback looks the same.
                Some(video::Picture::Image(h)) => widget::image(h.clone()).width(Length::Fill).height(Length::Fill).content_fit(cosmic::iced::ContentFit::Fill).into(),
                None => container(text::body("Opening video")).center(Length::Fill).into(),
            };
            container(inner).width(Length::Fill).height(Length::Fill).class(theme::Container::custom(|_| cosmic::iced::widget::container::Style { background: Some(cosmic::iced::Color::BLACK.into()), ..Default::default() })).into()
        });
        // a tap plays or pauses, as on the video sites; a double-click still goes full screen
        let area = cosmic::widget::mouse_area(picture)
            .on_press(Message::PlayPause)
            .on_move(Message::Pointer)
            .on_double_click(Message::Pref(prefs::Msg::DoubleClick))
            .on_scroll(App::wheel_message)
            .on_right_press(Message::Menu(MenuId::Video));
        // the statistics layer is always there, so the layers above it keep their place
        let stats: Element<'_, Message> = if self.show_stats { self.stats_overlay() } else { column::with_capacity(0).into() };
        let mut layers = cosmic::iced::widget::stack![area, stats];
        // the bar stays while one of its menus, or the right-click menu, is open
        if show_bar || paused || self.bar_menu.is_some() || self.menu.is_some() {
            let (exit_icon, exit_label) = if fullscreen { ("view-restore-symbolic", "Leave full screen") } else { ("view-fullscreen-symbolic", "Full screen") };
            let mut bar_col = column::with_capacity(2).spacing(6).push(text::heading(title));
            if live {
                bar_col = bar_col.push(text::caption("Live"));
            } else {
                bar_col = bar_col.push(
                    row::with_capacity(3)
                        .spacing(8)
                        .align_y(Alignment::Center)
                        .push(text::caption(fmt_time(shown * self.now.dur)))
                        .push(slider(0.0..=1.0f32, shown as f32, Message::SeekDrag).name("Seek").class(palette::video_slider()).step(0.001f32).on_release(Message::SeekRelease).width(Length::Fill))
                        .push(text::caption(format!("-{}", fmt_time(self.now.dur - shown * self.now.dur)))),
                );
            }
            let play_icon = if paused || self.playing.is_none() { "media-playback-start-symbolic" } else { "media-playback-pause-symbolic" };
            let repeat_label = match self.repeat {
                Repeat::Off => "Repeat, off",
                Repeat::All => "Repeat, all",
                Repeat::One => "Repeat, one",
            };
            let loop_icon = if self.loop_a || self.loop_b { "media-playlist-repeat-symbolic" } else { "media-playlist-repeat-song-symbolic" };
            let volume_icon = if self.muted || self.volume <= 0.0 { "audio-volume-muted-symbolic" } else { "audio-volume-high-symbolic" };
            let volume = slider(0.0..=100.0f32, self.volume.min(100.0) as f32, Message::Volume).name("Volume").class(palette::video_slider()).width(Length::Fixed(90.0));
            let mut buttons = row::with_capacity(16)
                .spacing(6)
                .align_y(Alignment::Center)
                .push(bar_icon("media-playlist-shuffle-symbolic", if self.shuffle { "Shuffle, on" } else { "Shuffle, off" }, Message::Shuffle, self.shuffle))
                .push(bar_icon("media-skip-backward-symbolic", "Previous", Message::Prev, false))
                .push(bar_icon(play_icon, if paused { "Play" } else { "Pause" }, Message::PlayPause, false))
                .push(bar_icon("media-skip-forward-symbolic", "Next", Message::Next, false))
                .push(bar_icon(if self.repeat == Repeat::One { "media-playlist-repeat-song-symbolic" } else { "media-playlist-repeat-symbolic" }, repeat_label, Message::Repeat, self.repeat != Repeat::Off))
                .push(bar_icon(loop_icon, video::loop_label(self.loop_a, self.loop_b), Message::AbLoop, self.loop_a || self.loop_b))
                .push(button::text(video::speed_label(self.speed)).width(Length::Fixed(56.0)).class(palette::bar_button(false)).on_press(Message::Bar(BarMenu::Speed)));
            if self.chapters.len() > 1 {
                buttons = buttons.push(bar_icon("view-list-symbolic", "Chapters", Message::Bar(BarMenu::Chapters), false));
            }
            if videos.len() > 1 {
                buttons = buttons.push(bar_icon("video-x-generic-symbolic", "Video tracks", Message::Bar(BarMenu::Video), false));
            }
            if audio.len() > 1 {
                buttons = buttons.push(bar_icon("audio-x-generic-symbolic", "Audio tracks", Message::Bar(BarMenu::Audio), false));
            }
            if !subs.is_empty() {
                buttons = buttons.push(bar_icon("media-view-subtitles-symbolic", "Subtitles", Message::Bar(BarMenu::Subtitles), false));
            }
            buttons = buttons
                .push(bar_icon("image-x-generic-symbolic", "Picture", Message::Bar(BarMenu::Picture), false))
                .push(bar_icon("preferences-system-symbolic", "Adjust subtitles and sound delay", Message::Bar(BarMenu::Adjust), false))
                .push(widget::Space::new().width(Length::Fill))
                .push(bar_icon(volume_icon, "Mute", Message::Do(Action::Mute), false))
                .push(volume)
                .push(bar_icon(exit_icon, exit_label, Message::ToggleFullscreen, false));
            // Where each panel's button sits along the bar, so its panel opens over it.
            // Everything before the spacer has a fixed width and gap, so the places add up.
            let area = video::unpack_size(self.video_size.load(std::sync::atomic::Ordering::Relaxed)).0 as f32;
            let mut hosts: Vec<(BarMenu, f32)> = Vec::new();
            let mut x = 12.0_f32 + 6.0 * (BAR_ICON_W + BAR_GAP_W);
            hosts.push((BarMenu::Speed, x + 28.0));
            x += 56.0 + BAR_GAP_W;
            for (menu, shown) in [(BarMenu::Chapters, self.chapters.len() > 1), (BarMenu::Video, videos.len() > 1), (BarMenu::Audio, audio.len() > 1), (BarMenu::Subtitles, !subs.is_empty()), (BarMenu::Picture, true), (BarMenu::Adjust, true)] {
                if shown {
                    hosts.push((menu, x + BAR_ICON_W / 2.0));
                    x += BAR_ICON_W + BAR_GAP_W;
                }
            }
            let host_at = |menu: BarMenu| hosts.iter().find(|(m, _)| *m == menu).map_or(0.0, |(_, at)| *at);
            let bar_box = container(column::with_capacity(2).spacing(8).push(bar_col).push(buttons)).padding([8, 12]).width(Length::Fill).class(palette::video_bar());
            let mut overlay = column::with_capacity(3).push(widget::space::vertical());
            let item = |label: String, selected: bool, msg: Message| button::custom(text::body(label)).width(Length::Fill).padding([6, 12]).class(palette::bar_button(selected)).on_press(msg);
            match self.bar_menu {
                Some(BarMenu::Adjust) => {
                    let mut menu = column::with_capacity(12).spacing(4).push(text::heading("Adjust"));
                    menu = menu.push(crate::palette::plain("Add subtitle file...").width(Length::Fill).on_press(Message::Do(Action::Pick(pick::Job::Subtitles))));
                    for (i, t) in TUNES.iter().enumerate() {
                        let (name, minus, plus) = match t {
                            video::Tune::SubDelay => ("Subtitle delay", "earlier", "later"),
                            video::Tune::AudioDelay => ("Sound delay", "earlier", "later"),
                            video::Tune::SubScale => ("Subtitle size", "smaller", "larger"),
                            video::Tune::SubPos => ("Subtitle position", "higher", "lower"),
                        };
                        // position 100 is the bottom, so "lower" is the plus button
                        let (minus_dir, plus_dir) = (-1, 1);
                        menu = menu.push(
                            row::with_capacity(5)
                                .spacing(4)
                                .align_y(Alignment::Center)
                                .push(text::body(name).width(Length::Fill))
                                .push(step_button("−", format!("{name} {minus}"), Message::Tune(*t, minus_dir)))
                                .push(step_button(t.label(self.tune[i]), format!("{name} reset"), Message::Tune(*t, 0)))
                                .push(step_button("+", format!("{name} {plus}"), Message::Tune(*t, plus_dir))),
                        );
                    }
                    let mut colors = row::with_capacity(5).spacing(4).align_y(Alignment::Center).push(text::body("Subtitle colour").width(Length::Fill));
                    for (n, (name, _)) in video::SUB_COLORS.iter().enumerate() {
                        colors = colors.push(button::custom(text::body(*name)).padding([4, 8]).class(palette::bar_button(self.sub_color == n)).on_press(Message::SubColor(n)));
                    }
                    menu = menu.push(colors);
                    menu = menu
                        .push(cycle_row("Subtitle text", video::ENCODINGS[self.encoding].0.to_string(), Message::CycleEncoding))
                        .push(
                            row::with_capacity(3)
                                .spacing(4)
                                .align_y(Alignment::Center)
                                .push(text::body("Frame by frame").width(Length::Fill))
                                .push(step_button("‹", "Back one frame", Message::FrameStep(false)))
                                .push(step_button("›", "Forward one frame", Message::FrameStep(true))),
                        );
                    menu = menu.push(text::caption("Press a delay, size or position value to reset it."));
                    overlay = overlay.push(above_host(container(menu).padding(8).width(Length::Fixed(460.0)).class(palette::popover()).into(), host_at(BarMenu::Adjust), 460.0, area));
                }
                Some(BarMenu::Picture) => {
                    let mut menu = column::with_capacity(11)
                        .spacing(4)
                        .push(text::heading("Picture"))
                        .push(cycle_row("Picture shape", video::ASPECTS[self.aspect].0.to_string(), Message::CycleAspect))
                        .push(cycle_row("Rotate", format!("{} degrees", self.rotation), Message::Rotate));
                    for (i, colour) in video::COLOURS.iter().enumerate() {
                        let name = colour.name();
                        menu = menu.push(
                            row::with_capacity(4)
                                .spacing(4)
                                .align_y(Alignment::Center)
                                .push(text::body(name).width(Length::Fill))
                                .push(step_button("−", format!("{name} lower"), Message::Colour(i, -1)))
                                .push(step_button(video::colour_label(self.colours[i]), format!("{name} reset"), Message::Colour(i, 0)))
                                .push(step_button("+", format!("{name} higher"), Message::Colour(i, 1))),
                        );
                    }
                    menu = menu
                        .push(row::with_capacity(2).spacing(16).align_y(Alignment::Center).push(palette::strong("Smooth interlaced video").width(Length::Fill)).push(widget::toggler(self.settings.deinterlace).on_toggle(|_| Message::Toggle(Switch::Deinterlace))))
                        .push(cycle_row("Scaling", video::SCALINGS[video::scaling_index(&self.settings.scaling)].0.to_string(), Message::CycleScaling))
                        .push(text::caption("Press a colour value to reset it."));
                    overlay = overlay.push(above_host(container(menu).padding(8).width(Length::Fixed(460.0)).class(palette::popover()).into(), host_at(BarMenu::Picture), 460.0, area));
                }
                Some(BarMenu::Speed) => {
                    let mut menu = column::with_capacity(video::SPEEDS.len() + 1).spacing(2).push(text::heading("Speed"));
                    for s in video::SPEEDS {
                        menu = menu.push(item(video::speed_label(s), (self.speed - s).abs() < 0.001, Message::SetSpeed(s)));
                    }
                    overlay = overlay.push(above_host(container(menu).padding(8).width(Length::Fixed(200.0)).class(palette::popover()).into(), host_at(BarMenu::Speed), 200.0, area));
                }
                Some(BarMenu::Chapters) => {
                    let mut menu = column::with_capacity(self.chapters.len() + 1).spacing(2).push(text::heading("Chapters"));
                    let mut list = column::with_capacity(self.chapters.len()).spacing(2);
                    for (n, (title, at)) in self.chapters.iter().enumerate() {
                        list = list.push(item(video::chapter_label(title, *at, n + 1), self.chapter == n as i64, Message::PickChapter(n as i64)));
                    }
                    menu = menu.push(scrollable(list).height(Length::Fixed(240.0)));
                    overlay = overlay.push(above_host(container(menu).padding(8).width(Length::Fixed(320.0)).class(palette::popover()).into(), host_at(BarMenu::Chapters), 320.0, area));
                }
                Some(kind @ (BarMenu::Audio | BarMenu::Subtitles | BarMenu::Video)) => {
                    let (tk, title, list) = match kind {
                        BarMenu::Audio => (engine::TrackKind::Audio, "Audio tracks", &audio),
                        BarMenu::Video => (engine::TrackKind::Video, "Video tracks", &videos),
                        _ => (engine::TrackKind::Subtitle, "Subtitles", &subs),
                    };
                    let mut menu = column::with_capacity(list.len() + 2).spacing(2).push(text::heading(title));
                    if tk == engine::TrackKind::Subtitle {
                        menu = menu.push(item("Off".to_string(), !subs.iter().any(|t| t.selected), Message::PickTrack(tk, None)));
                    }
                    for (n, t) in list.iter().enumerate() {
                        menu = menu.push(item(video::track_label(t, n + 1), t.selected, Message::PickTrack(tk, Some(t.id))));
                    }
                    overlay = overlay.push(above_host(container(menu).padding(8).width(Length::Fixed(280.0)).class(palette::popover()).into(), host_at(kind), 280.0, area));
                }
                None => {}
            }
            overlay = overlay.push(bar_box);
            layers = layers.push(lapin_ux_ui::a11y::group("Video controls", overlay));
        }
        // always in reach, in the top-right corner: takes the picture back to the list
        {
            // a chevron and the words, so it reads as going back
            let chevron = crate::icons::icon("go-previous-symbolic", 16).class(cosmic::theme::Svg::custom(|_| cosmic::widget::svg::Style { color: Some(cosmic::iced::Color::WHITE) }));
            let label = row::with_capacity(2).spacing(6).align_y(Alignment::Center).push(chevron).push(text::body("Back to list"));
            let back = button::custom(label).name("Back to list").padding([6, 12]).class(palette::bar_button(false)).on_press(Message::ToggleVideoView);
            layers = layers.push(container(back).width(Length::Fill).height(Length::Fill).align_x(Alignment::End).align_y(Alignment::Start).padding(12));
        }
        self.with_video_menu(layers).width(Length::Fill).height(Length::Fill).into()
    }

    fn queue_panel(&self) -> Element<'_, Message> {
        let mut heading = row::with_capacity(2).spacing(8).align_y(Alignment::Center).push(text::heading("Queue").width(Length::Fill));
        if !self.queue.is_empty() {
            heading = heading.push(crate::palette::plain("Clear").on_press(Message::Do(Action::ClearQueue)));
        }
        let mut col = column::with_capacity(self.queue.len() + 1).spacing(2).push(heading);
        if self.queue.is_empty() {
            col = col.push(text::caption("Empty"));
        }
        let queue = std::sync::Arc::new(self.queue.clone());
        for (i, it) in self.queue.iter().enumerate() {
            let (label, seconds) = self.queue_label(it);
            let mut line = row::with_capacity(2).spacing(8).align_y(Alignment::Center).push(text::body(label).width(Length::Fill).ellipsize(pages::ONE_LINE));
            if seconds > 0.0 {
                line = line.push(palette::caption(fmt_time(seconds)));
            }
            let key = format!("queue:{i}:{}", it.target);
            let chosen = self.picked.as_deref() == Some(key.as_str());
            col = col.push(button::custom(line).width(Length::Fill).padding([6, 12]).class(palette::row(self.index == Some(i), chosen)).on_press(Message::PickItem(key, queue.clone(), i)));
        }
        // the line between the page and the queue, with room around it to take hold of
        let edge = container(palette::vline()).width(Length::Fixed(QUEUE_EDGE)).height(Length::Fill);
        let edge = lapin_ux_ui::a11y::hidden(widget::mouse_area(edge).interaction(cosmic::iced::mouse::Interaction::ResizingHorizontally).on_press(Message::QueueGrab));
        let list = container(scrollable(col)).width(Length::Fill).height(Length::Fill).padding([8.0, 8.0, 8.0, 0.0]);
        let panel = row::with_capacity(2).push(edge).push(list).width(Length::Fixed(self.queue_width())).height(Length::Fill);
        widget::mouse_area(panel).on_enter(Message::QueueHover(true)).on_exit(Message::QueueHover(false)).into()
    }

    /// How wide the queue is, kept within its limits for this window.
    /// Whether the queue is on screen at the window's right edge.
    fn queue_on_screen(&self) -> bool {
        !self.mini && !(self.fullscreen && self.video_on) && (self.show_queue || self.inline_queue())
    }

    /// Plays the files a second launch handed over. They replace the queue, so
    /// startup files still waiting to load must not join it later. A launch
    /// that names nothing playable changes nothing.
    fn forwarded(&mut self, targets: Vec<String>) {
        if self.handed_over(&targets) {
            return;
        }
        let items = items_for_targets(expand_playlists(targets.iter().map(|a| open_target(a)).collect()));
        if items.is_empty() {
            self.notice = Some("Nothing that was opened can be played.".into());
            return;
        }
        self.start.clear();
        self.station = None;
        self.play_list(items, 0);
    }

    /// Brings the window forward (Windows; elsewhere `Forwarded` asks the window
    /// system), and keeps together files picked together, which arrive from one
    /// launch each. True when that is all.
    fn handed_over(&mut self, targets: &[String]) -> bool {
        #[cfg(windows)]
        raise_window();
        if targets.is_empty() {
            return true;
        }
        // not playing yet: they join what this copy was started with
        // playlists are opened into their entries first, as later on
        if !self.begun {
            self.start.extend(expand_playlists(targets.to_vec()));
            return true;
        }
        let now = std::time::Instant::now();
        // only while something plays: when stopped, the new files start instead
        let together = self.opened_at.replace(now).is_some_and(|at| now.duration_since(at) < OPENED_TOGETHER) && self.playing.is_some();
        if together {
            let items = items_for_targets(expand_playlists(targets.to_vec()));
            if !items.is_empty() {
                self.queue_items(items, false);
            }
        }
        together
    }

    /// Plays what was dropped on the window, or adds it to the queue when it
    /// landed on the queue.
    fn dropped(&mut self, x: f32, data: &[u8]) {
        self.drop_targets(x, dropped_targets(data));
    }

    fn drop_targets(&mut self, x: f32, targets: Vec<String>) {
        let items = items_for_targets(targets);
        if items.is_empty() {
            self.notice = Some("Nothing that was dropped can be played.".into());
        } else if self.queue_on_screen() && x >= self.window_width - self.queue_width() {
            self.queue_items(items, false);
        } else {
            self.station = None;
            self.play_list(items, 0);
        }
    }

    fn queue_width(&self) -> f32 {
        f32::from(self.settings.queue_width).clamp(QUEUE_LEAST, self.queue_most())
    }

    fn queue_most(&self) -> f32 {
        QUEUE_MOST.min(self.window_width * 0.5).max(QUEUE_LEAST)
    }

    /// A queue entry's line: "title - artist" when the artist is known, else the
    /// title, and else the file name; and its length in seconds (0: unknown).
    fn queue_label(&self, it: &Item) -> (String, f64) {
        let info = self.queue_info.get(&it.target);
        let pick = |found: Option<&str>, own: &str| found.map(str::trim).filter(|s| !s.is_empty()).unwrap_or(own.trim()).to_string();
        let mut title = pick(info.map(|i| i.0.as_str()), &it.title);
        if title.is_empty() {
            title = Path::new(&it.target).file_name().map_or_else(|| it.target.clone(), |n| n.to_string_lossy().into_owned());
        }
        let artist = pick(info.map(|i| i.1.as_str()), &it.artist);
        let label = if artist.is_empty() { title } else { format!("{title} - {artist}") };
        let mut seconds = info.map_or(0.0, |i| f64::from(i.2));
        // the one playing knows its length from the engine
        if seconds <= 0.0 && !it.stream && self.playing.as_ref().is_some_and(|p| p.target == it.target) {
            seconds = self.now.dur.max(0.0);
        }
        (label, seconds)
    }

    /// Looks up the queue's new files: in the library when they are in it,
    /// otherwise from the files themselves in the background. Streams have no
    /// length to show and keep the name they came with.
    fn read_queue_info(&mut self) -> Option<Task<Message>> {
        let new: Vec<String> = self.queue.iter().filter(|it| !it.stream && !self.queue_info.contains_key(&it.target)).map(|it| it.target.clone()).collect();
        if new.is_empty() {
            return None;
        }
        let library: std::collections::HashMap<&Path, &Track> = self.tracks.iter().map(|t| (t.path.as_path(), t)).collect();
        let mut todo = Vec::new();
        for path in new {
            if self.queue_info.contains_key(&path) {
                continue;
            }
            let info = library.get(Path::new(&path)).map_or_else(Default::default, |t| (t.title.clone(), t.artist.clone(), t.meta.duration));
            if info.2 == 0 {
                todo.push(PathBuf::from(&path));
            }
            self.queue_info.insert(path, info);
        }
        if todo.is_empty() {
            return None;
        }
        Some(Task::future(async move {
            let found = tokio::task::spawn_blocking(move || tags::read_many(todo)).await.unwrap_or_default();
            cosmic::Action::App(Message::QueueRead(found.into_iter().map(|(p, t)| (p.to_string_lossy().into_owned(), t)).collect()))
        }))
    }
}


impl App {
    /// What the desktop's media controls should show.
    fn mpris_state(&self) -> mpris::State {
        let has_media = self.active().is_some() && self.playing.is_some();
        let mut shown = self.shown();
        // a stream opened by its address has no station details: the song it
        // names beats the address as the title
        if self.station_info().is_none() && !self.now.stream_title.is_empty() {
            shown.title = self.now.stream_title.clone();
        }
        mpris::State {
            has_media,
            playing: has_media && !self.now.paused,
            title: shown.title,
            artist: shown.artist,
            album: shown.album,
            dur: self.now.dur,
            pos: self.now.pos,
            volume: if self.muted { 0.0 } else { self.volume },
        }
    }

    fn mpris_cmd(&mut self, c: mpris::Cmd) -> Task<Message> {
        use mpris::Cmd;
        match c {
            Cmd::PlayPause => return self.update_cmd(Message::PlayPause),
            Cmd::Play | Cmd::Pause => {
                let want_paused = c == Cmd::Pause;
                if self.playing.is_none() {
                    if !want_paused {
                        return self.update_cmd(Message::PlayPause);
                    }
                } else if self.now.paused != want_paused {
                    return self.update_cmd(Message::PlayPause);
                }
            }
            Cmd::Next => return self.do_action(Action::Next),
            Cmd::Prev => return self.do_action(Action::Prev),
            Cmd::Stop => return self.do_action(Action::Stop),
            Cmd::SeekBy(d) => {
                if let Some(e) = self.active() {
                    e.seek_by(d);
                }
            }
            Cmd::SeekTo(t) => {
                if let Some(e) = self.active() {
                    e.seek_to(t);
                    self.now.pos = t;
                }
            }
            Cmd::Raise => return match self.core.main_window_id() { Some(id) => cosmic::iced::window::gain_focus(id), None => Task::none() },
        }
        Task::none()
    }

    fn update_cmd(&mut self, m: Message) -> Task<Message> {
        self.handle(m)
    }
}

impl App {
    fn handle(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Engine(engine::Event::Stat(name, text)) => self.note_stat(false, name, text),
            Message::Video(video::Out::Event(engine::Event::Stat(name, text))) => self.note_stat(true, name, text),
            Message::Info(m) => return self.info_msg(m),
            Message::Engine(e) => {
                // while a video plays the music engine only reports itself and the outputs
                use engine::Event as E;
                if (!self.video_on && self.waiting.is_none()) || matches!(e, E::Ready(_) | E::Failed(_) | E::Devices(_) | E::Device(_) | E::ShotSaved | E::Rejected { id: engine::OPTION_ID..=engine::SHOT_ID, .. }) {
                    self.engine_event(e);
                }
            }
            Message::Video(out) => return self.video_out(out),
            Message::FrameReady(seq, picture, held, _ticket) => self.frame_ready(seq, picture, held),
            Message::Activity => self.last_activity = std::time::Instant::now(),
            Message::Pref(msg) => return self.pref(msg),
            Message::Tick => {}
            Message::MarqueeScroll(i, view) => {
                let over = (view.content_bounds().width - view.bounds().width).max(0.0);
                if (over - self.marquee_overflow[i]).abs() > 0.5 {
                    self.marquee_overflow[i] = over;
                    self.marquee_x[i] = 0.0;
                    self.marquee_wait[i] = 0;
                }
            }
            Message::MarqueeTick => {
                const PAUSE: u16 = 30; // 1.5 s at the end of each run
                let mut tasks = Vec::new();
                for i in 0..2 {
                    let end = self.marquee_overflow[i];
                    if end <= 0.0 {
                        continue;
                    }
                    if self.marquee_x[i] >= end {
                        if self.marquee_wait[i] == 0 {
                            self.marquee_wait[i] = PAUSE;
                        } else {
                            self.marquee_wait[i] -= 1;
                            if self.marquee_wait[i] == 0 {
                                self.marquee_x[i] = 0.0;
                            }
                        }
                    } else {
                        self.marquee_x[i] = (self.marquee_x[i] + 1.0).min(end);
                    }
                    let offset = cosmic::iced::widget::scrollable::AbsoluteOffset { x: Some(self.marquee_x[i]), y: Some(0.0) };
                    tasks.push(cosmic::iced::widget::scrollable::scroll_to(cosmic::widget::Id::new(["now-title", "now-sub"][i]), offset));
                }
                return Task::batch(tasks);
            }
            Message::ToggleFullscreen => return self.set_fullscreen(!self.fullscreen),
            Message::ToggleVideoView => {
                self.video_hidden = !self.video_hidden;
                if self.video_hidden {
                    return self.set_fullscreen(false);
                }
            }
            Message::LeaveFullscreen => {
                // Escape closes an open menu or small window before it leaves full screen
                if self.cancel_capture() || self.close_menu_step() {
                    return Task::none();
                }
                if self.ask.is_some() {
                    return self.handle(Message::AskCancel);
                }
                if self.adding.take().is_none() && !std::mem::take(&mut self.show_devices) && !std::mem::take(&mut self.about) && self.panel.take().is_none() {
                    return self.set_fullscreen(false);
                }
            }
            Message::Pointer(at) => {
                self.pointer = at;
                self.last_activity = std::time::Instant::now();
            }
            Message::CursorAt(at) => {
                self.pointer = at;
                // the first move after a drop shows where it landed better than any before
                // (only that first one: later moves are the pointer leaving again)
                if !self.drops.is_empty() && !self.drop_seen {
                    self.drop_x = at.x;
                    self.drop_seen = true;
                }
            }
            Message::CardMenu(page) => {
                let songs = self.songs_of(&page);
                self.open_card_menu(songs, Some(page));
            }
            Message::MadeMenu(mix) => {
                let songs: Vec<playlists::Song> = {
                    let ranked = self.played_ranked();
                    let items: Vec<Item> = if mix {
                        match ranked.first().map(|t| t.artist.clone()).filter(|a| !a.is_empty()) {
                            Some(top) => self.tracks.iter().filter(|t| t.kind == Kind::Audio && t.artist == top).map(Item::from).collect(),
                            None => Vec::new(),
                        }
                    } else {
                        ranked.iter().take(MOST_PLAYED).map(|t| Item::from(*t)).collect()
                    };
                    items.iter().map(playlists::Song::from).collect()
                };
                self.open_card_menu(songs, None);
            }
            Message::StationMenu(i, movable) => {
                if let Some(s) = self.stations.get(i) {
                    self.station_menu = Some((movable, s.url.clone()));
                    self.menu_at = self.pointer;
                    self.bar_menu = None;
                    self.menu = Some(Menu { id: MenuId::Station, sub: None });
                }
            }
            Message::SetFavourites(paths, on) => {
                for path in paths {
                    if on {
                        self.favourites.insert(path);
                    } else {
                        self.favourites.remove(&path);
                    }
                }
                self.save_favourites();
            }
            Message::AreaSize(size) => self.area = size,
            Message::SubMenu(sub) => {
                if let Some(m) = &mut self.menu {
                    m.sub = sub;
                }
            }
            Message::CloseMenu => self.dismiss_menu(),
            Message::WindowDrag => return self.core.drag(None),
            Message::WindowMinimise => return self.core.minimize(None),
            // the mini player can't be maximised
            Message::WindowMaximise if self.mini => {}
            Message::WindowMaximise => return self.core.toggle_maximize(None),
            Message::WindowClose => {
                // the same shutdown as the window's close request, so the engines stop first
                self.shutdown();
                return match self.core.main_window_id() {
                    Some(id) => cosmic::iced::window::close(id),
                    None => Task::none(),
                };
            }
            Message::Choose(chosen) => {
                self.menu = None;
                let task = self.handle(*chosen);
                // the action may have opened another menu, which keeps the selection
                if self.menu.is_none() {
                    self.dismiss_menu();
                }
                return task;
            }
            Message::OpenSource(at) => self.open_source(at),
            Message::PlayRecent(path) => self.play_recent(&path),
            Message::Dropped(x, data) => self.dropped(x, &data),
            Message::DropsLanded => {
                let targets = std::mem::take(&mut self.drops);
                self.drop_targets(self.drop_x, targets);
            }
            Message::Forwarded(targets) => {
                self.forwarded(targets);
                // the window system may only flash it, as it decides who is in front
                #[cfg(unix)]
                if let Some(id) = self.core.main_window_id() {
                    return cosmic::iced::window::gain_focus(id);
                }
            }
            Message::SelectAll => {
                let songs = self.shown_songs();
                self.select_mode = !songs.is_empty();
                self.selection = (!songs.is_empty()).then_some(songs);
            }
            Message::ToggleSelect => {
                if self.select_mode {
                    // Done also drops a pending Trash question
                    self.end_selection();
                } else {
                    self.select_mode = true;
                }
            }
            Message::ClearSelection => self.selection = None,
            Message::AskTrash => {
                self.select_mode = true;
                self.confirm_trash = self.selection.as_ref().is_some_and(|s| s.iter().any(is_local));
            }
            Message::CancelTrash => self.confirm_trash = false,
            Message::TrashSelected => {
                // a playlist may hold the same file twice: it is moved once
                let mut seen = std::collections::HashSet::new();
                let songs: Vec<playlists::Song> = self.selection.clone().unwrap_or_default().into_iter().filter(|s| is_local(s) && seen.insert(s.target.clone())).collect();
                self.end_selection();
                let mut gone = std::collections::HashSet::new();
                let mut failed = Vec::new();
                for song in &songs {
                    match trash::move_to_trash(std::path::Path::new(&song.target)) {
                        Ok(()) => {
                            gone.insert(song.target.clone());
                        }
                        Err(e) => failed.push(format!("{} ({e})", song.title)),
                    }
                }
                if !gone.is_empty() {
                    self.forget_files(&gone);
                }
                if !failed.is_empty() {
                    self.notice = Some(format!("These could not be moved to the Trash: {}", failed.join(", ")));
                }
            }
            ref m @ (Message::PlayNext | Message::PlayLater) => {
                let next = matches!(m, Message::PlayNext);
                let songs = self.chosen_songs();
                self.queue_songs(songs, next);
                self.end_selection();
            }
            Message::Bar(m) => {
                self.bar_menu = if self.bar_menu == Some(m) { None } else { Some(m) };
                self.last_activity = std::time::Instant::now();
            }
            Message::Tune(t, dir) => {
                let usual = self.tune_default(t);
                if let (Some(i), Some(e)) = (TUNES.iter().position(|x| *x == t), &self.video) {
                    self.tune[i] = if dir == 0 { usual } else { t.step(self.tune[i], dir) };
                    e.set(t.property(), json!(self.tune[i]));
                }
                self.last_activity = std::time::Instant::now();
            }
            Message::PickTrack(kind, id) => {
                self.bar_menu = None;
                if let Some(e) = &self.video {
                    let prop = match kind {
                        engine::TrackKind::Audio => "aid",
                        engine::TrackKind::Subtitle => "sid",
                        engine::TrackKind::Video => "vid",
                    };
                    e.set(prop, match id { Some(i) => json!(i), None => json!("no") });
                }
            }
            Message::PickChapter(c) => {
                self.bar_menu = None;
                if let Some(e) = &self.video {
                    e.set("chapter", json!(c));
                }
            }
            Message::SetSpeed(v) => {
                self.bar_menu = None;
                if let Some(e) = self.active() {
                    e.set("speed", json!(v));
                }
            }
            Message::AbLoop => {
                if let Some(e) = self.active() {
                    e.command(vec![json!("ab-loop")]);
                }
                self.last_activity = std::time::Instant::now();
            }
            Message::CycleAspect => {
                self.aspect = video::next_index(self.aspect, video::ASPECTS.len());
                if let Some(e) = &self.video {
                    e.set("video-aspect-override", json!(video::ASPECTS[self.aspect].1));
                }
                self.last_activity = std::time::Instant::now();
            }
            Message::CycleEncoding => {
                self.encoding = video::next_index(self.encoding, video::ENCODINGS.len());
                if let Some(e) = &self.video {
                    e.set("sub-codepage", json!(video::ENCODINGS[self.encoding].1));
                    // the new encoding only applies to files read afterwards
                    e.command(vec![json!("sub-reload")]);
                }
                self.last_activity = std::time::Instant::now();
            }
            Message::Rotate => {
                self.rotation = video::rotate_next(self.rotation);
                self.apply_filter();
                self.last_activity = std::time::Instant::now();
            }
            Message::Colour(i, dir) => {
                let usual = self.settings.picture_colours().get(i).copied().unwrap_or(0);
                if let Some(value) = self.colours.get_mut(i) {
                    *value = if dir == 0 { usual } else { video::colour_step(*value, dir) };
                }
                self.apply_filter();
                self.last_activity = std::time::Instant::now();
            }
            Message::CycleScaling => {
                let next = (video::scaling_index(&self.settings.scaling) + 1) % video::SCALINGS.len();
                self.settings.scaling = video::SCALINGS[next].0.to_string();
                self.save_settings();
                self.apply_picture_settings();
                self.last_activity = std::time::Instant::now();
            }
            Message::FrameStep(forward) => {
                if let Some(e) = self.active() {
                    e.command(vec![json!(if forward { "frame-step" } else { "frame-back-step" })]);
                }
                self.last_activity = std::time::Instant::now();
            }
            Message::SubColor(n) => {
                if let (Some((_, value)), Some(e)) = (video::SUB_COLORS.get(n), &self.video) {
                    self.sub_color = n;
                    e.set("sub-color", json!(value));
                }
                self.last_activity = std::time::Instant::now();
            }
            Message::Mpris(c) => return self.mpris_cmd(c),
            Message::Menu(id) => {
                let open = self.menu.is_some_and(|m| m.id == id);
                if id == MenuId::Video {
                    // a second right click moves the menu rather than closing it
                    self.menu_at = self.pointer;
                    self.bar_menu = None;
                    self.last_activity = std::time::Instant::now();
                }
                self.menu = (!open || id == MenuId::Video).then_some(Menu { id, sub: None });
            }
            Message::Do(a) => {
                self.menu = None;
                return self.do_action(a);
            }
            Message::Show(s) => self.show_section(s),
            Message::Open(page) => self.open_page(page),
            Message::Back => self.go_back(),
            Message::PlayShuffled(items) => {
                self.shuffle = true;
                let first = pseudo_random(items.len().max(1));
                self.play_list(items.as_ref().clone(), first);
            }
            Message::AddToPlaylist(songs) => self.adding = Some(songs),
            Message::AddTo(id) => self.add_to_playlist(id),
            Message::AddToNew => self.ask = Some((Ask::NewPlaylist, String::new())),
            Message::CancelAdd => self.adding = None,
            Message::NewPlaylist => {
                self.adding = None;
                self.ask = Some((Ask::NewPlaylist, String::new()));
            }
            Message::RenamePlaylist(id) => {
                if let Some(name) = self.playlists.get(id).map(|p| p.name.clone()) {
                    self.ask = Some((Ask::RenamePlaylist(id), name));
                }
            }
            Message::AskDeletePlaylist(id) => self.confirm_delete = Some(id),
            Message::DeletePlaylist(id) => self.delete_playlist(id),
            Message::KeepPlaylist => self.confirm_delete = None,
            Message::MoveSong(id, at, up) => self.change_playlists(|p| p.move_song(id, at, up)),
            Message::RemoveSong(id, at) => self.change_playlists(|p| p.remove_song(id, at)),
            Message::Search(s) => {
                self.search = s;
                self.selection = None;
                if !self.search.is_empty() && (!self.pages.is_empty() || matches!(self.section, Section::ListenNow | Section::MadeForYou)) {
                    self.show_section(Section::Songs);
                }
            }
            Message::PlayList(items, i) => self.play_list(items.as_ref().clone(), i),
            Message::PlayStation(i) => return self.play_station(i),
            Message::PlayPause => return self.do_action(Action::PlayPause),
            Message::Next => return self.do_action(Action::Next),
            Message::Prev => return self.do_action(Action::Prev),
            Message::Shuffle => {
                self.forget_preload();
                self.shuffle = !self.shuffle;
            }
            Message::Repeat => {
                self.forget_preload();
                self.repeat = match self.repeat {
                    Repeat::Off => Repeat::All,
                    Repeat::All => Repeat::One,
                    Repeat::One => Repeat::Off,
                }
            }
            Message::SeekDrag(v) => self.drag = Some(v),
            Message::SeekRelease => {
                if let (Some(v), Some(e)) = (self.drag.take(), self.active()) {
                    e.seek_to(f64::from(v) * self.now.dur);
                    self.now.pos = f64::from(v) * self.now.dur;
                }
            }
            Message::Volume(v) => self.set_volume(f64::from(v)),
            Message::WindowEvent(id, cosmic::iced::window::Event::Moved(at)) if self.core.main_window_id() == Some(id) && at.x > -10_000.0 && at.y > -10_000.0 => {
                // Windows reports a minimised window at a far-off place; that is not a place to keep.
                self.window_at = Some(at);
            }
            // The window system hands over dropped files one event each; those that come
            // together are one drop, played or queued by where the pointer let go.
            Message::WindowEvent(id, cosmic::iced::window::Event::FileDropped(path)) if self.core.main_window_id() == Some(id) => {
                let first = self.drops.is_empty();
                self.drops.push(path.to_string_lossy().into_owned());
                if first {
                    // The drop itself carries no place (winit 0.30), and the pointer is not
                    // reported during a drag from another program: its last place in the
                    // window, kept from now on, is where it came in.
                    self.drop_x = self.pointer.x;
                    self.drop_seen = false;
                    return Task::future(async {
                        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
                        cosmic::Action::App(Message::DropsLanded)
                    });
                }
            }
            Message::WindowEvent(..) => {}
            Message::PlaceWindow(id, at, size, monitor) => {
                // A place asked for by the other mode, still on its way after a quick
                // switch back, is dropped: it would undo the switch.
                if (size == MINI_SIZE) != self.mini {
                    return Task::none();
                }
                // The place this mode last had, or where the window is now, kept on the monitor.
                // On Windows this also gives the window its size, in the same call.
                let Some(at) = at.or(self.window_at) else {
                    return cosmic::iced::window::resize(id, size);
                };
                let (x, y) = match monitor {
                    Some(m) => (at.x.clamp(0.0, (m.width - size.width).max(0.0)), at.y.clamp(0.0, (m.height - size.height).max(0.0))),
                    None => (at.x, at.y),
                };
                #[cfg(windows)]
                if set_window_rect(x, y, size) {
                    return Task::none();
                }
                return cosmic::iced::window::resize(id, size).chain(cosmic::iced::window::move_to(id, cosmic::iced::Point::new(x, y)));
            }
            Message::WindowResized(id, _) if self.core.main_window_id() != Some(id) => {}
            Message::WindowResized(_, size) => {
                self.window_width = size.width;
                self.window_size = size;
                self.shown_size = Some(size);
                // The full player is drawn on the next frames; show the window after them.
                let reveal = if self.reveal_pending && size.width > MINI_SIZE.width + 1.0 {
                    Task::future(async {
                        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                        cosmic::Action::App(Message::Reveal)
                    })
                } else {
                    Task::none()
                };
                let reached = self.held_size.is_some_and(|h| (h.width - size.width).abs() < 1.0 && (h.height - size.height).abs() < 1.0);
                if reached {
                    return Task::batch([self.release_limits(), reveal]);
                }
                return reveal;
            }
            #[cfg(windows)]
            Message::ResizeFrom(direction) => {
                let least = if self.mini { MINI_SIZE } else { FULL_LEAST };
                self.edge_drag = edge::start(direction, least);
            }
            // the window system moves the edge with the pointer, down to the window's minimum size
            #[cfg(unix)]
            Message::ResizeFrom(direction) => {
                if let Some(id) = self.core.main_window_id() {
                    return cosmic::iced::window::drag_resize(id, direction);
                }
            }
            #[cfg(windows)]
            Message::EdgeDragTick => {
                if let Some(drag) = self.edge_drag
                    && !edge::follow(&drag)
                {
                    self.edge_drag = None;
                }
            }
            Message::Reveal => {
                if self.reveal_pending {
                    self.reveal_pending = false;
                    set_cloaked(false);
                }
            }
            Message::WindowSized(asked) => {
                // The minimum and maximum are fixed to the size asked for (Linux;
                // the Windows switch sizes the window itself). They stay until the window gets there: a desktop that
                // flags floating windows as tiled ignores the app's own resize
                // and only moves the window into its limits. Wait a short while
                // at most, so the window can still be resized by hand.
                // A switch made before the sizer saw this request has already
                // set a newer target; keep it for the next view to ask for.
                if self.pending_size != Some(asked) {
                    return Task::none();
                }
                self.pending_size = None;
                self.held_size = Some(asked);
                let n = self.size_switch;
                let release = Task::future(async move {
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                    cosmic::Action::App(Message::ReleaseLimits(n))
                });
                #[cfg(unix)]
                if let Some(id) = self.core.main_window_id() {
                    use cosmic::iced::window;
                    let hold = window::set_min_size(id, Some(asked)).chain(window::set_max_size(id, Some(asked))).chain(window::resize(id, asked));
                    return Task::batch([hold, release]);
                }
                return release;
            }
            Message::ReleaseLimits(n) => {
                if n == self.size_switch && self.held_size.is_some() {
                    return self.release_limits();
                }
            }
            Message::Nudge => {}


            Message::AnimTick => {
                let Some(a) = self.anim else { return Task::none() };
                let Some(id) = self.core.main_window_id() else {
                    self.anim = None;
                    return Task::none();
                };
                let step = a.step + 1;
                if step >= ANIM_STEPS {
                    // The last step lands on the exact size and place, then the place is kept on the monitor.
                    self.anim = None;
                    let (size, at) = (a.to, a.to_at);
                    return cosmic::iced::window::resize(id, size).chain(cosmic::iced::window::monitor_size(id).map(move |m| cosmic::Action::App(Message::PlaceWindow(id, at, size, m))));
                }
                self.anim = Some(Anim { step, ..a });
                // ease-out cubic: quick at first, slower as it settles
                let k = step as f32 / ANIM_STEPS as f32;
                let e = 1.0 - (1.0 - k).powi(3);
                let mix = |from: f32, to: f32| from + (to - from) * e;
                let size = Size::new(mix(a.from.width, a.to.width), mix(a.from.height, a.to.height));
                let mut frame = cosmic::iced::window::resize(id, size);
                if let (Some(f), Some(to)) = (a.from_at, a.to_at) {
                    frame = frame.chain(cosmic::iced::window::move_to(id, cosmic::iced::Point::new(mix(f.x, to.x), mix(f.y, to.y))));
                }
                let next = Task::future(async {
                    tokio::time::sleep(std::time::Duration::from_millis(16)).await;
                    cosmic::Action::App(Message::AnimTick)
                });
                return frame.chain(next);
            }
            Message::PopupDrag(popup) => {
                if let Some((id, _)) = self.popups[popup.index()] {
                    return cosmic::iced::window::drag(id);
                }
            }
            Message::PopupClosed(popup) => {
                // the window is gone already
                self.popups[popup.index()] = None;
                return self.dismiss_popup(popup);
            }
            Message::ColumnGrab(edge) => self.col_drag = Some((edge, None, self.settings.song_columns)),
            Message::ColumnMove(x) => {
                if let Some((edge, start, widths)) = &mut self.col_drag {
                    let from = *start.get_or_insert(x);
                    self.settings.song_columns = pages::drag_columns(*edge, *widths, x - from);
                }
                let most = self.queue_most();
                if let Some((start, width)) = &mut self.queue_drag {
                    let from = *start.get_or_insert(x);
                    // the edge is on the queue's left, so moving it left widens the queue
                    self.settings.queue_width = (f32::from(*width) - (x - from)).clamp(QUEUE_LEAST, most).round() as u16;
                }
            }
            Message::PickStation(i) => {
                let key = format!("station:{i}");
                if self.double_pick(&key) {
                    return self.play_station(i);
                } else {
                    self.picked = Some(key);
                }
            }
            Message::PickOpen(key, page) => {
                // a double-click opens it, as a folder does; one click selects it
                if self.double_pick(&key) {
                    return self.handle(Message::Open(page));
                }
                self.picked = Some(key);
            }
            Message::PickCard(key, items) => {
                if self.double_pick(&key) {
                    self.play_list(items.as_ref().clone(), 0);
                } else {
                    self.picked = Some(key);
                }
            }
            Message::PickItem(key, items, i) => {
                let now = std::time::Instant::now();
                let double = self.last_pick.take().is_some_and(|(k, at)| k == key && now.duration_since(at) < std::time::Duration::from_millis(500));
                self.picked = Some(key.clone());
                if double {
                    self.play_list(items.as_ref().clone(), i);
                } else {
                    self.choose_row(items.as_slice(), i);
                    self.last_pick = Some((key, now));
                }
            }
            Message::RowMenu(item) => {
                // a right-click on a row outside the selection selects only that row
                let inside = self.selection.as_ref().is_some_and(|s| s.iter().any(|x| x.target == item.target));
                if !inside {
                    self.selection = Some(vec![song_of(&item)]);
                    self.anchor = Some(item.target.clone());
                }
                self.menu_at = self.pointer;
                self.bar_menu = None;
                self.menu = Some(Menu { id: MenuId::Track, sub: None });
            }
            Message::PlaySelection => {
                let items: Vec<Item> = self.chosen_songs().iter().map(|s| item_of(s)).collect();
                self.end_selection();
                if !items.is_empty() {
                    self.play_list(items, 0);
                }
            }
            Message::ShowSelectedFolder => {
                let songs = self.chosen_songs();
                if let [song] = songs.as_slice() {
                    if !song.target.contains("://") {
                        return cosmic::iced::Task::future(menus::show_in_folder(PathBuf::from(&song.target))).discard();
                    }
                }
            }
            Message::RemoveSelected => {
                if let Some(pages::Page::Playlist(id)) = self.pages.last().cloned() {
                    let targets: Vec<String> = self.chosen_songs().into_iter().map(|s| s.target).collect();
                    let at: Vec<usize> = self.playlists.get(id).map(|p| p.songs.iter().enumerate().filter(|(_, s)| targets.contains(&s.target)).map(|(i, _)| i).collect()).unwrap_or_default();
                    // from the end, so each index is still right when it is used
                    self.change_playlists(|p| {
                        let mut changed = false;
                        for i in at.into_iter().rev() {
                            changed |= p.remove_song(id, i);
                        }
                        changed
                    });
                    self.end_selection();
                }
            }
            Message::Modifiers(m) => self.modifiers = m,
            Message::HoverItem(item) => self.hover_item = item,
            Message::LeaveItem(key) => {
                if self.hover_item.as_ref().is_some_and(|(k, _)| *k == key) {
                    self.hover_item = None;
                }
            }
            Message::QueueHover(inside) => self.queue_hover = inside,
            Message::TrackMove(at) => {
                self.cursor = at;
                if let Some(drag) = &mut self.track_drag {
                    if !drag.moved && (at.x - drag.from.x).hypot(at.y - drag.from.y) > 8.0 {
                        drag.moved = true;
                    }
                }
            }
            Message::TrackPress => {
                // a press on a row starts a drag from it; a click without a move still selects
                if let Some((_, items)) = self.hover_item.clone() {
                    self.track_drag = Some(TrackDrag { items, from: self.cursor, moved: false });
                }
            }
            Message::TrackRelease => {
                if let Some(drag) = self.track_drag.take() {
                    // dropped over the queue after moving: add it to the end
                    if drag.moved && self.queue_on_screen() && self.queue_hover {
                        if self.playing.is_none() && !self.queue.is_empty() {
                            // idle with a queue left: keep it and start the track just added
                            let at = self.queue.len();
                            self.queue.extend(drag.items.as_ref().clone());
                            self.forget_preload();
                            self.play_index(at);
                        } else {
                            self.queue_items(drag.items.as_ref().clone(), false);
                        }
                    }
                }
            }
            Message::ColumnDrop => {
                if self.col_drag.take().is_some() | self.queue_drag.take().is_some() {
                    self.save_settings();
                }
            }
            Message::QueueGrab => self.queue_drag = Some((None, self.queue_width().round() as u16)),
            Message::QueueRead(found) => {
                for (path, tags) in found {
                    let Some((title, artist, seconds)) = self.queue_info.get_mut(&path) else { continue };
                    // what the library already knows stays; the file only fills gaps
                    if self.settings.use_tags {
                        if title.is_empty() {
                            *title = tags.title.trim().to_string();
                        }
                        if artist.is_empty() {
                            *artist = tags.artist.trim().to_string();
                        }
                    }
                    if *seconds == 0 {
                        *seconds = tags.duration;
                    }
                }
            }
            Message::CloseDevices => self.show_devices = false,
            Message::Scanned(id, t, skipped) => {
                if id != self.scan_id {
                    return Task::none();
                }
                self.scanning = false;
                if skipped > 0 {
                    self.notice = Some(format!("{skipped} folder{} or file{} in the library folders could not be read, so some items may be missing.", if skipped == 1 { "" } else { "s" }, if skipped == 1 { "" } else { "s" }));
                }
                // the same files keep the names already read from them
                let full = std::mem::take(&mut self.full_rescan);
                let unchanged = !full && self.tracks.len() == t.len() && self.tracks.iter().zip(&t).all(|(a, b)| a.path == b.path);
                // Tags and pictures are asked for every time: unchanged files come
                // from the cache, and an earlier answer may have been dropped
                // as out of date when this scan began.
                // a newer scan is already due: it reads tags and pictures itself,
                // so this one's would only be thrown away
                if std::mem::take(&mut self.rescan_due) {
                    if !unchanged {
                        self.set_tracks(t);
                    }
                    return self.start_scan();
                }
                let next = self.enrich(&t);
                if !unchanged {
                    self.set_tracks(t);
                }
                return next;
            }
            Message::Tagged(id, t) => {
                // an empty answer means the reader failed: keep the names from the folders
                if id == self.scan_id && !t.is_empty() {
                    // a file moved to the Trash after the scan must not come back from its tags
                    let listed: std::collections::HashSet<&std::path::Path> = self.tracks.iter().map(|x| x.path.as_path()).collect();
                    let t: Vec<Track> = t.into_iter().filter(|x| listed.contains(x.path.as_path())).collect();
                    if !t.is_empty() {
                        self.set_tracks(t);
                    }
                }
            }
            Message::Covers(id, found) => {
                if id == self.scan_id {
                    self.covers = found.into_iter().map(|(dir, png)| (dir, widget::image::Handle::from_path(png))).collect();
                }
            }
            Message::Toggle(Switch::GpuVideo) => {
                self.settings.gpu_video = !self.settings.gpu_video;
                self.save_settings();
                // the video engine restarts with the new choice, so stop what it was playing
                self.video = None;
                self.video_failed = false;
                self.fallback = None;
                if self.video_on {
                    self.finish_playback();
                    self.notice = Some("Video stopped to apply the graphics card setting.".to_string());
                }
            }
            Message::Toggle(Switch::Deinterlace) => {
                self.settings.deinterlace = !self.settings.deinterlace;
                self.save_settings();
                self.apply_picture_settings();
                self.last_activity = std::time::Instant::now();
            }
            Message::Toggle(sw) => {
                match sw {
                    Switch::GpuVideo | Switch::Deinterlace => {}
                    Switch::UseTags => {
                        self.settings.use_tags = !self.settings.use_tags;
                        // the queue's names are read again the new way
                        self.queue_info.clear();
                    }
                    Switch::ShowCovers => self.settings.show_covers = !self.settings.show_covers,
                }
                self.save_settings();
                // titles and pictures change with these, so look again
                if !self.settings.show_covers {
                    self.covers.clear();
                }
                // with tags off, the names from the folders have to come back
                self.full_rescan = true;
                return self.start_scan();
            }
            Message::RemoveFolder(i) => {
                self.settings.remove_folder(i);
                self.save_settings();
                return self.start_scan();
            }
            Message::Rescan => {
                self.full_rescan = true;
                return self.start_scan();
            }
            Message::LibraryChanged => {
                if self.scanning {
                    self.rescan_due = true;
                    return Task::none();
                }
                return self.start_scan();
            }
            Message::ResetPlays => {
                self.plays.clear();
                self.played.clear();
                for file in [plays_path(), played_path()] {
                    if let Err(e) = std::fs::remove_file(file) {
                        if e.kind() != std::io::ErrorKind::NotFound {
                            self.notice = Some("The play history could not be cleared.".into());
                        }
                    }
                }
                if !self.forget_positions() {
                    self.notice = Some("The play history could not be cleared.".into());
                }
            }
            Message::AskInput(s) => {
                if let Some((_, v)) = &mut self.ask {
                    *v = s;
                }
            }
            Message::Picked(job, playback, r) => {
                self.picked(job, playback, r);
                if std::mem::take(&mut self.scan_wanted) {
                    return self.start_scan();
                }
            }
            Message::AskSubmit => {
                self.submit_ask();
                if std::mem::take(&mut self.scan_wanted) {
                    return self.start_scan();
                }
            }
            Message::AskCancel => {
                if matches!(self.ask, Some((Ask::NewPlaylist, _))) {
                    self.adding = None;
                }
                self.ask = None;
            }
            Message::Radio(msg) => return self.radio_msg(msg),
            Message::EditStation(i) => {
                self.show_section(Section::Radio);
                return self.radio_msg(radio_page::Msg::Edit(i));
            }
            Message::SetDevice(name) => {
                for e in [&self.engine, &self.video].into_iter().flatten() {
                    e.set("audio-device", json!(name));
                }
                if let Some(dir) = device_path().parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                if let Err(e) = std::fs::write(device_path(), &name) {
                    self.notice = Some(format!("Could not remember the output device ({e})."));
                }
                self.device = name;
                self.show_devices = false;
            }
            Message::ToggleFavourite(path) => self.toggle_favourite(path),
        }
        Task::none()
    }

    /// Stops mpv before the window goes. Returning a message from `on_app_exit`
    /// would cancel the close, so this runs here and the window closes normally.
    fn shutdown(&mut self) {
        self.note_position();
        let mut any = false;
        for e in [&self.engine, &self.video].into_iter().flatten() {
            e.command(vec![json!("quit")]);
            any = true;
        }
        if any {
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
        // The engines run on threads of their own, and the event loop can outlast the
        // window on some paths. Make sure the process ends after a short grace period.
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(2));
            std::process::exit(0);
        });
    }
}

impl cosmic::Application for App {
    type Executor = cosmic::executor::Default;
    type Flags = Launch;
    type Message = Message;
    const APP_ID: &'static str = APP_ID;

    fn dbus_activation(&mut self, msg: cosmic::dbus_activation::Message) -> Task<Message> {
        // The window is brought forward by libcosmic. Files from a second launch
        // go through `update` like a drop, so their notice and cue are handled there.
        match msg.msg {
            cosmic::dbus_activation::Details::ActivateAction { action, args } if action == OPEN_ACTION => Task::done(cosmic::Action::App(Message::Forwarded(args))),
            _ => Task::none(),
        }
    }

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, launch: Launch) -> (Self, Task<Message>) {
        let start = launch.files;
        let mut app = App {
            core,
            engine: None,
            problem: None,
            notice: None,
            history_problem: None,
            tracks: Vec::new(),
            scanning: true,
            rescan_due: false,
            full_rescan: false,
            stations: Vec::new(),
            section: Section::ListenNow,
            menu: None,
            menu_at: Point::ORIGIN,
            card_page: None,
            select_mode: false,
            confirm_trash: false,
            station_menu: None,
            window_size: Size::ZERO,
            modifiers: Default::default(),
            anchor: None,
            pointer: Point::ORIGIN,
            area: Size::ZERO,
            selection: None,
            hide_sidebar: false,
            search: String::new(),
            queue: Vec::new(),
            index: None,
            playing: None,
            detached: None,
            station: None,
            show_queue: false,
            window_width: 1100.0,
            col_drag: None,
            queue_drag: None,
            picked: None,
            last_pick: None,
            hover_item: None,
            track_drag: None,
            cursor: Point::ORIGIN,
            drops: Vec::new(),
            drop_x: 0.0,
            drop_seen: false,
            queue_hover: false,
            queue_info: std::collections::HashMap::new(),
            hide_video_queue: false,
            video_hidden: false,
            scan_wanted: false,
            devices: Vec::new(),
            device: String::from("auto"),
            show_devices: false,
            pending_device: None,
            mini: false,
            pending_size: None,
            shown_size: None,
            anim: None,
            reveal_pending: false,
            #[cfg(windows)]
            edge_drag: None,


            window_at: None,
            mini_at: None,
            full_at: None,
            held_size: None,
            size_switch: 0,
            shuffle: false,
            preloaded: None,
            adopting: false,
            repeat: Repeat::Off,
            now: Now::default(),
            volume: 80.0,
            muted: false,
            drag: None,
            ask: None,
            playback: 0,
            fallback: None,
            radio: Default::default(),
            about: false,
            start,
            favourites: std::fs::read_to_string(favourites_path()).ok().and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok()).unwrap_or_default().into_iter().collect(),
            // Only local files are counted: an address kept by an older build is dropped here
            // and so is not written back on the next save.
            plays: std::fs::read_to_string(plays_path())
                .ok()
                .and_then(|s| serde_json::from_str::<std::collections::HashMap<String, u32>>(&s).ok())
                .map(|m| m.into_iter().filter(|(k, _)| !k.contains("://")).collect())
                .unwrap_or_default(),
            awaiting_start: false,
            waiting: None,
            fail_streak: 0,
            confirmed_pos: 0.0,
            stations_error: false,
            settings: settings::Settings::load(),
            prefs: prefs::State::load(),
            covers: std::collections::HashMap::new(),
            scan_id: 0,
            video: None,
            video_failed: false,
            video_on: false,
            marquee_x: [0.0; 2],
            marquee_overflow: [0.0; 2],
            marquee_wait: [0; 2],
            begun: false,
            opened_at: None,
            frame: None,
            frame_held: None,
            frame_sent: 0,
            frame_shown: 0,
            direct: false,
            #[cfg(windows)]
            drawer: None,
            full_flag: Default::default(),
            video_size: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(video::pack_size(0, 0))),
            last_activity: std::time::Instant::now(),
            fullscreen: false,
            media_tracks: Vec::new(),
            bar_menu: None,
            chapters: Vec::new(),
            chapter: -1,
            loop_a: false,
            loop_b: false,
            speed: 1.0,
            sub_color: 0,
            aspect: 0,
            encoding: 0,
            rotation: 0,
            frame_rotation: 0,
            track_rotation: 0,
            pages: Vec::new(),
            catalog: Default::default(),
            playlists: Default::default(),
            playlists_error: None,
            played: std::fs::read_to_string(played_path())
                .ok()
                .and_then(|t| serde_json::from_str::<std::collections::HashMap<String, u64>>(&t).ok())
                .map(|m| m.into_iter().filter(|(k, _)| !k.contains("://")).collect())
                .unwrap_or_default(),
            adding: None,
            panel: None,
            info_seq: 0,
            saving: false,
            show_stats: false,
            popups: Default::default(),
            stats_music: Default::default(),
            stats_video: Default::default(),
            confirm_delete: None,
            colours: [0; 5],
            sent_filter: Some(String::new()),
            filter_seq: 0,
            tune: TUNES.map(video::Tune::default_value),
        };
        app.aspect = settings::index_of(&video::ASPECTS, &app.settings.aspect);
        app.encoding = settings::index_of(&video::ENCODINGS, &app.settings.encoding);
        app.colours = app.settings.picture_colours();
        app.tune = TUNES.map(|t| app.tune_default(t));
        match playlists::Playlists::load(&playlists_path()) {
            Ok(list) => app.playlists = list,
            Err(why) => {
                app.notice = Some(format!("Your playlists could not be read ({why}). They are left as they are."));
                app.playlists_error = Some(why);
            }
        }
        match library::load_stations() {
            Ok(list) => {
                app.stations = list;
                app.load_logos();
            }
            Err(why) => {
                app.stations_error = true;
                app.notice = Some(format!("Your saved stations could not be read ({why}). They are left as they are."));
            }
        }
        let title = match app.core.main_window_id() {
            Some(id) => app.set_window_title("Leapy".into(), id),
            None => Task::none(),
        };
        // the app draws its own title bar (see titlebar), so the desktop header is left off
        app.core.window.show_headerbar = false;
        // and it fills the window edge to edge: the desktop's padding around the
        // content was only on the right, which left a strip there
        app.core.window.border_padding = Some(0);
        let scan = app.start_scan();
        (app, Task::batch([title, scan]))
    }


    fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![
            engine::subscription().map(Message::Engine),
            mpris::subscription().map(Message::Mpris),
            video::subscription(self.settings.gpu_video, self.video_size.clone(), self.full_flag.clone()).map(Message::Video),
            cosmic::iced::window::resize_events().map(|(id, size)| Message::WindowResized(id, size)),
            cosmic::iced::window::events().map(|(id, event)| Message::WindowEvent(id, event)),
        ];
        // Escape also closes menus and small windows when no video is shown
        if (self.menu.is_some() || self.ask.is_some() || self.adding.is_some() || self.panel.is_some() || self.prefs.capturing.is_some() || self.about || self.show_devices) && !self.video_on {
            subs.push(cosmic::iced::event::listen_with(key_message));
        }
        if self.video_on {
            subs.push(cosmic::iced::event::listen_with(key_message));
            subs.push(cosmic::iced::time::every(std::time::Duration::from_millis(500)).map(|_| Message::Tick));
        }
        // a window edge being resized follows the pointer until the button is let go
        #[cfg(windows)]
        if self.edge_drag.is_some() {
            subs.push(cosmic::iced::time::every(std::time::Duration::from_millis(12)).map(|_| Message::EdgeDragTick));
        }
        // a song list column edge or the queue's edge follows the pointer until it is let go
        if self.col_drag.is_some() || self.queue_drag.is_some() {
            subs.push(cosmic::iced::event::listen_with(column_drag_message));
        }
        // a change in the library folders reads the library again
        subs.push(folder_watch::subscription(self.settings.roots()).map(|()| Message::LibraryChanged));
        // files opened while the player is running arrive from the launch that named them
        subs.push(handover::subscription().map(Message::Forwarded));
        // Ctrl and Shift held down choose several rows, and the pointer's place is kept for menus
        subs.push(cosmic::iced::event::listen_with(input_message));
        // a track row under the pointer, or a drag from one, follows the pointer
        if self.hover_item.is_some() || self.track_drag.is_some() {
            subs.push(cosmic::iced::event::listen_with(track_drag_message));
        }
        // the Now Playing lines only tick while one of them is wider than the bar
        if !self.video_on && (self.playing.is_some() || self.station.is_some()) && self.marquee_overflow.iter().any(|o| *o > 0.0) {
            subs.push(cosmic::iced::time::every(std::time::Duration::from_millis(50)).map(|_| Message::MarqueeTick));
        }
        Subscription::batch(subs)
    }

    fn on_close_requested(&self, id: cosmic::iced::window::Id) -> Option<Message> {
        self.popup_of(id).map(Message::PopupClosed)
    }

    fn view_window(&self, id: cosmic::iced::window::Id) -> Element<'_, Message> {
        if let Some(popup) = self.popup_of(id) {
            return self.popup_view(popup);
        }
        widget::Space::new().width(Length::Fill).height(Length::Fill).into()
    }

    fn on_app_exit(&mut self) -> Option<Message> {
        self.shutdown();
        None
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        // all of them, not only the shown one: a new notice behind an engine
        // problem still sounds
        let before: Vec<String> = self.all_messages().cloned().collect();
        let mut task = self.handle(message);
        // a new notice or error sounds a cue; the text itself waits in the status bar
        if has_new_message(&before, self.all_messages()) {
            lapin_ux_core::sound::play(MESSAGE_SOUND);
        }
        // a dropped station is tried again after a pause
        if let Some(wait) = self.reconnect_timer() {
            task = Task::batch([task, wait]);
        }
        // new entries in the queue get their names and lengths
        if let Some(read) = self.read_queue_info() {
            task = Task::batch([task, read]);
        }
        // prompts, the playlist chooser, Properties and the statistics open
        // and close their own windows
        task = Task::batch([task, self.sync_popups()]);
        // the mini player has no menus, and the right-click menu goes with the picture
        let picture = self.video_on && !self.video_hidden && (self.fullscreen || (self.pages.is_empty() && self.section == Section::Videos));
        if self.menu.is_some_and(|m| self.mini || (m.id == MenuId::Video && !picture)) {
            self.menu = None;
        }
        // full screen is only for the picture, and leaving it keeps the small windows in sight
        if self.fullscreen && (!self.video_on || self.ask.is_some() || self.adding.is_some() || self.panel.is_some()) {
            task = Task::batch([task, self.set_fullscreen(false)]);
        }
        // A picture nobody sees is not drawn: the engine skips frames while the size is
        // zero and owes one, which it draws once the view gives the size again.
        if !self.picture_on_screen() {
            self.video_size.store(video::pack_size(0, 0), std::sync::atomic::Ordering::Relaxed);
        }
        mpris::publish(self.mpris_state());
        task
    }

    fn view(&self) -> Element<'_, Message> {
        // the sizer is always there, so the page's widget state is kept
        let page = cosmic::iced::widget::stack![self.window_page(), sizer::sizer(self.pending_size, Message::WindowSized)]
            .width(Length::Fill)
            .height(Length::Fill);
        // An undecorated window is not resized from its edges, so the edges are grips.
        let page = page.push(resize_grips());
        // while a track is dragged, its name follows the pointer
        let page = match self.track_drag.as_ref().filter(|d| d.moved) {
            Some(drag) => {
                let over_queue = self.queue_on_screen() && self.queue_hover;
                page.push(drag_label(drag, self.cursor, over_queue))
            }
            None => page,
        };



        // Files dropped anywhere play; dropped on the queue they join it. One
        // target for the whole window: an outer target would win over one inside it.
        // Always a copy, so the file manager never deletes what was dropped.
        use cosmic::iced::clipboard::dnd::DndAction;
        widget::dnd_destination(page, vec![DROP_MIME.into()])
            .action(DndAction::Copy)
            .preferred_action(DndAction::Copy)
            .on_finish(|_, data, _, x, _| Message::Dropped(x as f32, data))
            .into()
    }
}

impl App {
    /// Puts back the usual minimum size and no maximum.
    fn release_limits(&mut self) -> Task<Message> {
        self.held_size = None;
        let Some(id) = self.core.main_window_id() else { return Task::none() };
        let least = if self.mini { MINI_SIZE } else { FULL_LEAST };
        cosmic::iced::window::set_min_size(id, Some(least)).chain(cosmic::iced::window::set_max_size(id, None))
    }

    /// Everything the window shows.
    fn window_page(&self) -> Element<'_, Message> {
        if self.fullscreen && self.video_on {
            let mut page = column::with_capacity(2);
            if let Some(msg) = &self.notice {
                let notice = container(text::body(msg.clone())).padding([4, 16]);
                page = page.push(notice);
            }
            page = page.push(self.video_page());
            return container(lapin_ux_ui::a11y::group("Video", page)).width(Length::Fill).height(Length::Fill).into();
        }
        if self.mini {
            // the title bar's box button goes back to the full player
            // no room for messages here: the cue sounds, and the full player's status bar shows them
            let page = column::with_capacity(1).push(self.transport());
            return container(lapin_ux_ui::a11y::group("Mini player", column::with_capacity(2).push(titlebar(true)).push(page))).class(palette::background()).width(Length::Fill).height(Length::Fill).into();
        }
        let body = match self.pages.last() {
            Some(page) => self.page_view(page),
            None => self.section_view(),
        };
        let mut main = row::with_capacity(4);
        if !self.hide_sidebar {
            main = main.push(container(self.sidebar()).height(Length::Fill).class(palette::panel())).push(palette::vline());
        }
        main = main.push(container(body).width(Length::Fill).height(Length::Fill));
        if self.show_queue {
            // the queue draws its own edge, which is also where it is resized
            main = main.push(container(self.queue_panel()).height(Length::Fill).class(palette::panel()));
        }
        // nothing opens between the bar and the page: prompts, the playlist
        // chooser and Properties have windows of their own, and the selection
        // sits at the foot, over the status bar
        let mut page = column::with_capacity(5).push(container(main).height(Length::Fill));
        if let Some(bar) = self.selection_bar() {
            page = page.push(palette::line()).push(bar);
        }
        page = page.push(palette::line()).push(status_bar(self));
        // the output device list opens over the page, under its button. Always
        // a stack, so opening it does not reset the page under it.
        let mut under_bar = cosmic::iced::widget::stack![page].width(Length::Fill).height(Length::Fill);
        if self.show_devices {
            let backdrop = widget::mouse_area(widget::Space::new().width(Length::Fill).height(Length::Fill)).on_press(Message::CloseDevices).on_right_press(Message::CloseDevices);
            // the list keeps a gap from the window's bottom and scrolls within what is left
            let placed = container(self.device_drawer()).padding([4.0, DRAWER_RIGHT, 8.0, 0.0]).align_x(Alignment::End).width(Length::Fill).height(Length::Fill);
            under_bar = under_bar.push(backdrop).push(placed);
        }
        let page = column::with_capacity(2).push(self.transport()).push(under_bar);
        // an open menu is drawn over everything under the bar
        let below = self.with_bar_menu(page.into());
        let page = column::with_capacity(3).push(titlebar(false)).push(self.menu_bar()).push(below);
        let mut page = cosmic::iced::widget::stack![page].width(Length::Fill).height(Length::Fill);
        if let Some(layer) = self.context_menu_layer() {
            page = page.push(layer);
        }
        if self.about {
            page = page.push(about_dialog());
        }
        container(lapin_ux_ui::a11y::group("Leapy", page)).class(palette::background()).width(Length::Fill).height(Length::Fill).into()
    }
}

/// Help > About: who made the player and what it is built on, over a dimmed window.
fn about_dialog<'a>() -> Element<'a, Message> {
    let close = Message::Do(Action::About);
    let head = row::with_capacity(2)
        .align_y(Alignment::Center)
        .push(widget::text::title4("About Leapy").width(Length::Fill))
        .push(button::icon(crate::icons::get("lapin-window-close")).name("Close").on_press(close.clone()).class(palette::flat()));
    let tile = lapin_ux_ui::a11y::hidden(crate::icons::app(84));
    let small = |s: &'static str| text::caption(s).width(Length::Fill);
    let notes = column::with_capacity(3)
        .spacing(8)
        .push(small("Plays through mpv (GPL-2.0-or-later) and FFmpeg. Their licence files ship with this package."))
        .push(small("Leapy is not affiliated with or endorsed by Microsoft. It uses no Microsoft logos, artwork or proprietary fonts."))
        .push(small("Nothing leaves this computer until you ask for it, such as when you search for radio stations."));
    let body = column::with_capacity(5)
        .spacing(8)
        .align_x(Alignment::Center)
        .push(tile)
        .push(palette::h2("Leapy"))
        .push(text::caption(concat!("Version ", env!("CARGO_PKG_VERSION"))))
        .push(container(text::body("The media player for Lapin UX: music, videos and internet radio.")).padding([8, 0]))
        .push(container(notes).padding(16).width(Length::Fill).class(palette::note()));
    let card = column::with_capacity(5)
        .push(container(head).padding([16, 16, 16, 24]))
        .push(palette::line())
        .push(container(body).padding([24, 32]))
        .push(palette::line())
        .push(container(palette::primary("Close").on_press(close.clone())).center_x(Length::Fill).padding(16));
    let card = container(lapin_ux_ui::a11y::group("About Leapy", card)).width(Length::Fixed(440.0)).class(palette::menu(12.0));
    // a click on the dim layer closes the dialog; the card itself takes clicks
    let card = cosmic::widget::mouse_area(card).on_press(Message::Activity);
    let scrim = cosmic::widget::mouse_area(container(card).center(Length::Fill).padding(16).class(palette::scrim())).on_press(close);
    scrim.into()
}

/// The line along the bottom: the latest notice or error, or else what is
/// playing (or that the player is ready). While a message shows, what is
/// playing moves to the right end.
fn status_bar(app: &App) -> Element<'_, Message> {
    let what = if app.playing.is_some() || app.station.is_some() {
        format!("{}: {}", if app.now.paused { "Paused" } else { "Playing" }, app.shown().title)
    } else {
        "Ready".to_owned()
    };
    let messages: Vec<&str> = app.messages().map(String::as_str).collect();
    let line: Element<'_, Message> = if messages.is_empty() {
        palette::caption(what).wrapping(cosmic::iced::widget::text::Wrapping::None).into()
    } else {
        // a message can be long, so it wraps rather than being cut off
        row::with_capacity(2)
            .spacing(12)
            .push(palette::caption(messages.join("  ·  ")).wrapping(cosmic::iced::widget::text::Wrapping::WordOrGlyph).width(Length::Fill))
            .push(palette::caption(what).wrapping(cosmic::iced::widget::text::Wrapping::None))
            .into()
    };
    container(line).padding([4, 12]).width(Length::Fill).class(palette::panel()).into()
}

/// The sound event (freedesktop name) for a new notice or error.
const MESSAGE_SOUND: &str = "dialog-warning";

/// Whether a message is up now that was not up before.
fn has_new_message<'a>(before: &[String], mut now: impl Iterator<Item = &'a String>) -> bool {
    now.any(|m| !before.contains(m))
}

/// The window's own title bar: the title, dragged to move the window, and the
/// mini player, minimise, maximise and close buttons. Double click maximises.
/// The mini player can't be maximised, so it has no maximise button.
fn titlebar<'a>(mini: bool) -> Element<'a, Message> {
    let name = row::with_capacity(2)
        .spacing(8)
        .padding([0, 0, 0, 6])
        .align_y(Alignment::Center)
        .push(lapin_ux_ui::a11y::hidden(crate::icons::app(16)))
        .push(text::body("Leapy").size(13).font(cosmic::font::semibold()));
    let mut drag = widget::mouse_area(container(name).width(Length::Fill).height(Length::Fill).align_y(Alignment::Center)).on_press(Message::WindowDrag);
    if !mini {
        drag = drag.on_double_click(Message::WindowMaximise);
    }
    // The window glyphs come from the player's own icon set, so they line up
    // and look the same whatever icon theme is installed (white on the close
    // button's red, since they take the text colour).
    let win = |glyph: &'static str, label: &'static str, msg: Message, class: cosmic::theme::Button| {
        button::custom(container(crate::icons::icon(glyph, 16)).center(Length::Fill))
            .width(Length::Fixed(32.0))
            .height(Length::Fixed(28.0))
            .padding(0)
            .name(label)
            .on_press(msg)
            .class(class)
    };
    let mut controls = row::with_capacity(4)
        .spacing(2)
        .push(win("lapin-window-mini", if mini { "Full player" } else { "Mini player" }, Message::Do(Action::ToggleMini), palette::flat()))
        .push(win("lapin-window-minimise", "Minimise the window", Message::WindowMinimise, palette::flat()));
    if !mini {
        controls = controls.push(win("lapin-window-maximise", "Maximise the window", Message::WindowMaximise, palette::flat()));
    }
    let controls = controls.push(win("lapin-window-close", "Close the window", Message::WindowClose, palette::close_button()));
    let bar = container(row::with_capacity(2).spacing(8).padding([0, 6]).align_y(Alignment::Center).push(drag).push(controls))
        .width(Length::Fill)
        .height(Length::Fixed(40.0))
        .align_y(Alignment::Center)
        .class(palette::panel());
    lapin_ux_ui::a11y::group("Title bar", column::with_capacity(2).push(bar).push(palette::line())).into()
}

/// What a key or the mouse means while a video is shown. Other keys count as
/// activity, so the control bar comes back.
fn key_message(event: cosmic::iced::Event, status: cosmic::iced::event::Status, _id: cosmic::iced::window::Id) -> Option<Message> {
    use cosmic::iced::{Event, keyboard, mouse};
    match event {
        Event::Mouse(mouse::Event::CursorMoved { .. }) => Some(Message::Activity),
        Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) if status == cosmic::iced::event::Status::Ignored => Some(key_to_message(&key, modifiers.is_empty())),
        _ => None,
    }
}

fn column_drag_message(event: cosmic::iced::Event, _status: cosmic::iced::event::Status, _id: cosmic::iced::window::Id) -> Option<Message> {
    use cosmic::iced::{Event, mouse};
    match event {
        Event::Mouse(mouse::Event::CursorMoved { position }) => Some(Message::ColumnMove(position.x)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left) | mouse::Event::CursorLeft) => Some(Message::ColumnDrop),
        _ => None,
    }
}

/// The label that follows a drag: the track's name, or "Add to queue" over the queue.
fn drag_label<'a>(drag: &TrackDrag, at: Point, over_queue: bool) -> Element<'a, Message> {
    let title = match drag.items.as_slice() {
        [one] if !one.title.is_empty() => one.title.clone(),
        [one] => one.target.clone(),
        many => format!("{} songs", many.len()),
    };
    let label = if over_queue { format!("Add to queue: {title}") } else { title };
    let chip = container(text::body(label)).padding([6, 10]).class(palette::popover());
    container(chip)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([at.y + 18.0, 0.0, 0.0, at.x + 14.0])
        .into()
}

fn track_drag_message(event: cosmic::iced::Event, _status: cosmic::iced::event::Status, _id: cosmic::iced::window::Id) -> Option<Message> {
    use cosmic::iced::{Event, mouse};
    match event {
        Event::Mouse(mouse::Event::CursorMoved { position }) => Some(Message::TrackMove(position)),
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => Some(Message::TrackPress),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => Some(Message::TrackRelease),
        _ => None,
    }
}

fn input_message(event: cosmic::iced::Event, _status: cosmic::iced::event::Status, _id: cosmic::iced::window::Id) -> Option<Message> {
    use cosmic::iced::{Event, keyboard, mouse};
    match event {
        Event::Keyboard(keyboard::Event::ModifiersChanged(m)) => Some(Message::Modifiers(m)),
        Event::Mouse(mouse::Event::CursorMoved { position }) => Some(Message::CursorAt(position)),
        _ => None,
    }
}

/// A file on this computer, which can go to the Trash (a station cannot).
fn is_local(song: &playlists::Song) -> bool {
    !song.target.contains("://")
}

/// A row's item as a playlist song, for the selection.
fn song_of(item: &Item) -> playlists::Song {
    playlists::Song { title: item.title.clone(), artist: item.artist.clone(), target: item.target.clone(), video: item.kind == Kind::Video }
}

/// A selected song as a row's item, to play it.
fn item_of(song: &playlists::Song) -> Item {
    Item::new(song.title.clone(), song.artist.clone(), song.target.clone(), if song.video { Kind::Video } else { Kind::Audio })
}

fn key_to_message(key: &cosmic::iced::keyboard::Key, plain: bool) -> Message {
    use cosmic::iced::keyboard::{Key, key::Named};
    if matches!(key, Key::Named(Named::Escape)) {
        return Message::LeaveFullscreen;
    }
    match keys::name(key).filter(|_| plain) {
        Some(name) => Message::Pref(prefs::Msg::Key(name)),
        None => Message::Activity,
    }
}

#[cfg(test)]
mod key_tests {
    use super::*;
    use cosmic::iced::keyboard::{Key, key::Named};

    #[test]
    fn plain_keys_are_passed_on_by_name() {
        let named = |key: Key, name: &str| matches!(key_to_message(&key, true), Message::Pref(prefs::Msg::Key(n)) if n == name);
        assert!(matches!(key_to_message(&Key::Named(Named::Escape), true), Message::LeaveFullscreen));
        assert!(named(Key::Character("F".into()), "f"));
        assert!(named(Key::Named(Named::Enter), "Enter"));
        assert!(matches!(key_to_message(&Key::Character("f".into()), false), Message::Activity));
        assert!(matches!(key_to_message(&Key::Named(Named::Shift), true), Message::Activity));
    }
}

/// Turns off Windows' own show and hide fade for the main window, so showing it again
/// is immediate. Looked up by its class and title, the way winit names the window.
#[cfg(windows)]
fn no_window_fade() {
    use windows_sys::Win32::Foundation::TRUE;
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_TRANSITIONS_FORCEDISABLED, DwmSetWindowAttribute};
    let Some(hwnd) = main_hwnd() else { return };
    let on = TRUE;
    // SAFETY: `hwnd` is a live window and `on` outlives the call.
    unsafe {
        DwmSetWindowAttribute(hwnd, DWMWA_TRANSITIONS_FORCEDISABLED as u32, (&on as *const i32).cast(), std::mem::size_of::<i32>() as u32);
    }
}

/// Only Windows fades and cloaks windows; these keep the shared switch code building elsewhere.
#[cfg(not(windows))]
fn no_window_fade() {}
#[cfg(not(windows))]
fn set_cloaked(_on: bool) {}

/// Thin strips along the right, bottom and left edges and the bottom corners. A press
/// on one starts a resize from that side, as the window's own border would.
fn resize_grips<'a>() -> Element<'a, Message> {
    use cosmic::iced::window::Direction;
    const EDGE: f32 = 6.0;
    const CORNER: f32 = 14.0;
    let grip = |direction: Direction, w: Length, h: Length, x: Alignment, y: Alignment| -> Element<'a, Message> {
        // the pointer shows the resize arrow for this side, as the window's own border does
        let arrow = match direction {
            Direction::East | Direction::West => cosmic::iced::mouse::Interaction::ResizingHorizontally,
            Direction::South => cosmic::iced::mouse::Interaction::ResizingVertically,
            Direction::SouthEast => cosmic::iced::mouse::Interaction::ResizingDiagonallyDown,
            _ => cosmic::iced::mouse::Interaction::ResizingDiagonallyUp,
        };
        let strip = widget::mouse_area(widget::Space::new().width(w).height(h)).interaction(arrow).on_press(Message::ResizeFrom(direction));
        container(strip).width(Length::Fill).height(Length::Fill).align_x(x).align_y(y).into()
    };
    let (edge, corner) = (Length::Fixed(EDGE), Length::Fixed(CORNER));
    cosmic::iced::widget::stack![
        // the corners come last, so they are on top where the edges meet
        grip(Direction::East, edge, Length::Fill, Alignment::End, Alignment::Start),
        grip(Direction::West, edge, Length::Fill, Alignment::Start, Alignment::Start),
        grip(Direction::South, Length::Fill, Length::Fixed(12.0), Alignment::Start, Alignment::End),
        grip(Direction::SouthEast, corner, corner, Alignment::End, Alignment::End),
        grip(Direction::SouthWest, corner, corner, Alignment::Start, Alignment::End),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Cloaks or uncloaks the main window: a cloaked window keeps drawing, but Windows
/// does not show it.
#[cfg(windows)]
fn set_cloaked(on: bool) {
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
    let Some(hwnd) = main_hwnd() else { return };
    let value: i32 = on.into();
    // SAFETY: `hwnd` is a live window and `value` outlives the call.
    unsafe {
        DwmSetWindowAttribute(hwnd, DWMWA_CLOAK as u32, (&value as *const i32).cast(), std::mem::size_of::<i32>() as u32);
    }
}

/// The main window, looked up by its class and title, the way winit names the window.
#[cfg(windows)]
fn main_hwnd() -> Option<windows_sys::Win32::Foundation::HWND> {
    use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW;
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let (class, title) = (wide("Window Class"), wide("Leapy"));
    // SAFETY: both strings are NUL-terminated UTF-16 buffers that live across the call.
    let hwnd = unsafe { FindWindowW(class.as_ptr(), title.as_ptr()) };
    (!hwnd.is_null()).then_some(hwnd)
}

/// Gives the main window its place and size in one call, so the switch to the full
/// player shows no in-between frame (moved but small, or grown but not moved).
/// `x`, `y` and `size` are logical, the way iced gives them; `size` is the inside of
/// the window. False when the window was not found or the call failed.
#[cfg(windows)]
fn set_window_rect(x: f32, y: f32, size: Size) -> bool {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetClientRect, GetWindowRect, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos};
    let Some(hwnd) = main_hwnd() else { return false };
    // SAFETY: `hwnd` is a live window; the rectangles live across the calls.
    unsafe {
        let dpi = GetDpiForWindow(hwnd);
        let scale = if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 };
        let px = |v: f32| (v * scale).round() as i32;
        let (mut outer, mut inner) = (RECT { left: 0, top: 0, right: 0, bottom: 0 }, RECT { left: 0, top: 0, right: 0, bottom: 0 });
        if GetWindowRect(hwnd, &mut outer) == 0 || GetClientRect(hwnd, &mut inner) == 0 {
            return false;
        }
        // Any frame around the inside, as winit counts it when it sets a size.
        let extra_w = (outer.right - outer.left) - (inner.right - inner.left);
        let extra_h = (outer.bottom - outer.top) - (inner.bottom - inner.top);
        SetWindowPos(hwnd, std::ptr::null_mut(), px(x), px(y), px(size.width) + extra_w, px(size.height) + extra_h, SWP_NOZORDER | SWP_NOACTIVATE) != 0
    }
}
/// Whether another copy of the player already holds its lock. The lock is a named
/// mutex that stays open until this process exits. The second copy passes its files
/// over (`handover`) and exits. Linux holds a socket instead (`handover::claim`).
#[cfg(windows)]
fn another_instance_running() -> bool {
    use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    let name: Vec<u16> = "Local\\dev.lapinux.Leapy".encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: `name` is a NUL-terminated UTF-16 string that lives across the call.
    // The handle is not closed: the lock is held until the process exits.
    let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    if handle.is_null() {
        return false;
    }
    unsafe { GetLastError() == ERROR_ALREADY_EXISTS }
}

/// Brings the main window to the front, restoring it if it was minimised.
#[cfg(windows)]
fn raise_window() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindow};
    let Some(hwnd) = main_hwnd() else { return };
    // SAFETY: `hwnd` is a live window and the calls take no pointers.
    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        }
        SetForegroundWindow(hwnd);
    }
}

/// The files and addresses this launch was given.
fn launch_files() -> Vec<String> {
    std::env::args().skip(1).map(|a| launch_path(open_target(&a))).collect()
}

fn main() -> cosmic::iced::Result {
    lapin_ux_core::crash::install("leapy");
    #[cfg(windows)]
    let running = another_instance_running();
    #[cfg(unix)]
    let running = match handover::claim() {
        Ok(first) => !first,
        Err(why) => {
            eprintln!("Leapy could not tell whether it is already running ({why}), so it did not start.");
            return Ok(());
        }
    };
    if running {
        if !handover::send(&launch_files()) {
            eprintln!("Leapy is already running, and did not take the files.");
        }
        return Ok(());
    }
    // after the instance check, so a second copy never moves folders
    engine::migrate_config_dir();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "warn".into()))
        .log_internal_errors(false)
        .init();
    let files = launch_files();
    // A launch with files is forwarded to the running copy, which plays them;
    // a launch without any just brings that copy's window forward.
    let launch = Launch { action: (!files.is_empty()).then(|| OPEN_ACTION.to_string()), files };
    cosmic::app::run_single_instance::<App>(
        Settings::default().size(FULL_SIZE).size_limits(cosmic::iced::Limits::NONE.min_width(FULL_LEAST.width).min_height(FULL_LEAST.height)),
        launch,
    )
}

/// What becomes of a notice when the next item starts or loads. The mini player
/// can't show one, so there it waits for the full player, however many items
/// go by first.
fn notice_for_next_item(notice: Option<String>, mini: bool) -> Option<String> {
    if mini { notice } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drop_lists_its_paths_and_addresses() {
        let data = b"# from a file manager\r\nfile:///home/me/My%20Song.mp3\r\n\r\nhttps://example.com/stream\r\nfile:///tmp/100%25\n";
        assert_eq!(dropped_targets(data), ["/home/me/My Song.mp3", "https://example.com/stream", "/tmp/100%"]);
    }

    #[test]
    fn a_notice_is_kept_through_track_changes_only_in_the_mini_player() {
        let notice = || Some("This station could not be played.".to_string());
        // two items start and load in the mini player: still waiting
        let mut kept = notice();
        for _ in 0..4 {
            kept = notice_for_next_item(kept, true);
        }
        assert_eq!(kept, notice());
        assert_eq!(notice_for_next_item(notice(), false), None);
        assert_eq!(notice_for_next_item(None, true), None);
    }

    #[test]
    fn only_a_message_that_was_not_up_before_sounds_the_cue() {
        let old = vec!["The settings could not be saved.".to_string()];
        let new = "That folder is already in the library.".to_string();
        assert!(!has_new_message(&old, old.iter()));
        assert!(!has_new_message(&old, std::iter::empty()));
        assert!(has_new_message(&old, [&old[0], &new].into_iter()));
        assert!(has_new_message(&[], std::iter::once(&new)));
    }

    #[test]
    fn videos_wait_for_the_video_engine_and_fall_back_only_when_it_failed() {
        // (video file, video ready, video failed, music process still starting)
        assert_eq!(route(true, true, false, false), Route::Video);
        assert_eq!(route(true, true, false, true), Route::Video);
        assert_eq!(route(true, false, false, false), Route::Wait);
        assert_eq!(route(true, false, false, true), Route::Wait);
        assert_eq!(route(true, false, true, true), Route::Wait);
        assert_eq!(route(true, false, true, false), Route::Music);
        // music is never held back
        assert_eq!(route(false, false, false, true), Route::Music);
        assert_eq!(route(false, true, false, false), Route::Music);
    }

    #[test]
    fn a_video_still_reopens_after_the_queue_was_cleared() {
        let (mut app, _) = <App as cosmic::Application>::init(Core::default(), crate::Launch { files: Vec::new(), action: None });
        let item = Item::new("clip".into(), String::new(), "/videos/clip.mkv".into(), Kind::Video);
        // playing in the window
        app.queue = vec![item.clone()];
        app.index = Some(0);
        app.playing = Some(item);
        app.video_on = true;
        let _ = app.do_action(Action::ClearQueue);
        app.video_gone("test");
        // no music engine has started here, so the same play is held for it
        assert_eq!(app.waiting, Some(false));
        assert_eq!(app.playing.as_ref().map(|i| i.target.as_str()), Some("/videos/clip.mkv"));
        assert_eq!(app.index, None);
        assert!(app.queue.is_empty());
    }

    fn app(start: Vec<String>) -> App {
        <App as cosmic::Application>::init(Core::default(), Launch { files: start, action: None }).0
    }

    #[test]
    fn mini_player_cannot_be_maximised_and_builds() {
        let mut app = app(Vec::new());
        app.mini = true;
        app.window_width = MINI_SIZE.width;
        let _ = cosmic::Application::view(&app);
        assert!(app.do_action(Action::Maximise).units() == 0);
        assert!(app.handle(Message::WindowMaximise).units() == 0);
    }

    #[test]
    fn small_windows_open_close_and_build() {
        use popup::Popup;
        let mut app = app(Vec::new());
        app.mini = true;
        let song = playlists::Song { title: "One".into(), artist: String::new(), target: "/music/one.mp3".into(), video: false };
        app.adding = Some(vec![song.clone()]);
        let _ = app.sync_popups();
        assert!(app.popups[Popup::Add.index()].is_some());
        let _ = app.popup_view(Popup::Add);
        // naming a new playlist takes over from the chooser, in its own window
        let _ = app.handle(Message::AddToNew);
        let _ = app.sync_popups();
        assert!(app.popups[Popup::Add.index()].is_none());
        let (id, title) = app.popups[Popup::Ask.index()].clone().expect("prompt window");
        assert_eq!(title, "New playlist");
        let _ = app.popup_view(Popup::Ask);
        // OK waits for a name: an empty answer leaves the window open
        let _ = app.handle(Message::AskInput("  ".into()));
        let _ = app.handle(Message::AskSubmit);
        assert!(app.ask.is_some());
        // the window manager closing it cancels the prompt, and the mini player stays
        let _ = app.handle(cosmic::Application::on_close_requested(&app, id).expect("its own window"));
        assert!(app.ask.is_none() && app.adding.is_none() && app.mini);
        let _ = app.sync_popups();
        assert!(app.popups.iter().all(Option::is_none));
        // the selection sits at the foot of a narrow window
        app.mini = false;
        app.window_width = NARROW_WIDTH - 1.0;
        app.selection = Some(vec![song]);
        let _ = cosmic::Application::view(&app);
    }

    #[test]
    fn properties_tabs_stay_on_the_same_item() {
        use popup::Popup;
        let mut app = app(Vec::new());
        let file = Item::new("One".into(), String::new(), "/music/one.mp3".into(), Kind::Audio);
        app.panel = Some(info::Panel::Properties { item: file, rows: vec![("Size".into(), "1 KB".into())], loading: false });
        let _ = app.sync_popups();
        let _ = app.popup_view(Popup::Info);
        let _ = app.handle(Message::Info(info::Msg::TagsTab));
        assert!(matches!(app.panel, Some(info::Panel::Tags(_))));
        let _ = app.popup_view(Popup::Info);
        // the tab that is already open does nothing
        let _ = app.handle(Message::Info(info::Msg::TagsTab));
        assert!(matches!(app.panel, Some(info::Panel::Tags(_))));
        // Cancel goes back to Properties for the same file
        let _ = app.handle(Message::Info(info::Msg::PropertiesTab));
        assert!(matches!(&app.panel, Some(info::Panel::Properties { item, .. }) if item.target == "/music/one.mp3"));
        // a station has no tags to edit
        let station = Item::new("Radio".into(), String::new(), "https://example.com/live".into(), Kind::Audio);
        app.panel = Some(info::Panel::Properties { item: station, rows: Vec::new(), loading: false });
        let _ = app.popup_view(Popup::Info);
        let _ = app.handle(Message::Info(info::Msg::TagsTab));
        assert!(matches!(app.panel, Some(info::Panel::Properties { .. })));
        let _ = app.handle(Message::Info(info::Msg::Close));
        assert!(app.panel.is_none());
    }

    #[test]
    fn every_music_page_builds_and_back_returns() {
        let mut app = app(Vec::new());
        app.playlists = Default::default();
        let id = app.playlists.create("Road");
        let track = library::Track {
            path: "/music/a/one.mp3".into(),
            title: "One".into(),
            artist: "Someone".into(),
            album: "First".into(),
            kind: Kind::Audio,
            added: 1,
            meta: library::Meta { genre: "Rock".into(), composer: "Writer".into(), year: 2001, ..Default::default() },
        };
        app.playlists.add(id, &[playlists::Song { title: "One".into(), artist: String::new(), target: "/music/a/one.mp3".into(), video: false }]);
        app.played.insert("/music/a/one.mp3".into(), 5);
        app.catalog = catalog::Catalog::build(std::slice::from_ref(&track));
        app.tracks = vec![track];
        for s in [
            Section::ListenNow,
            Section::Genres,
            Section::Years,
            Section::Composers,
            Section::Folders,
            Section::Radio,
            Section::RecentlyAdded,
            Section::Artists,
            Section::Albums,
            Section::Songs,
            Section::Favourites,
            Section::Videos,
            Section::MadeForYou,
            Section::Settings,
        ] {
            app.show_section(s);
            drop(<App as cosmic::Application>::view(&app));
        }
        app.show_section(Section::Albums);
        let album = app.catalog.albums[0].key.clone();
        let pages = [
            pages::Page::Album(album),
            pages::Page::Artist("Someone".into()),
            pages::Page::Genre("Rock".into()),
            pages::Page::Year(2001),
            pages::Page::Composer("Writer".into()),
            pages::Page::Folder("/music/a".into()),
            pages::Page::RecentlyPlayed,
            pages::Page::TopPicks,
            pages::Page::Playlist(id),
        ];
        for page in pages {
            app.open_page(page);
            drop(<App as cosmic::Application>::view(&app));
        }
        app.go_back();
        assert!(app.pages.is_empty());
        app.open_page(pages::Page::TopPicks);
        app.show_section(Section::Songs);
        assert!(app.pages.is_empty());
    }

    #[test]
    fn an_open_album_page_follows_its_files_through_a_new_reading() {
        let mut app = app(Vec::new());
        let mut track = library::Track {
            path: "/music/a/one.mp3".into(),
            title: "One".into(),
            artist: "Someone".into(),
            album: "a".into(),
            kind: Kind::Audio,
            added: 1,
            meta: Default::default(),
        };
        app.set_tracks(vec![track.clone()]);
        let key = app.catalog.albums[0].key.clone();
        app.open_page(pages::Page::Album(key));
        track.album = "First".into();
        track.meta.album_artist = "Someone".into();
        app.set_tracks(vec![track.clone()]);
        let Some(pages::Page::Album(key)) = app.pages.last() else { panic!("the album page closed") };
        assert_eq!(app.catalog.album(key).map(|a| a.key.name.as_str()), Some("First"));
        // another album takes the name the open one had
        let mut other = track.clone();
        other.path = "/music/a/two.mp3".into();
        track.album = "Renamed".into();
        app.set_tracks(vec![track, other]);
        let Some(pages::Page::Album(key)) = app.pages.last() else { panic!("the album page closed") };
        assert_eq!(app.catalog.album(key).map(|a| a.key.name.as_str()), Some("Renamed"));
    }

    #[test]
    fn a_history_file_that_cannot_be_written_is_reported() {
        // a file stands where the folder should be
        let under_a_file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml/plays.json");
        assert!(write_history(&under_a_file, &[1]).is_err());
    }

    #[test]
    fn a_new_video_does_not_show_the_last_picture() {
        let mut app = app(Vec::new());
        let (video, _commands) = engine::Engine::channel();
        app.video = Some(video);
        let pending = std::sync::Arc::default();
        let picture = || video::Picture::Image(cosmic::widget::image::Handle::from_rgba(1, 1, vec![0; 4]));
        let frame = || video::Out::Frame(picture(), video::Ticket::take(&pending));
        let item = |n: &str| Item::new(n.into(), String::new(), format!("/videos/{n}.mkv"), Kind::Video);
        app.start_item(None, item("a"), false);
        app.engine_event(engine::Event::Started);
        let _ = app.video_out(frame());
        // shown only once it is on the graphics card
        assert!(app.frame.is_none());
        let first = app.frame_sent;
        app.frame_ready(first, picture(), None);
        assert!(app.frame.is_some());
        // one sent before the next file started, ready after it
        let _ = app.video_out(frame());
        let late = app.frame_sent;
        app.start_item(None, item("b"), false);
        assert!(app.video_on && app.frame.is_none());
        // one still on its way from the first video
        let _ = app.video_out(frame());
        assert_eq!(app.frame_sent, late);
        app.engine_event(engine::Event::Started);
        app.frame_ready(late, picture(), None);
        assert!(app.frame.is_none());
        let _ = app.video_out(frame());
        let (older, newer) = (app.frame_sent, app.frame_sent + 1);
        let _ = app.video_out(frame());
        // an upload that finishes after a newer one is not shown over it
        app.frame_ready(newer, picture(), None);
        app.frame_ready(older, picture(), None);
        assert_eq!(app.frame_shown, newer);
        assert!(app.frame.is_some());
    }

    #[test]
    fn a_launch_video_plays_when_the_music_engine_failed() {
        for failure_first in [true, false] {
            // an address, so the test never writes the play counts to disk
            let mut app = app(vec!["https://example.org/clip.mkv".into()]);
            let (video, _commands) = engine::Engine::channel();
            let ready = video::Out::Event(engine::Event::Ready(video));
            if failure_first {
                app.engine_event(engine::Event::Failed("no mpv".into()));
                let _ = app.video_out(ready);
            } else {
                let _ = app.video_out(ready);
                app.engine_event(engine::Event::Failed("no mpv".into()));
            }
            assert!(app.video_on);
            assert_eq!(app.playing.as_ref().map(|i| i.target.as_str()), Some("https://example.org/clip.mkv"));
        }
    }

    #[test]
    fn media_keys_still_reach_a_video_after_the_queue_was_cleared() {
        let mut app = app(Vec::new());
        let (video, mut commands) = engine::Engine::channel();
        app.video = Some(video);
        let item = Item::new("clip".into(), String::new(), "/videos/clip.mkv".into(), Kind::Video);
        app.queue = vec![item.clone()];
        app.start_item(Some(0), item, false);
        let _ = app.do_action(Action::ClearQueue);
        assert!(app.mpris_state().has_media);
        // something added afterwards does not take over from what is on
        app.queue.push(Item::new("next".into(), String::new(), "/videos/next.mkv".into(), Kind::Video));
        while commands.try_recv().is_ok() {}
        let _ = app.mpris_cmd(mpris::Cmd::Pause);
        let sent: Vec<_> = std::iter::from_fn(|| commands.try_recv().ok()).collect();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].0[0], json!("cycle"));
        assert_eq!(app.playing.as_ref().map(|i| i.target.as_str()), Some("/videos/clip.mkv"));
    }

    #[test]
    fn file_addresses_are_decoded() {
        assert_eq!(open_target("file:///home/a/My%20Song.mp3"), "/home/a/My Song.mp3");
        assert_eq!(open_target("file://localhost/home/a/b.mp3"), "/home/a/b.mp3");
        assert_eq!(open_target("/home/a/100%.mp3"), "/home/a/100%.mp3");
        assert_eq!(open_target("https://example.org/a%20b"), "https://example.org/a%20b");
        // a stray or cut-off escape is left alone
        assert_eq!(percent_decode("a%2"), "a%2");
        assert_eq!(percent_decode("a%zzb"), "a%zzb");
        assert_eq!(percent_decode("%C3%A9"), "\u{e9}");
    }

    #[test]
    fn only_a_leading_tilde_is_the_home_folder() {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/root"));
        assert_eq!(expand_tilde("~/Music"), home.join("Music"));
        assert_eq!(expand_tilde("/music/~backup/a.mp3"), PathBuf::from("/music/~backup/a.mp3"));
        assert_eq!(expand_tilde("~other/a.mp3"), PathBuf::from("~other/a.mp3"));
    }

    #[test]
    fn exported_targets_are_absolute() {
        // a path that is absolute on this platform (`/a/...` is not, on Windows)
        let abs = std::env::temp_dir().join("a").join("b.mp3").to_string_lossy().into_owned();
        assert_eq!(absolute_target(&abs), abs);
        assert_eq!(absolute_target("http://x.example/s"), "http://x.example/s");
        let rel = absolute_target("b.mp3");
        assert!(Path::new(&rel).is_absolute() && rel.ends_with("b.mp3"));
    }

    #[test]
    fn network_items_are_marked() {
        assert!(Item::new("a".into(), String::new(), "https://x.example/s".into(), Kind::Audio).stream);
        assert!(!Item::new("a".into(), String::new(), "/home/a/b.mp3".into(), Kind::Audio).stream);
    }

    fn queued(app: &mut App, names: &[&str], index: Option<usize>) {
        app.queue = names.iter().map(|n| Item::new(n.to_string(), String::new(), format!("/music/{n}"), Kind::Audio)).collect();
        app.index = index;
        app.playing = index.map(|i| app.queue[i].clone());
    }

    fn gone(names: &[&str]) -> std::collections::HashSet<String> {
        names.iter().map(|n| format!("/music/{n}")).collect()
    }

    #[test]
    fn trashing_the_playing_song_keeps_the_next_one_in_line() {
        let mut app = app(Vec::new());
        queued(&mut app, &["a", "b", "c"], Some(0));
        app.drop_from_queue(&gone(&["a"]));
        assert_eq!(app.index, None);
        assert_eq!(app.detached, Some(0));
        assert_eq!(app.queue.len(), 2);
        assert_eq!(app.queue[0].target, "/music/b");
    }

    #[test]
    fn queue_positions_follow_the_occurrence_not_the_first_match() {
        let mut app = app(Vec::new());
        // a second copy of the song that plays is the one that must be followed
        queued(&mut app, &["a", "x", "b", "x", "c"], Some(3));
        app.drop_from_queue(&gone(&["a"]));
        assert_eq!(app.index, Some(2));
        assert_eq!(app.queue[2].target, "/music/x");
        assert_eq!(app.queue[2].title, "x");
    }

    #[test]
    fn a_pending_preload_is_dropped_when_files_are_trashed() {
        let mut app = app(Vec::new());
        queued(&mut app, &["a", "b", "c"], Some(0));
        app.preloaded = Some((1, "/music/b".into()));
        app.drop_from_queue(&gone(&["c"]));
        assert!(app.preloaded.is_none());
    }

    #[test]
    fn play_next_after_a_trashed_song_goes_before_what_follows_it() {
        let mut app = app(Vec::new());
        queued(&mut app, &["a", "b", "c", "d"], Some(1));
        app.drop_from_queue(&gone(&["b"]));
        assert_eq!(app.detached, Some(1));
        app.queue_items(vec![Item::new("x".into(), String::new(), "/music/x".into(), Kind::Audio)], true);
        let names: Vec<&str> = app.queue.iter().map(|i| i.title.as_str()).collect();
        assert_eq!(names, ["a", "x", "c", "d"]);
        assert_eq!(app.detached, Some(1));
    }
}
