// SPDX-License-Identifier: GPL-3.0-only
//! The Settings pages, and what changing a setting does to what is playing.

use super::*;
use crate::{advanced, keys, settings};

/// A resume place is written again once playback has moved this far.
const SAVE_EVERY: f64 = 10.0;
/// Touchpads report the wheel in points; this many make one step.
const WHEEL_POINTS: f32 = 40.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum SettingsPage {
    #[default]
    Playback,
    Audio,
    Video,
    Subtitles,
    Library,
    Formats,
    Network,
    Keys,
    Advanced,
}

const PAGES: [(SettingsPage, &str); 9] = [
    (SettingsPage::Playback, "Playback"),
    (SettingsPage::Audio, "Audio"),
    (SettingsPage::Video, "Video"),
    (SettingsPage::Subtitles, "Subtitles"),
    (SettingsPage::Library, "Library"),
    (SettingsPage::Formats, "File types"),
    (SettingsPage::Network, "Network"),
    (SettingsPage::Keys, "Keyboard and mouse"),
    (SettingsPage::Advanced, "Advanced"),
];

/// A setting that steps through a fixed list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Choice {
    ReplayGain,
    Speed,
    Channels,
    Aspect,
    Encoding,
    Cache,
    ShotFormat,
    DoubleClick,
    Wheel,
    Scaling,
}

/// An on or off setting that does not need the library read again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Flag {
    Resume,
    Normalise,
    SystemFont,
    SubAutoload,
    Equaliser,
    Gapless,
}

#[derive(Debug, Clone)]
pub(super) enum Msg {
    Page(SettingsPage),
    Pick(Choice, usize),
    Flip(Flag),
    /// A picture colour, and down (-1), up (1) or the usual value (0).
    Colour(usize, i8),
    /// A band of the equaliser dragged to a gain in decibels.
    BandTo(usize, i8),
    /// Every band back to flat.
    FlatBands,
    /// A ready-made equaliser setting, by its place in `settings::EQ_PRESETS`.
    Preset(usize),
    /// The virtualizer dragged to a strength in percent.
    VirtualizerTo(u8),
    /// The bass booster dragged to a gain in decibels.
    BassBoostTo(u8),
    SubSize(i8),
    SubPos(i8),
    UserAgent(String),
    Line(String),
    AddLine,
    RemoveLine(usize),
    ImportConf,
    /// Windows: opens the system's graphics settings.
    #[cfg(windows)]
    GraphicsSettings,
    UsualShotFolder,
    ChangeKey(&'static str),
    ResetKey(&'static str),
    /// A key without modifiers, by its stored name.
    Key(String),
    Wheel(f32),
    DoubleClick,
    /// Every audio and video type ticked, or none.
    FormatsAll(bool),
    /// One audio or video type ticked or unticked, by its name.
    Format(String, bool),
    /// Write the ticked types as the defaults.
    FormatsApply,
    /// How writing them went.
    /// Apply finished; `true` when the applied selection held no type.
    FormatsApplied(bool, Result<(), String>),
}

/// What the Settings pages and the resume positions need to remember.
#[derive(Default)]
pub(super) struct State {
    pub page: SettingsPage,
    pub adv_line: String,
    /// The shortcut waiting for its new key.
    pub capturing: Option<&'static str>,
    /// The screenshot the engine is writing.
    pub shot_path: Option<PathBuf>,
    pub positions: positions::Positions,
    pub position_saved: f64,
    pub wheel: f32,
    /// Every audio and video type the system knows, for the File types page.
    pub formats: Vec<crate::formats::Format>,
    /// What the last Apply did, or that it is waiting for the password.
    pub formats_status: Option<String>,
    /// An Apply is waiting for the password or for the write to finish.
    pub applying: bool,
}

impl State {
    pub fn load() -> Self {
        Self { positions: positions::Positions::load(&positions_path()), formats: crate::formats::formats(), ..Self::default() }
    }
}

fn positions_path() -> PathBuf {
    engine::config_dir().join("positions.json")
}

/// The value after `name`, going round.
fn next_of(list: &[(&str, &str)], name: &str) -> String {
    list[(settings::index_of(list, name) + 1) % list.len()].0.to_string()
}

/// A small dim heading between groups of settings.
/// The system's page for choosing which graphics card a program gets.
#[cfg(windows)]
fn open_graphics_settings() {
    open_system_page("ms-settings:display-advancedgraphics");
}

/// Opens a page of the system's Settings. False when it could not be opened.
#[cfg(windows)]
fn open_system_page(address: &str) -> bool {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let (verb, page) = (wide("open"), wide(address));
    // SAFETY: both strings are NUL-terminated and live across the call.
    let done = unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), page.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
    // by this call's own rule, a result above 32 is success
    done as isize > 32
}

/// What File types says it does. Linux sets the defaults itself.
#[cfg(not(windows))]
const FORMATS_NOTE: &str = "Tick the file types Leapy should open by default. Apply makes them the defaults for every desktop, and asks for an administrator password only to write the shared defaults file.";
/// Here the system keeps the choice of default for the person, so Apply can only lead there.
#[cfg(windows)]
const FORMATS_NOTE: &str = "Tick the file types Leapy should offer to open, then press Apply. Settings opens on Leapy's page: click each type there and choose Leapy. The system doesn't let a program make that choice for you.";

#[cfg(not(windows))]
const FORMATS_APPLYING: &str = "Asking for the administrator password…";
#[cfg(windows)]
const FORMATS_APPLYING: &str = "Adding the ticked types…";

/// What to say once Apply has written the ticked types.
#[cfg(not(windows))]
fn formats_applied(_none_ticked: bool) -> String {
    "Saved. The file types you ticked now open in Leapy.".into()
}

/// Opens Leapy's own page under Default apps, where the person makes the choice.
#[cfg(windows)]
fn formats_applied(none_ticked: bool) -> String {
    if none_ticked {
        return "Removed. Leapy no longer offers to open any file type.".into();
    }
    let page = format!("ms-settings:defaultapps?registeredAppUser={}", crate::file_types_windows::REGISTERED_NAME);
    if open_system_page(&page) {
        "Not finished yet: in the Settings window, click each file type and choose Leapy.".into()
    } else {
        "Settings did not open. Open Settings > Apps > Default apps > Leapy and choose Leapy for each file type.".into()
    }
}

fn heading<'a>(label: &'static str) -> Element<'a, Message> {
    container(crate::palette::caption(label).size(13).font(cosmic::font::semibold())).padding([8, 0, 0, 0]).into()
}

