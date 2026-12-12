// SPDX-License-Identifier: GPL-3.0-only
//! File tags and cover art. Tags are read with `ffprobe` and covers made with
//! `ffmpeg` (both come with mpv's own dependencies), only on this computer and
//! only for files in the library. Results are cached in the player's folder, so
//! a second start reads nothing again unless a file changed.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

/// How long "this folder has no picture" is trusted before ffmpeg is asked again.
const NONE_KEPT: Duration = Duration::from_secs(24 * 3600);

use serde::{Deserialize, Serialize};

use crate::library::{Kind, Meta, Track};

const PROBE_SECONDS: u64 = 10;
const COVER_SIDE: u32 = 256;
/// Names a folder image usually has, in the order they are tried.
const FOLDER_IMAGES: &[&str] = &["cover", "folder", "front", "album", "albumart"];
const IMAGE_EXTS: &[&str] = &["jpg", "jpeg", "png"];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tags {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub artist: String,
    #[serde(default)]
    pub album: String,
    #[serde(default)]
    pub album_artist: String,
    #[serde(default)]
    pub genre: String,
    #[serde(default)]
    pub composer: String,
    /// The next three are kept as the file wrote them ("2004-03-01", "3/12").
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub disc: String,
    #[serde(default)]
    pub track: String,
    /// Length in whole seconds (0: unknown).
    #[serde(default)]
    pub duration: u32,
}

/// Raised when more tags are read than before, so that files cached by an older
/// version are read once more.
const CACHE_VERSION: u8 = 4;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Entry {
    #[serde(default)]
    version: u8,
    /// Modified time (seconds) and size when the tags were read.
    mtime: u64,
    size: u64,
    tags: Tags,
}

fn cache_path() -> PathBuf {
    crate::engine::config_dir().join("tags.json")
}

fn covers_dir() -> PathBuf {
    crate::engine::config_dir().join("covers")
}

fn stamp(path: &Path) -> Option<(u64, u64)> {
    let m = std::fs::metadata(path).ok()?;
    let secs = m.modified().ok()?.duration_since(SystemTime::UNIX_EPOCH).ok()?.as_secs();
    Some((secs, m.len()))
}

/// Same input, same name, on every run (the standard hasher is not promised to be).
fn fnv(text: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in text.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Tags from `ffprobe -print_format json`. Tag names differ in case between
/// formats (TITLE, Title, title), so they are compared in lower case.
pub fn parse_tags(json: &str) -> Option<Tags> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    // Container tags first; some formats (Ogg, Opus, some MKA) keep them on the
    // audio stream instead, so those fill in whatever the container lacks.
    let mut maps: Vec<&serde_json::Map<String, serde_json::Value>> = Vec::new();
    if let Some(m) = v.get("format").and_then(|f| f.get("tags")).and_then(|t| t.as_object()) {
        maps.push(m);
    }
    if let Some(streams) = v.get("streams").and_then(|s| s.as_array()) {
        maps.extend(streams.iter().filter_map(|s| s.get("tags").and_then(|t| t.as_object())));
    }
    // ffprobe writes the length as text ("213.456000").
    let duration = v
        .get("format")
        .and_then(|f| f.get("duration"))
        .and_then(|d| d.as_str().and_then(|s| s.parse::<f64>().ok()).or_else(|| d.as_f64()))
        .filter(|s| s.is_finite() && *s >= 0.0 && *s < f64::from(u32::MAX))
        .map_or(0, |s| s.round() as u32);
    if maps.is_empty() && duration == 0 {
        return None;
    }
    let get =|k: &str| -> String {
        maps.iter()
            .filter_map(|map| {
                map.iter()
                    .find(|(name, _)| name.to_ascii_lowercase() == k)
                    .and_then(|(_, val)| val.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
            })
            .next()
            .unwrap_or_default()
    };
    let artist = {
        let a = get("artist");
        if a.is_empty() { get("album_artist") } else { a }
    };
    let first = |keys: &[&str]| keys.iter().map(|k| get(k)).find(|v| !v.is_empty()).unwrap_or_default();
    Some(Tags {
        title: get("title"),
        artist,
        album: get("album"),
        album_artist: first(&["album_artist", "albumartist"]),
        genre: get("genre"),
        composer: get("composer"),
        date: first(&["originaldate", "date", "year"]),
        disc: first(&["disc", "discnumber"]),
        track: first(&["track", "tracknumber"]),
        duration,
    })
}

/// The first run of four digits: "2004", "2004-03-01" and "01.03.2004" all work.
fn year_of(date: &str) -> u32 {
    date.split(|c: char| !c.is_ascii_digit()).find(|run| run.len() == 4).and_then(|run| run.parse().ok()).unwrap_or(0)
}

/// "3" and "3/12" are both 3.
fn number_of(text: &str) -> u32 {
    text.split('/').next().and_then(|n| n.trim().parse().ok()).unwrap_or(0)
}

/// Runs a command with a time limit and returns what it printed (at most 1 MB).
/// A broken file must never leave the player waiting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ran {
    Done,
    /// The program ran and said no (a file it cannot read).
    Failed,
    /// Cut off at the time limit, which says nothing about the file.
    TimedOut,
}