fn note<'a>(label: impl Into<std::borrow::Cow<'a, str>> + 'a) -> Element<'a, Message> {
    container(crate::palette::caption(label)).padding([0, 14]).into()
}

/// One setting: a card with its name on the left and its control on the right.
fn setting<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content).width(Length::Fill).padding([12, 14]).class(crate::palette::card()).into()
}

fn toggle<'a>(label: &'static str, on: bool, msg: Message) -> Element<'a, Message> {
    // The label is set like the other setting names, so every row shares one text size.
    setting(
        row::with_capacity(2)
            .spacing(16)
            .align_y(Alignment::Center)
            .push(crate::palette::strong(label).width(Length::Fill))
            .push(widget::toggler(on).on_toggle(move |_| msg.clone())),
    )
}

fn choice<'a>(label: &'static str, value: &str, which: Choice) -> Element<'a, Message> {
    // A drop-down list: the value shows, and the list opens when it is pressed.
    let items = choice_items(which);
    let at = items.iter().position(|item| item == value);
    setting(
        row::with_capacity(2)
            .spacing(16)
            .align_y(Alignment::Center)
            .push(crate::palette::strong(label).width(Length::Fill))
            .push(widget::dropdown(items, at, move |i| Message::Pref(Msg::Pick(which, i))).width(Length::Fixed(200.0))),
    )
}

/// The labels a choice offers, in the order `choose` takes them.
fn choice_items(which: Choice) -> Vec<String> {
    match which {
        Choice::ReplayGain => names(&settings::REPLAYGAIN),
        Choice::Speed => settings::SPEEDS.iter().map(|&v| video::speed_label(f64::from(v) / 100.0)).collect(),
        Choice::Channels => names(&settings::CHANNELS),
        Choice::Aspect => names(&video::ASPECTS),
        Choice::Encoding => names(&video::ENCODINGS),
        Choice::Cache => names(&settings::CACHES),
        Choice::ShotFormat => names(&settings::SHOT_FORMATS),
        Choice::DoubleClick => settings::DOUBLE_CLICKS.iter().map(|s| s.to_string()).collect(),
        Choice::Wheel => settings::WHEELS.iter().map(|s| s.to_string()).collect(),
        Choice::Scaling => video::SCALINGS.iter().map(|s| s.0.to_string()).collect(),
    }
}

/// The names of a table of (name, value) pairs.
fn names(list: &[(&str, &str)]) -> Vec<String> {
    list.iter().map(|(name, _)| name.to_string()).collect()
}

/// The name at `i` in a table of (name, value) pairs.
fn name_at(list: &[(&str, &str)], i: usize) -> Option<String> {
    list.get(i).map(|(name, _)| name.to_string())
}
/// A value with buttons to lower it, raise it and put it back.
fn step_row<'a>(label: &'static str, value: String, msg: impl Fn(i8) -> Msg) -> Element<'a, Message> {
    let lower = label.to_lowercase();
    let small = |t: &'static str| crate::palette::plain(t).padding([4, 10]).class(crate::palette::btn(false));
    setting(
        row::with_capacity(5)
            .spacing(8)
            .align_y(Alignment::Center)
            .push(crate::palette::strong(label).width(Length::Fill))
            .push(text::body(value))
            .push(small("−").name(format!("Lower {lower}")).on_press(Message::Pref(msg(-1))))
            .push(small("+").name(format!("Raise {lower}")).on_press(Message::Pref(msg(1))))
            .push(small("Reset").name(format!("Reset {lower}")).on_press(Message::Pref(msg(0)))),
    )
}

/// The ready-made equaliser settings, with "Custom" while the bands match none.
fn preset_row<'a>(gains: &[i8; 10]) -> Element<'a, Message> {
    let mut labels: Vec<String> = settings::EQ_PRESETS.iter().map(|(name, _)| (*name).to_string()).collect();
    let at = settings::eq_preset(gains).unwrap_or_else(|| {
        labels.push("Custom".into());
        labels.len() - 1
    });
    let list = widget::dropdown(labels, Some(at), |i| Message::Pref(Msg::Preset(i))).width(Length::Fixed(200.0));
    setting(lapin_ux_ui::a11y::group(
        "Preset",
        row::with_capacity(2).spacing(16).align_y(Alignment::Center).push(crate::palette::strong("Preset").width(Length::Fill)).push(list),
    ))
}

/// An effect's strength: its name and value above a slider from off to `limit`.
fn effect_slider<'a>(label: &'static str, value: String, at: u8, limit: u8, step: u8, msg: fn(u8) -> Msg) -> Element<'a, Message> {
    let slider = widget::slider(0.0..=f32::from(limit), f32::from(at.min(limit)), move |v| Message::Pref(msg(v.round().clamp(0.0, f32::from(limit)) as u8)))
        .step(f32::from(step))
        .name(label)
        .class(lapin_ux_ui::slider())
        .width(Length::Fill);
    setting(
        column::with_capacity(2)
            .spacing(8)
            .push(row::with_capacity(2).align_y(Alignment::Center).push(crate::palette::strong(label).width(Length::Fill)).push(text::body(value)))
            .push(slider),
    )
}

/// One equaliser band: its gain value, a vertical slider and its frequency name.
fn band<'a>(index: usize, name: &'static str, gain: i8) -> Element<'a, Message> {
    let gain = gain.clamp(-settings::EQ_LIMIT, settings::EQ_LIMIT);
    let slider = widget::vertical_slider(
        -f32::from(settings::EQ_LIMIT)..=f32::from(settings::EQ_LIMIT),
        f32::from(gain),
        move |value| Message::Pref(Msg::BandTo(index, settings::eq_gain(value))),
    )
    .step(f32::from(settings::EQ_STEP))
    .height(Length::Fixed(150.0))
    .class(lapin_ux_ui::slider());
    column::with_capacity(3)
        .spacing(6)
        .align_x(Alignment::Center)
        .width(Length::Fill)
        .push(text::caption(format!("{gain:+} dB")))
        .push(lapin_ux_ui::a11y::group(format!("{name} gain"), container(slider).height(Length::Fixed(150.0)).align_x(Alignment::Center)))
        .push(text::caption(name))
        .into()
}

impl App {
    /// Changes a setting, saves it and gives the engines what is different.
    fn change_settings(&mut self, change: impl FnOnce(&mut settings::Settings)) {
        let font = cosmic::config::interface_font().family;
        let before = self.settings.engine_options(&font);
        change(&mut self.settings);
        self.save_settings();
        let changed: Vec<(&str, String)> = self.settings.engine_options(&font).into_iter().filter(|pair| !before.contains(pair)).collect();
        for eng in [&self.engine, &self.video].into_iter().flatten() {
            for (name, value) in &changed {
                eng.set(name, json!(value));
            }
        }
        // what the video menus show follows the setting
        for (name, _) in &changed {
            match *name {
                "video-aspect-override" => self.aspect = settings::index_of(&video::ASPECTS, &self.settings.aspect),
                "sub-codepage" => {
                    self.encoding = settings::index_of(&video::ENCODINGS, &self.settings.encoding);
                    if let Some(e) = &self.video {
                        e.command(vec![json!("sub-reload")]);
                    }
                }
                "sub-scale" => self.tune[2] = self.settings.subtitle_scale(),
                "sub-pos" => self.tune[3] = self.settings.subtitle_position(),
                _ => {}
            }
        }
    }

    /// Gives a new engine everything from the settings.
    pub(super) fn prepare_engine(&self, eng: &engine::Engine) {
        let font = cosmic::config::interface_font().family;
        for (name, value) in self.settings.engine_options(&font) {
            eng.set(name, json!(value));
        }
        for (i, (name, value)) in advanced::options(&self.settings.advanced).into_iter().take(1000).enumerate() {
            eng.set_option(&name, &value, engine::OPTION_ID + i as u64);
        }
        eng.set("speed", json!(self.settings.speed()));
    }

    /// The speed a new file starts at. A station is always heard as sent.
    pub(super) fn start_speed(&self) {
        let stream = self.playing.as_ref().is_some_and(|i| i.stream);
        if let Some(e) = self.active() {
            e.set("speed", json!(if stream { 1.0 } else { self.settings.speed() }));
        }
    }

    /// The value a subtitle or sound adjustment starts from.
    pub(super) fn tune_default(&self, tune: video::Tune) -> f64 {
        match tune {
            video::Tune::SubScale => self.settings.subtitle_scale(),
            video::Tune::SubPos => self.settings.subtitle_position(),
            t => t.default_value(),
        }
    }

    pub(super) fn engine_refused(&mut self, id: u64, why: &str) {
        if id == engine::SHOT_ID {
            self.prefs.shot_path = None;
            self.notice = Some(format!("The screenshot could not be saved ({why})."));
            return;
        }
        let options = advanced::options(&self.settings.advanced);
        if let Some((name, _)) = id.checked_sub(engine::OPTION_ID).and_then(|i| options.get(i as usize)) {
            self.notice = Some(format!("The engine did not take the option \"{name}\" ({why})."));
        }
    }

    pub(super) fn shot_saved(&mut self) {
        if let Some(path) = self.prefs.shot_path.take() {
            self.notice = Some(format!("Screenshot saved as {}", path.display()));
        }
    }

    pub(super) fn take_screenshot(&mut self) {
        // also when the picture is in the engine's own window
        if !(self.video_on || self.now.has_video) {
            return;
        }
        let Some(eng) = self.active() else { return };
        let Some(dir) = self.settings.screenshot_dir() else {
            self.notice = Some("There is no folder for screenshots. Choose one in Settings.".into());
            return;
        };
        if let Err(e) = std::fs::create_dir_all(&dir) {
            self.notice = Some(format!("The screenshot folder could not be made ({e})."));
            return;
        }
        let title = self.playing.as_ref().map_or("Screenshot", |i| i.title.as_str());
        let path = self.settings.screenshot_file(&dir, title, self.now.pos);
        eng.screenshot(&path.to_string_lossy());
        self.prefs.shot_path = Some(path);
    }