/// On Windows, a console program started by a windowed app opens its own console
/// window unless it is told not to. Every ffprobe and ffmpeg run goes through this.
#[cfg(windows)]
pub(crate) const NO_WINDOW: u32 = 0x0800_0000;

/// Keeps a helper program (ffprobe, ffmpeg) from opening a console window on Windows.
pub(crate) fn hide_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = cmd;
}

pub(crate) fn run_limited(mut cmd: Command, seconds: u64) -> Option<(Ran, Vec<u8>)> {
    hide_window(&mut cmd);
    let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut out = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = (&mut out).take(1 << 20).read_to_end(&mut buf);
        // keep draining so the child never blocks on a full pipe
        let _ = std::io::copy(&mut out, &mut std::io::sink());
        buf
    });
    let start = std::time::Instant::now();
    let ran = loop {
        match child.try_wait() {
            Ok(Some(status)) => break if status.success() { Ran::Done } else { Ran::Failed },
            Ok(None) if start.elapsed() < Duration::from_secs(seconds) => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break Ran::TimedOut;
            }
        }
    };
    let buf = reader.join().unwrap_or_default();
    Some((ran, buf))
}

/// Opens a file with lofty. The format is told by the contents as well as the
/// ending, so files with endings lofty does not list (such as .oga) are read too.
pub(crate) fn read_tagged(path: &Path) -> Option<lofty::file::TaggedFile> {
    lofty::probe::Probe::open(path).ok()?.guess_file_type().ok()?.read().ok()
}

/// Sets a field from the first tag that has it.
fn fill(field: &mut String, value: String) {
    if field.is_empty() && !value.is_empty() {
        *field = value;
    }
}

/// Tags and length read inside the player, with no helper program. `None` when
/// lofty cannot read the file (Matroska, WebM, AVI, or a broken file), so the
/// caller asks ffprobe instead.
fn read_in_process(path: &Path) -> Option<Tags> {
    use lofty::file::{AudioFile, TaggedFileExt};
    use lofty::tag::ItemKey;
    let file = read_tagged(path)?;
    let secs = file.properties().duration().as_secs_f64();
    let mut tags = Tags {
        duration: if secs.is_finite() && secs >= 0.0 && secs < f64::from(u32::MAX) { secs.round() as u32 } else { 0 },
        ..Tags::default()
    };
    for tag in file.tags() {
        let text = |key: ItemKey| tag.get_string(key).map(|s| s.trim().to_string()).unwrap_or_default();
        fill(&mut tags.title, text(ItemKey::TrackTitle));
        fill(&mut tags.artist, text(ItemKey::TrackArtist));
        fill(&mut tags.album, text(ItemKey::AlbumTitle));
        fill(&mut tags.album_artist, text(ItemKey::AlbumArtist));
        fill(&mut tags.genre, text(ItemKey::Genre));
        fill(&mut tags.composer, text(ItemKey::Composer));
        fill(&mut tags.disc, text(ItemKey::DiscNumber));
        fill(&mut tags.track, text(ItemKey::TrackNumber));
    }
    // The year an album first came out, from any of the file's tags, before the
    // date of this recording (a Vorbis ORIGINALDATE before its DATE).
    for key in [ItemKey::OriginalReleaseDate, ItemKey::RecordingDate] {
        for tag in file.tags() {
            fill(&mut tags.date, tag.get_string(key).map(|s| s.trim().to_string()).unwrap_or_default());
        }
    }
    // Same rule as parse_tags: with no artist, the album artist stands in.
    if tags.artist.is_empty() {
        tags.artist = tags.album_artist.clone();
    }
    Some(tags)
}