    /// Takes note of where the playing file is, so it can continue from there.
    pub(super) fn note_position(&mut self) {
        if !self.settings.resume || self.awaiting_start || self.waiting.is_some() {
            return;
        }
        let Some(item) = self.playing.as_ref().filter(|i| !i.stream) else { return };
        self.prefs.position_saved = self.now.pos;
        if self.prefs.positions.note(&item.target, self.now.pos, self.now.dur)
            && let Err(e) = self.prefs.positions.save(&positions_path())
        {
            tracing::warn!("the resume positions were not saved: {e}");
        }
    }

    /// Called as the time moves on.
    pub(super) fn note_progress(&mut self) {
        if (self.now.pos - self.prefs.position_saved).abs() >= SAVE_EVERY {
            self.note_position();
        }
    }

    /// Moves a file that was just opened to where it was stopped.
    pub(super) fn continue_where_left(&mut self) {
        if !self.settings.resume {
            return;
        }
        let Some(item) = self.playing.as_ref().filter(|i| !i.stream) else { return };
        if let Some(at) = self.prefs.positions.get(&item.target)
            && let Some(e) = self.active()
        {
            e.seek_to(at);
            self.now.pos = at;
            self.prefs.position_saved = at;
        }
    }

    /// False when the positions file is still there.
    pub(super) fn forget_positions(&mut self) -> bool {
        self.prefs.positions.clear();
        match std::fs::remove_file(positions_path()) {
            Ok(()) => true,
            Err(e) => e.kind() == std::io::ErrorKind::NotFound,
        }
    }

    pub(super) fn picked_shot_folder(&mut self, folder: String) {
        self.change_settings(|s| s.shot_folder = folder);
    }

    /// True when a shortcut was waiting for a key and no longer is.
    pub(super) fn cancel_capture(&mut self) -> bool {
        self.prefs.capturing.take().is_some()
    }

    /// True while the video picture is what the window shows.
    fn picture_shown(&self) -> bool {
        self.video_on && (self.fullscreen || (self.pages.is_empty() && self.section == Section::Videos))
    }

    fn shortcut(&mut self, name: &str) -> Task<Message> {
        let action = match keys::action_for(&self.settings.keys, name) {
            Some("play_pause") => Action::PlayPause,
            Some("back") => Action::Back10,
            Some("forward") => Action::Fwd10,
            Some("volume_up") => Action::VolUp,
            Some("volume_down") => Action::VolDown,
            Some("mute") => Action::Mute,
            Some("fullscreen") => Action::Fullscreen,
            Some("next") => Action::Next,
            Some("previous") => Action::Prev,
            Some("screenshot") => Action::Screenshot,
            Some("faster") => Action::Faster,
            Some("slower") => Action::Slower,
            Some("normal_speed") => Action::NormalSpeed,
            Some("subtitles") => Action::NextSubtitles,
            _ => return Task::none(),
        };
        self.do_action(action)
    }

    /// Sets a choice to the option at `i`, as the drop-down list chose it.
    fn choose(&mut self, which: Choice, i: usize) {
        match which {
            Choice::ReplayGain => {
                if let Some(name) = name_at(&settings::REPLAYGAIN, i) {
                    self.change_settings(|s| s.replaygain = name);
                }
            }
            Choice::Speed => {
                if let Some(&percent) = settings::SPEEDS.get(i) {
                    self.change_settings(|s| s.speed_percent = percent);
                    self.start_speed();
                }
            }
            Choice::Channels => {
                if let Some(name) = name_at(&settings::CHANNELS, i) {
                    self.change_settings(|s| s.channels = name);
                }
            }
            Choice::Aspect => {
                if let Some(name) = name_at(&video::ASPECTS, i) {
                    self.change_settings(|s| s.aspect = name);
                }
            }
            Choice::Encoding => {
                if let Some(name) = name_at(&video::ENCODINGS, i) {
                    self.change_settings(|s| s.encoding = name);
                }
            }
            Choice::Cache => {
                if let Some(name) = name_at(&settings::CACHES, i) {
                    self.change_settings(|s| s.cache = name);
                }
            }
            Choice::ShotFormat => {
                if let Some(name) = name_at(&settings::SHOT_FORMATS, i) {
                    self.change_settings(|s| s.shot_format = name);
                }
            }
            Choice::DoubleClick => {
                if let Some(name) = settings::DOUBLE_CLICKS.get(i) {
                    self.change_settings(|s| s.double_click = name.to_string());
                }
            }
            Choice::Wheel => {
                if let Some(name) = settings::WHEELS.get(i) {
                    self.change_settings(|s| s.wheel = name.to_string());
                }
            }
            Choice::Scaling => {
                if let Some(name) = video::SCALINGS.get(i).map(|s| s.0.to_string()) {
                    self.change_settings(|s| s.scaling = name);
                    self.apply_picture_settings();
                }
            }
        }
    }
    /// Saves the Advanced page's lines and sends the engines the new ones.
    fn set_advanced(&mut self, list: Vec<String>) {
        let before = advanced::options(&self.settings.advanced);
        self.settings.advanced = list;
        self.save_settings();
        for (i, pair) in advanced::options(&self.settings.advanced).into_iter().take(1000).enumerate() {
            if before.contains(&pair) {
                continue;
            }
            for eng in [&self.engine, &self.video].into_iter().flatten() {
                eng.set_option(&pair.0, &pair.1, engine::OPTION_ID + i as u64);
            }
        }
    }