/// `None` means "try again later" (ffprobe missing, or cut off at the time
/// limit), so nothing is cached. A file ffprobe reads but cannot use is cached
/// as empty.
fn probe(path: &Path) -> Option<Tags> {
    if let Some(tags) = read_in_process(path) {
        return Some(tags);
    }
    let mut cmd = Command::new("ffprobe");
    cmd.args(["-v", "quiet", "-protocol_whitelist", "file", "-print_format", "json", "-select_streams", "a", "-show_entries", "format=duration:format_tags:stream_tags", "-i"]).arg(path);
    let (ran, out) = run_limited(cmd, PROBE_SECONDS)?;
    match ran {
        Ran::TimedOut => None,
        Ran::Failed => Some(Tags::default()),
        Ran::Done => Some(parse_tags(&String::from_utf8_lossy(&out)).unwrap_or_default()),
    }
}

fn load_cache() -> HashMap<String, Entry> {
    std::fs::read_to_string(cache_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn save_cache(map: &HashMap<String, Entry>) {
    let dir = crate::engine::config_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    // each writer has a file of its own, moved in place whole
    let tmp = dir.join(format!("tags.json.{}.{}.tmp", std::process::id(), unique()));
    if let Ok(s) = serde_json::to_string(map) {
        if std::fs::write(&tmp, s).is_ok() && std::fs::rename(&tmp, cache_path()).is_ok() {
            return;
        }
    }
    let _ = std::fs::remove_file(&tmp);
}

/// Fills in names and the rest of what the pages show from the files' own tags. A tag that is
/// missing keeps what the folder names gave. Only music is read: for videos the
/// file name is already the title.
pub fn apply(mut tracks: Vec<Track>) -> Vec<Track> {
    let mut cache = load_cache();
    let mut todo: Vec<(PathBuf, (u64, u64))> = Vec::new();
    for t in tracks.iter() {
        if t.kind != Kind::Audio {
            continue;
        }
        let key = t.path.to_string_lossy().into_owned();
        let now = stamp(&t.path);
        let fresh = match (cache.get(&key), now) {
            (Some(e), Some((m, s))) => e.version == CACHE_VERSION && e.mtime == m && e.size == s,
            _ => false,
        };
        if !fresh {
            // taken before reading, so a file changed meanwhile is read again next time
            if let Some(st) = now {
                todo.push((t.path.clone(), st));
            }
        }
    }
    if !todo.is_empty() {
        let found = probe_many(&todo);
        for (path, (mtime, size), tags) in found {
            cache.insert(path.to_string_lossy().into_owned(), Entry { version: CACHE_VERSION, mtime, size, tags });
        }
        // forget files that are gone, so the cache does not grow for ever
        let live: std::collections::HashSet<String> = tracks.iter().map(|t| t.path.to_string_lossy().into_owned()).collect();
        cache.retain(|k, _| live.contains(k));
        save_cache(&cache);
    }
    for t in tracks.iter_mut().filter(|t| t.kind == Kind::Audio) {
        if let Some(e) = cache.get(t.path.to_string_lossy().as_ref()) {
            merge(t, &e.tags);
        }
    }
    tracks
}

pub fn merge(t: &mut Track, tags: &Tags) {
    if !tags.title.is_empty() {
        t.title = tags.title.clone();
    }
    if !tags.artist.is_empty() {
        t.artist = tags.artist.clone();
    }
    if !tags.album.is_empty() {
        t.album = tags.album.clone();
    }
    t.meta = Meta {
        album_artist: tags.album_artist.clone(),
        genre: tags.genre.clone(),
        composer: tags.composer.clone(),
        year: year_of(&tags.date),
        disc: number_of(&tags.disc),
        number: number_of(&tags.track),
        duration: tags.duration,
    };
}

/// A few files at a time. A file ffprobe cannot read is cached as empty, so it
/// is not tried again until it changes; one that timed out is left out and tried
/// again on the next scan.
fn probe_many(todo: &[(PathBuf, (u64, u64))]) -> Vec<(PathBuf, (u64, u64), Tags)> {
    let workers = std::thread::available_parallelism().map(|n| n.get().min(4)).unwrap_or(2);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results = std::sync::Mutex::new(Vec::with_capacity(todo.len()));
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((path, st)) = todo.get(i) else { break };
                if let Some(tags) = probe(path) {
                    if let Ok(mut r) = results.lock() {
                        r.push((path.clone(), *st, tags));
                    }
                }
            });
        }
    });
    results.into_inner().unwrap_or_default()
}

/// Reads the tags and length of files that are not in the library, such as
/// ones opened from the file manager, a few at a time. Nothing is cached; a file
/// that took too long is left out.
pub fn read_many(paths: Vec<PathBuf>) -> Vec<(PathBuf, Tags)> {
    let todo: Vec<(PathBuf, (u64, u64))> = paths.into_iter().map(|p| (p, (0, 0))).collect();
    probe_many(&todo).into_iter().map(|(path, _, tags)| (path, tags)).collect()
}