    /// Copies the options of the person's `mpv.conf`. The file is only read.
    fn import_conf(&mut self) {
        let Some(path) = advanced::user_conf_path() else {
            self.notice = Some("No mpv settings file was found.".into());
            return;
        };
        match std::fs::read_to_string(&path) {
            Ok(content) => {
                let mut list = self.settings.advanced.clone();
                let mut copied = 0;
                for line in advanced::from_mpv_conf(&content) {
                    if advanced::add(&mut list, &line).is_ok() {
                        copied += 1;
                    }
                }
                // set first, so a failure to save is what stays on screen
                self.notice = Some(format!("{copied} options were copied from {}. The file itself is not changed.", path.display()));
                self.set_advanced(list);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                self.notice = Some(format!("There is no mpv settings file at {}.", path.display()));
            }
            Err(e) => self.notice = Some(format!("{} could not be read ({e}).", path.display())),
        }
    }

    pub(super) fn pref(&mut self, msg: Msg) -> Task<Message> {
        match msg {
            Msg::Page(page) => {
                self.prefs.page = page;
                self.prefs.capturing = None;
            }
            Msg::Pick(which, i) => self.choose(which, i),
            Msg::Flip(flag) => {
                if flag == Flag::Gapless {
                    // a song handed over ahead of time would still follow without a gap
                    self.forget_preload();
                }
                self.change_settings(|s| {
                    let value = match flag {
                        Flag::Resume => &mut s.resume,
                        Flag::Normalise => &mut s.normalise,
                        Flag::SystemFont => &mut s.sub_system_font,
                        Flag::SubAutoload => &mut s.sub_autoload,
                        Flag::Equaliser => &mut s.equaliser,
                        Flag::Gapless => &mut s.gapless,
                    };
                    *value = !*value;
                });
            }
            Msg::BandTo(i, gain) => self.change_settings(|s| {
                // the bands are dimmed while the equaliser is off, so their sliders do nothing then
                if let (true, Some(band)) = (s.equaliser, s.eq_gains.get_mut(i)) {
                    *band = gain.clamp(-settings::EQ_LIMIT, settings::EQ_LIMIT);
                }
            }),
            Msg::FlatBands => self.change_settings(|s| s.eq_gains = [0; 10]),
            Msg::Preset(i) => {
                if let Some(&(_, gains)) = settings::EQ_PRESETS.get(i) {
                    self.change_settings(|s| {
                        s.eq_gains = gains;
                        s.equaliser = true;
                    });
                }
            }
            Msg::VirtualizerTo(value) => self.change_settings(|s| s.virtualizer = value.min(settings::VIRTUALIZER_LIMIT)),
            Msg::BassBoostTo(value) => self.change_settings(|s| s.bass_boost = value.min(settings::BASS_LIMIT)),
            Msg::Colour(i, dir) => {
                self.change_settings(|s| {
                    if let Some(value) = s.colours.get_mut(i) {
                        *value = video::colour_step(*value, dir);
                    }
                });
                self.colours = self.settings.picture_colours();
                self.apply_filter();
            }
            Msg::SubSize(dir) => self.change_settings(|s| {
                s.sub_scale = if dir == 0 { 100 } else { (i32::from(s.sub_scale) + 10 * i32::from(dir)).clamp(30, 300) as u16 };
            }),
            Msg::SubPos(dir) => self.change_settings(|s| {
                s.sub_pos = if dir == 0 { 100 } else { (i32::from(s.sub_pos) + 5 * i32::from(dir)).clamp(0, 100) as u16 };
            }),
            Msg::UserAgent(value) => self.change_settings(|s| s.user_agent = value),
            Msg::Line(line) => self.prefs.adv_line = line,
            Msg::AddLine => {
                let mut list = self.settings.advanced.clone();
                match advanced::add(&mut list, &self.prefs.adv_line) {
                    Ok(()) => {
                        self.prefs.adv_line.clear();
                        self.notice = None;
                        self.set_advanced(list);
                    }
                    Err(why) => self.notice = Some(why),
                }
            }
            Msg::RemoveLine(i) => {
                let mut list = self.settings.advanced.clone();
                if i < list.len() {
                    list.remove(i);
                    self.set_advanced(list);
                }
            }
            Msg::ImportConf => self.import_conf(),
            #[cfg(windows)]
            Msg::GraphicsSettings => open_graphics_settings(),
            Msg::UsualShotFolder => self.change_settings(|s| s.shot_folder.clear()),
            Msg::ChangeKey(id) => self.prefs.capturing = Some(id),
            Msg::ResetKey(id) => {
                self.prefs.capturing = None;
                self.change_settings(|s| keys::reset(&mut s.keys, id));
            }
            Msg::Key(name) => {
                if let Some(id) = self.prefs.capturing.take()
                    && self.section == Section::Settings
                {
                    self.change_settings(|s| keys::assign(&mut s.keys, id, &name));
                } else if self.picture_shown() {
                    self.last_activity = std::time::Instant::now();
                    return self.shortcut(&name);
                }
            }
            Msg::Wheel(delta) => {
                if !delta.is_finite() {
                    return Task::none();
                }
                self.last_activity = std::time::Instant::now();
                self.prefs.wheel += delta;
                if self.prefs.wheel.abs() < 1.0 {
                    return Task::none();
                }
                let up = self.prefs.wheel > 0.0;
                self.prefs.wheel = 0.0;
                if self.settings.wheel == settings::WHEELS[0] {
                    return self.do_action(if up { Action::VolUp } else { Action::VolDown });
                }
                if self.settings.wheel == settings::WHEELS[1] {
                    return self.do_action(if up { Action::Fwd10 } else { Action::Back10 });
                }
            }
            Msg::FormatsAll(on) => {
                let chosen: Vec<String> = if on { self.prefs.formats.iter().map(|f| f.mime.clone()).collect() } else { Vec::new() };
                self.change_settings(|s| s.file_types = chosen);
            }
            Msg::Format(mime, on) => self.change_settings(|s| crate::formats::set(&mut s.file_types, &mime, on)),
            Msg::FormatsApply => {
                // one write at a time, so two Applies cannot race for the file
                if self.prefs.applying {
                    return Task::none();
                }
                self.prefs.applying = true;
                let chosen = self.settings.file_types.clone();
                let none = chosen.is_empty();
                self.prefs.formats_status = Some(FORMATS_APPLYING.into());
                return Task::future(async move {
                    let result = tokio::task::spawn_blocking(move || crate::formats::apply(&chosen)).await.unwrap_or_else(|e| Err(e.to_string()));
                    cosmic::Action::App(Message::Pref(Msg::FormatsApplied(none, result)))
                });
            }
            Msg::FormatsApplied(none, result) => {
                self.prefs.applying = false;
                // the message speaks of what was applied, not of a later change to the ticks
                self.prefs.formats_status = Some(match result {
                    Ok(()) => formats_applied(none),
                    Err(why) => why,
                });
            }
            Msg::DoubleClick => {
                if self.settings.double_click == settings::DOUBLE_CLICKS[1] {
                    return self.do_action(Action::PlayPause);
                }
                if self.settings.double_click != settings::DOUBLE_CLICKS[2] {
                    return self.do_action(Action::Fullscreen);
                }
            }
        }
        Task::none()
    }