/// The folder image next to a song, when there is one.
pub fn folder_image(dir: &Path) -> Option<PathBuf> {
    let names: Vec<(String, PathBuf)> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .map(|e| (e.file_name().to_string_lossy().to_lowercase(), e.path()))
        .collect();
    for base in FOLDER_IMAGES {
        for ext in IMAGE_EXTS {
            let want = format!("{base}.{ext}");
            if let Some((_, p)) = names.iter().find(|(n, _)| *n == want) {
                return Some(p.clone());
            }
        }
    }
    None
}

/// The front picture of a song, or the picture of a folder image, scaled to fit
/// `COVER_SIDE` and saved as PNG. `Some(true)` made, `Some(false)` there is no
/// picture (or it cannot be read).
fn scale(src: &Path, out: &Path) -> Option<bool> {
    let is_image = src.extension().and_then(|e| e.to_str()).is_some_and(|e| IMAGE_EXTS.contains(&e.to_ascii_lowercase().as_str()));
    let bytes = if is_image { read_at_most(src, MOST_PICTURE_BYTES) } else { embedded_picture(src) };
    let Some(bytes) = bytes.filter(|b| b.len() as u64 <= MOST_PICTURE_BYTES) else { return Some(false) };
    let Some(picture) = decode(&bytes) else { return Some(false) };
    let small = picture.thumbnail(COVER_SIDE, COVER_SIDE);
    // written beside the cover and moved in place, so two scans never write one file together
    let tmp = out.with_extension(format!("{}.{}.tmp", std::process::id(), unique()));
    let saved = small.save_with_format(&tmp, image::ImageFormat::Png).is_ok() && std::fs::rename(&tmp, out).is_ok();
    let _ = std::fs::remove_file(&tmp);
    Some(saved)
}

/// The largest picture file read for a cover; larger ones are passed over.
const MOST_PICTURE_BYTES: u64 = 32 * 1024 * 1024;
/// The most memory one decoded picture may take.
const MOST_DECODED_BYTES: u64 = 256 * 1024 * 1024;

/// The file's bytes, or `None` when it is larger than `most`.
fn read_at_most(path: &Path, most: u64) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path).ok()?.take(most + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= most).then_some(bytes)
}

fn decode(bytes: &[u8]) -> Option<image::DynamicImage> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(MOST_DECODED_BYTES);
    reader.limits(limits);
    reader.decode().ok()
}

/// A number no other temporary file of this process has.
fn unique() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// The front cover embedded in an audio file, or its first picture, as read by lofty.
fn embedded_picture(path: &Path) -> Option<Vec<u8>> {
    use lofty::file::TaggedFileExt;
    use lofty::picture::PictureType;
    let file = read_tagged(path)?;
    let pictures: Vec<&lofty::picture::Picture> = file.tags().iter().flat_map(|t| t.pictures().iter()).collect();
    pictures
        .iter()
        .find(|p| p.pic_type() == PictureType::CoverFront)
        .or_else(|| pictures.first())
        .map(|p| p.data().to_vec())
}

/// A small picture for one folder: the folder image, or the picture embedded in
/// its first song. Made once and kept; a folder without any is remembered too.
pub fn cover_for(dir: &Path, first_song: &Path) -> Option<PathBuf> {
    let source = folder_image(dir).unwrap_or_else(|| first_song.to_path_buf());
    let (mtime, size) = stamp(&source)?;
    let name = format!("{:016x}", fnv(&format!("{}|{mtime}|{size}", source.to_string_lossy())));
    let png = covers_dir().join(format!("{name}.png"));
    let none = covers_dir().join(format!("{name}.none"));
    if png.is_file() {
        return Some(png);
    }
    // "no picture" is remembered for a day, so a failed conversion is tried again
    if none.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age < NONE_KEPT) {
        return None;
    }
    std::fs::create_dir_all(covers_dir()).ok()?;
    match scale(&source, &png) {
        Some(true) => Some(png),
        Some(false) => {
            let _ = std::fs::remove_file(&png);
            let _ = std::fs::write(&none, b"");
            None
        }
        None => {
            // a cut-off run may leave half a picture behind
            let _ = std::fs::remove_file(&png);
            None
        }
    }
}