    /// One wheel movement over the picture, in steps.
    pub(super) fn wheel_message(delta: cosmic::iced::mouse::ScrollDelta) -> Message {
        use cosmic::iced::mouse::ScrollDelta;
        Message::Pref(Msg::Wheel(match delta {
            ScrollDelta::Lines { y, .. } => y,
            ScrollDelta::Pixels { y, .. } => y / WHEEL_POINTS,
        }))
    }

    pub(super) fn settings_page(&self) -> Element<'_, Message> {
        let page = self.prefs.page;
        let mut cats = column::with_capacity(PAGES.len()).spacing(2);
        for (p, name) in PAGES {
            cats = cats.push(
                button::custom(text::body(name))
                    .width(Length::Fill)
                    .padding([6, 12])
                    .class(crate::palette::category(p == page))
                    .on_press(Message::Pref(Msg::Page(p))),
            );
        }
        let mut col = column::with_capacity(24).spacing(10).push(crate::palette::h1("Settings"));
        let mut body = column::with_capacity(24).spacing(8);
        for part in match page {
            SettingsPage::Playback => self.playback_settings(),
            SettingsPage::Audio => self.audio_settings(),
            SettingsPage::Video => self.video_settings(),
            SettingsPage::Subtitles => self.subtitle_settings(),
            SettingsPage::Library => self.library_settings(),
            SettingsPage::Formats => self.formats_settings(),
            SettingsPage::Network => self.network_settings(),
            SettingsPage::Keys => self.key_settings(),
            SettingsPage::Advanced => self.advanced_settings(),
        } {
            body = body.push(part);
        }
        // Categories on the left, the chosen page beside them, as in the prototype.
        let split = row::with_capacity(2)
            .spacing(16)
            .align_y(Alignment::Start)
            .push(container(lapin_ux_ui::a11y::group("Settings categories", cats)).width(Length::Fixed(170.0)))
            .push(container(body).width(Length::Fill).max_width(640));
        col = col.push(split);
        scrollable(container(lapin_ux_ui::a11y::group("Settings", col.padding(16))).max_width(826)).height(Length::Fill).into()
    }

    fn playback_settings(&self) -> Vec<Element<'_, Message>> {
        let s = &self.settings;
        vec![
            toggle("Continue long videos and recordings where you stopped", s.resume, Message::Pref(Msg::Flip(Flag::Resume))),
            note("Videos and recordings of ten minutes or more continue where you stopped."),
            choice("Speed new files start at", &video::speed_label(s.speed()), Choice::Speed),
            choice("Volume matching (ReplayGain)", settings::REPLAYGAIN[settings::index_of(&settings::REPLAYGAIN, &s.replaygain)].0, Choice::ReplayGain),
            heading("History"),
            crate::palette::plain("Clear what I have played").on_press(Message::ResetPlays).into(),
            note("This also forgets where videos were stopped."),
        ]
    }

    fn audio_settings(&self) -> Vec<Element<'_, Message>> {
        let s = &self.settings;
        let mut out = vec![heading("Sound output")];
        if self.devices.is_empty() {
            out.push(note("No sound outputs found"));
        } else {
            let labels: Vec<String> = self.devices.iter().map(|(_, desc)| desc.clone()).collect();
            let names: Vec<String> = self.devices.iter().map(|(name, _)| name.clone()).collect();
            let at = names.iter().position(|n| *n == self.device);
            let list = widget::dropdown(labels, at, move |i| Message::SetDevice(names[i].clone())).width(Length::Fill);
            out.push(setting(lapin_ux_ui::a11y::group("Sound output", list)));
        }
        out.push(choice("Speakers", settings::CHANNELS[settings::index_of(&settings::CHANNELS, &s.channels)].0, Choice::Channels));
        out.push(toggle("Make quiet and loud parts more even", s.normalise, Message::Pref(Msg::Flip(Flag::Normalise))));
        out.push(toggle("Play songs one after another without a gap", s.gapless, Message::Pref(Msg::Flip(Flag::Gapless))));
        out.push(heading("Equaliser"));
        out.push(toggle("Use the equaliser", s.equaliser, Message::Pref(Msg::Flip(Flag::Equaliser))));
        out.push(preset_row(&s.eq_gains));
        let bands = settings::EQ_BANDS.iter().enumerate().fold(row::with_capacity(settings::EQ_BANDS.len()).spacing(4), |bands, (i, (_, name))| {
            bands.push(band(i, name, s.eq_gains[i]))
        });
        out.push(lapin_ux_ui::a11y::group("Equaliser bands", container(bands).width(Length::Fill).padding([14, 10, 12, 10]).class(palette::card())).into());
        out.push(crate::palette::plain("Set every band flat").on_press(Message::Pref(Msg::FlatBands)).into());
        out.push(heading("Effects"));
        let wide = if s.virtualizer == 0 { "Off".to_string() } else { format!("{}%", s.virtualizer) };
        out.push(effect_slider("Virtualizer", wide, s.virtualizer, settings::VIRTUALIZER_LIMIT, settings::VIRTUALIZER_STEP, Msg::VirtualizerTo));
        let bass = if s.bass_boost == 0 { "Off".to_string() } else { format!("+{} dB", s.bass_boost) };
        out.push(effect_slider("Bass boost", bass, s.bass_boost, settings::BASS_LIMIT, settings::BASS_STEP, Msg::BassBoostTo));
        out.push(note("The virtualizer makes stereo sound wider, which suits headphones."));
        out
    }

    fn video_settings(&self) -> Vec<Element<'_, Message>> {
        let s = &self.settings;
        let mut out = vec![
            toggle("Use the graphics card to play video", s.gpu_video, Message::Toggle(Switch::GpuVideo)),
            toggle("Smooth interlaced video", s.deinterlace, Message::Toggle(Switch::Deinterlace)),
            choice("Video scaling", video::SCALINGS[video::scaling_index(&s.scaling)].0, Choice::Scaling),
            choice("Picture shape", video::ASPECTS[settings::index_of(&video::ASPECTS, &s.aspect)].0, Choice::Aspect),
            heading("Colour"),
        ];
        #[cfg(windows)]
        {
            let drawn = match &self.drawer {
                Some(card) if s.gpu_video => format!("Video is drawn by {card}."),
                _ => "Video is drawn by the processor.".to_string(),
            };
            out.insert(1, note(drawn));
            out.insert(2, crate::palette::plain("Choose the graphics card").on_press(Message::Pref(Msg::GraphicsSettings)).into());
            out.insert(3, note("Opens the system's graphics settings, where you can pick a card for Leapy. Restart Leapy afterwards."));
        }
        let colours = s.picture_colours();
        for (i, colour) in video::COLOURS.iter().enumerate() {
            out.push(step_row(colour.name(), video::colour_label(colours[i]), move |dir| Msg::Colour(i, dir)));
        }
        out.push(heading("Screenshots"));
        out.push(match s.screenshot_dir() {
            Some(dir) => note(dir.to_string_lossy().into_owned()),
            None => note("No folder chosen"),
        });
        let mut folder = row::with_capacity(2)
            .spacing(8)
            .push(crate::palette::plain("Choose folder").name("Choose the screenshot folder").on_press(Message::Do(Action::Pick(pick::Job::ShotFolder))));
        if !s.shot_folder.is_empty() {
            folder = folder.push(crate::palette::plain("Use Pictures/Screenshots").on_press(Message::Pref(Msg::UsualShotFolder)));
        }
        out.push(folder.into());
        out.push(choice("Picture type", settings::SHOT_FORMATS[settings::index_of(&settings::SHOT_FORMATS, &s.shot_format)].0, Choice::ShotFormat));
        out
    }

    fn subtitle_settings(&self) -> Vec<Element<'_, Message>> {
        let s = &self.settings;
        vec![
            toggle("Use the system font", s.sub_system_font, Message::Pref(Msg::Flip(Flag::SystemFont))),
            step_row("Size", format!("{:.0}%", s.subtitle_scale() * 100.0), Msg::SubSize),
            step_row("Height on screen", format!("{:.0}%", s.subtitle_position()), Msg::SubPos),
            choice("Text encoding", video::ENCODINGS[settings::index_of(&video::ENCODINGS, &s.encoding)].0, Choice::Encoding),
            toggle("Add subtitle files found next to a video", s.sub_autoload, Message::Pref(Msg::Flip(Flag::SubAutoload))),
        ]
    }

    fn library_settings(&self) -> Vec<Element<'_, Message>> {
        let s = &self.settings;
        let mut out = vec![heading("Where your music and videos are")];
        let roots: Vec<String> = if s.folders.is_empty() {
            s.roots().iter().map(|p| p.to_string_lossy().into_owned()).collect()
        } else {
            s.folders.clone()
        };
        for (i, folder) in roots.into_iter().enumerate() {
            let mut line = row::with_capacity(2).spacing(8).align_y(Alignment::Center).push(text::body(folder).width(Length::Fill));
            if !s.folders.is_empty() {
                line = line.push(crate::palette::plain("Remove").name(format!("Remove folder {}", i + 1)).on_press(Message::RemoveFolder(i)));
            }
            out.push(line.into());
        }
        out.push(
            row::with_capacity(2)
                .spacing(8)
                .push(crate::palette::plain("Add a folder").on_press(Message::Do(Action::Pick(pick::Job::LibraryFolder))))
                .push(crate::palette::plain("Look again").on_press(Message::Rescan))
                .into(),
        );
        out.push(heading("Titles and pictures"));
        out.push(toggle("Read titles, artists and albums from the files", s.use_tags, Message::Toggle(Switch::UseTags)));
        out.push(toggle("Show album pictures", s.show_covers, Message::Toggle(Switch::ShowCovers)));
        out
    }

    /// Every audio and video type as a switch, with select all and select none
    /// above them so nobody has to scroll past the lot to change a few.
    fn formats_settings(&self) -> Vec<Element<'_, Message>> {
        let chosen = &self.settings.file_types;
        let total = self.prefs.formats.len();
        let mut out = vec![heading("Opened by default")];
        out.push(note(format!(
            "{FORMATS_NOTE} {} of {total} ticked.",
            chosen.len()
        )));
        out.push(setting(
            row::with_capacity(3)
                .spacing(8)
                .align_y(Alignment::Center)
                .push(crate::palette::plain("Select all").name("Select all file types").on_press(Message::Pref(Msg::FormatsAll(true))))
                .push(crate::palette::plain("Select none").name("Select none file types").on_press(Message::Pref(Msg::FormatsAll(false))))
                .push(
                    container(
                        crate::palette::primary("Apply")
                            .name("Apply the ticked file types as the defaults")
                            .on_press_maybe((!self.prefs.applying).then_some(Message::Pref(Msg::FormatsApply))),
                    )
                    .width(Length::Fill)
                    .align_x(Alignment::End),
                ),
        ));
        if let Some(status) = &self.prefs.formats_status {
            out.push(note(status.clone()));
        }
        let switches = self.prefs.formats.iter().fold(column::with_capacity(total).spacing(6), |col, f| {
            let on = chosen.contains(&f.mime);
            let mime = f.mime.clone();
            col.push(setting(
                row::with_capacity(2)
                    .spacing(16)
                    .align_y(Alignment::Center)
                    .push(crate::palette::strong(f.label()).width(Length::Fill))
                    .push(widget::toggler(on).on_toggle(move |v| Message::Pref(Msg::Format(mime.clone(), v)))),
            ))
        });
        out.push(lapin_ux_ui::a11y::group("File types", switches));
        out
    }

    fn network_settings(&self) -> Vec<Element<'_, Message>> {
        let s = &self.settings;
        vec![
            choice("Read-ahead memory", settings::CACHES[settings::index_of(&settings::CACHES, &s.cache)].0, Choice::Cache),
            text_input::text_input("Name sent to servers (user agent)", s.user_agent.as_str())
                .on_input(|v| Message::Pref(Msg::UserAgent(v)))
                .width(Length::Fill)
                .into(),
            note("A cleared name takes full effect the next time Leapy starts."),
        ]
    }

    fn key_settings(&self) -> Vec<Element<'_, Message>> {
        let s = &self.settings;
        // show what is chosen, falling back to the first entry for anything unknown
        let shown = |list: &[&'static str], name: &str| list.iter().copied().find(|v| *v == name).unwrap_or(list[0]);
        let mut out = vec![
            choice("Double-click on the picture", shown(&settings::DOUBLE_CLICKS, &s.double_click), Choice::DoubleClick),
            choice("Mouse wheel on the picture", shown(&settings::WHEELS, &s.wheel), Choice::Wheel),
            heading("Keys while a video is shown"),
        ];
        for shortcut in &keys::SHORTCUTS {
            let key = if self.prefs.capturing == Some(shortcut.id) {
                "Press a key...".to_string()
            } else {
                keys::show(keys::key_for(&s.keys, shortcut.id))
            };
            out.push(
                row::with_capacity(4)
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(text::body(shortcut.label).width(Length::Fill))
                    .push(text::body(key))
                    .push(
                        crate::palette::plain("Change")
                            .name(format!("Change the key for {}", shortcut.label))
                            .on_press(Message::Pref(Msg::ChangeKey(shortcut.id))),
                    )
                    .push(
                        crate::palette::plain("Reset")
                            .name(format!("Reset the key for {}", shortcut.label))
                            .on_press(Message::Pref(Msg::ResetKey(shortcut.id))),
                    )
                    .into(),
            );
        }
        out.push(note("Escape always leaves full screen."));
        out
    }

    fn advanced_settings(&self) -> Vec<Element<'_, Message>> {
        let mut out = vec![note("Options for the playback engine, one per line as name=value. A wrong option can stop things from playing.")];
        for (i, line) in self.settings.advanced.iter().enumerate() {
            out.push(
                row::with_capacity(2)
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(text::body(line.as_str()).width(Length::Fill))
                    .push(crate::palette::plain("Remove").name(format!("Remove option {}", i + 1)).on_press(Message::Pref(Msg::RemoveLine(i))))
                    .into(),
            );
        }
        out.push(
            row::with_capacity(2)
                .spacing(8)
                .push(
                    text_input::text_input("name=value", self.prefs.adv_line.as_str())
                        .on_input(|v| Message::Pref(Msg::Line(v)))
                        .on_submit(|_| Message::Pref(Msg::AddLine))
                        .width(Length::Fill),
                )
                .push(crate::palette::plain("Add").name("Add the option").on_press(Message::Pref(Msg::AddLine)))
                .into(),
        );
        out.push(crate::palette::plain("Copy my mpv settings").on_press(Message::Pref(Msg::ImportConf)).into());
        out.push(note("Reads your mpv.conf and adds its options here. The file is not changed."));
        out.push(note("A removed option takes full effect the next time Leapy starts."));
        out
    }
}