/// One cover per folder that holds music, looked up in a few at a time.
pub fn covers(tracks: &[Track]) -> Vec<(PathBuf, PathBuf)> {
    let mut dirs: Vec<(PathBuf, PathBuf)> = Vec::new();
    for t in tracks.iter().filter(|t| t.kind == Kind::Audio) {
        if let Some(d) = t.path.parent() {
            if !dirs.iter().any(|(x, _)| x == d) {
                dirs.push((d.to_path_buf(), t.path.clone()));
            }
        }
    }
    let workers = std::thread::available_parallelism().map(|n| n.get().min(4)).unwrap_or(2);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((dir, song)) = dirs.get(i) else { break };
                if let Some(png) = cover_for(dir, song) {
                    if let Ok(mut r) = results.lock() {
                        r.push((dir.clone(), png));
                    }
                }
            });
        }
    });
    results.into_inner().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_are_read_whatever_their_case() {
        let t = parse_tags(r#"{"format":{"tags":{"TITLE":" Song ","Artist":"Band","ALBUM":"Record"}}}"#).unwrap();
        assert_eq!(t, Tags { title: "Song".into(), artist: "Band".into(), album: "Record".into(), ..Default::default() });
    }

    #[test]
    fn album_artist_is_used_when_there_is_no_artist() {
        let t = parse_tags(r#"{"format":{"tags":{"album_artist":"Group"}}}"#).unwrap();
        assert_eq!(t.artist, "Group");
    }

    #[test]
    fn no_tags_or_bad_text_gives_nothing() {
        assert!(parse_tags(r#"{"format":{}}"#).is_none());
        assert!(parse_tags("not json").is_none());
    }

    #[test]
    fn a_missing_tag_keeps_the_folder_name() {
        let mut t = crate::library::track_from_path(std::path::Path::new("/m"), std::path::Path::new("/m/A/B/x.mp3")).unwrap();
        merge(&mut t, &Tags { title: "Real".into(), ..Default::default() });
        assert_eq!((t.title.as_str(), t.artist.as_str(), t.album.as_str()), ("Real", "A", "B"));
    }

    #[test]
    fn page_tags_are_read_and_turned_into_numbers() {
        let json = r#"{"format":{"duration":"213.456000","tags":{"genre":"Rock;Pop","TRACKNUMBER":"3/12","disc":"2","date":"01.03.2004","composer":"C","ALBUMARTIST":"Group"}}}"#;
        let mut t = crate::library::track_from_path(std::path::Path::new("/m"), std::path::Path::new("/m/A/B/x.mp3")).unwrap();
        merge(&mut t, &parse_tags(json).unwrap());
        assert_eq!(t.meta, Meta { album_artist: "Group".into(), genre: "Rock;Pop".into(), composer: "C".into(), year: 2004, disc: 2, number: 3, duration: 213 });
        assert_eq!(year_of("2004-03-01"), 2004);
        assert_eq!((year_of("unknown"), year_of("04"), number_of("x")), (0, 0, 0));
    }

    #[test]
    fn a_cache_written_before_these_tags_is_read_again() {
        let old: Entry = serde_json::from_str(r#"{"mtime":1,"size":2,"tags":{"title":"a"}}"#).unwrap();
        assert_ne!(old.version, CACHE_VERSION);
    }

    #[test]
    fn the_cache_name_is_stable() {
        assert_eq!(fnv("a"), fnv("a"));
        assert_ne!(fnv("a"), fnv("b"));
        assert_eq!(fnv(""), 0xcbf29ce484222325);
    }

    #[test]
    fn folder_image_prefers_cover_and_ignores_case() {
        let d = std::env::temp_dir().join(format!("lapin-mp-cover-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("Folder.JPG"), b"x").unwrap();
        std::fs::write(d.join("Cover.png"), b"x").unwrap();
        assert_eq!(folder_image(&d).unwrap().file_name().unwrap(), "Cover.png");
        std::fs::remove_file(d.join("Cover.png")).unwrap();
        assert_eq!(folder_image(&d).unwrap().file_name().unwrap(), "Folder.JPG");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_command_that_hangs_is_stopped() {
        let mut c = Command::new("sleep");
        c.arg("30");
        let start = std::time::Instant::now();
        let (ran, _) = run_limited(c, 1).unwrap();
        let ok = ran == Ran::Done;
        assert!(!ok);
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn tags_fall_back_to_the_audio_stream() {
        let j = r#"{"streams":[{"tags":{"TITLE":"Song","ARTIST":"Band"}}],"format":{"tags":{"album":"Disc"}}}"#;
        let t = parse_tags(j).unwrap();
        assert_eq!((t.title.as_str(), t.artist.as_str(), t.album.as_str()), ("Song", "Band", "Disc"));
        assert!(parse_tags(r#"{"format":{}}"#).is_none());
    }

}
