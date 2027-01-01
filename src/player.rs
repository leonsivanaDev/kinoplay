use anyhow::{anyhow, Result};
use gpui::RenderImage;
use image::{Frame, RgbaImage};
use rodio::{buffer::SamplesBuffer, OutputStream, OutputStreamHandle, Sink};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashSet;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::Read;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, Default)]
pub struct MediaInfo {
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub codec: String,
    pub has_audio: bool,
    pub size_mb: f64,
    pub artist: String,
    pub title: String,
}

fn default_solid_color() -> u32 {
    0x12151e
}

fn default_language() -> String {
    "en".to_string()
}

fn default_theme_mode() -> String {
    "system".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RecentProgress {
    pub path: String,
    pub position_secs: f64,
    pub duration_secs: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerConfig {
    pub folders: Vec<String>,
    pub grid_size: String,
    pub sidebar_expanded: bool,
    pub bg_style: String,
    pub glass_opacity: u8,
    pub sort_mode: String,
    #[serde(default = "default_solid_color")]
    pub solid_color: u32,
    #[serde(default)]
    pub associations_registered: bool,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_theme_mode")]
    pub theme_mode: String,
    #[serde(default)]
    pub onboarding_completed: bool,
    #[serde(default)]
    pub favorites: Vec<String>,
    #[serde(default)]
    pub bookmarks: Vec<String>,
    #[serde(default)]
    pub recent_progress: Vec<RecentProgress>,
    #[serde(default = "default_win_w")]
    pub window_w: f32,
    #[serde(default = "default_win_h")]
    pub window_h: f32,
    #[serde(default)]
    pub window_x: Option<f32>,
    #[serde(default)]
    pub window_y: Option<f32>,
    #[serde(default)]
    pub window_maximized: bool,
    #[serde(default = "default_accent_color")]
    pub accent_color: u32,
    #[serde(default)]
    pub bg_color: u32,
    #[serde(default = "default_true")]
    pub auto_scan_on_start: bool,
    #[serde(default = "default_true")]
    pub hw_accel: bool,
    #[serde(default = "default_true")]
    pub continuous_play: bool,
    #[serde(default = "default_true")]
    pub auto_hide_controls: bool,
    #[serde(default = "default_language")]
    pub default_sub_lang: String,
    #[serde(default = "default_audio_mode")]
    pub default_audio_mode: String,
    #[serde(default = "default_true")]
    pub follow_host_look: bool,
}

fn default_win_w() -> f32 {
    1200.0
}

fn default_win_h() -> f32 {
    760.0
}

fn default_accent_color() -> u32 {
    0x8B2B0E
}

fn default_true() -> bool {
    true
}

fn default_audio_mode() -> String {
    "original".to_string()
}

impl Default for PlayerConfig {
    fn default() -> Self {
        Self {
            folders: Vec::new(),
            grid_size: "medium".to_string(),
            sidebar_expanded: true,
            bg_style: "blurred".to_string(),
            glass_opacity: 25,
            sort_mode: "date_desc".to_string(),
            solid_color: default_solid_color(),
            associations_registered: false,
            language: default_language(),
            theme_mode: default_theme_mode(),
            onboarding_completed: false,
            favorites: Vec::new(),
            bookmarks: Vec::new(),
            recent_progress: Vec::new(),
            window_w: default_win_w(),
            window_h: default_win_h(),
            window_x: None,
            window_y: None,
            window_maximized: false,
            accent_color: default_accent_color(),
            bg_color: 0,
            auto_scan_on_start: true,
            hw_accel: true,
            continuous_play: true,
            auto_hide_controls: true,
            default_sub_lang: default_language(),
            default_audio_mode: default_audio_mode(),
            follow_host_look: true,
        }
    }
}

pub fn app_data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("APPDATA") {
        return PathBuf::from(dir).join("KinoPlay");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".config").join("kinoplay");
    }
    PathBuf::from("KinoPlay")
}

pub fn app_cache_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(dir).join("KinoPlay");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".cache").join("kinoplay");
    }
    app_data_dir()
}

pub fn snapshots_dir() -> PathBuf {
    if let Some(profile) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        return PathBuf::from(profile).join("Pictures").join("KinoPlay");
    }
    app_cache_dir().join("snapshots")
}

impl PlayerConfig {
    pub fn config_path() -> PathBuf {
        app_data_dir().join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        let Ok(raw) = fs::read_to_string(&path) else {
            return Self::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaEntry {
    pub path: PathBuf,
    pub name: String,
    pub is_audio: bool,
    pub thumb_path: Option<PathBuf>,
    pub size_mb: f64,
    pub modified_secs: u64,
    #[serde(default)]
    pub duration_secs: f64,
    #[serde(default)]
    pub artist: String,
    #[serde(default)]
    pub resolution: String,
}

impl MediaEntry {
    pub fn date_group(&self) -> String {
        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let now_days = (now_secs / 86_400) as i64;
        let mod_days = (self.modified_secs / 86_400) as i64;

        if mod_days >= now_days {
            return "Hoy".to_string();
        }
        let diff_days = now_days - mod_days;
        if diff_days == 1 {
            return "Ayer".to_string();
        }
        if diff_days <= 7 {
            return "Esta semana".to_string();
        }
        let (now_year, now_month, _) = civil_from_days(now_days);
        let (mod_year, mod_month, _) = civil_from_days(mod_days);
        if now_year == mod_year && now_month == mod_month {
            return "Este mes".to_string();
        }
        format!("{mod_year:04}-{mod_month:02}")
    }

    pub fn size_group(&self) -> &'static str {
        if self.size_mb > 100.0 {
            "> 100 MB"
        } else if self.size_mb >= 20.0 {
            "20 - 100 MB"
        } else if self.size_mb >= 5.0 {
            "5 - 20 MB"
        } else {
            "< 5 MB"
        }
    }

    pub fn name_group(&self) -> &'static str {
        let first = self
            .name
            .trim()
            .chars()
            .next()
            .map(|c| c.to_ascii_uppercase())
            .unwrap_or('#');
        match first {
            '0'..='9' => "0 - 9",
            'A'..='F' => "A - F",
            'G'..='M' => "G - M",
            'N'..='S' => "N - S",
            'T'..='Z' => "T - Z",
            _ => "Otros",
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Playlist {
    pub name: String,
    pub description: String,
    pub kind: String,
    pub items: Vec<String>,
}

#[allow(dead_code)]
pub fn playlists_path() -> PathBuf {
    app_data_dir().join("playlists.json")
}

#[allow(dead_code)]
pub fn load_playlists() -> Vec<Playlist> {
    let path = playlists_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn import_m3u_playlist(m3u_path: &Path) -> Option<Playlist> {
    let raw = fs::read_to_string(m3u_path).ok()?;
    let base_dir = m3u_path.parent();
    let mut items = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let p = PathBuf::from(trimmed);
        let resolved = if p.is_absolute() {
            p
        } else if let Some(b) = base_dir {
            b.join(p)
        } else {
            p
        };
        if resolved.exists() {
            items.push(resolved.to_string_lossy().to_string());
        }
    }
    let name = m3u_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Playlist importada")
        .to_string();
    Some(Playlist {
        name,
        description: String::new(),
        kind: "mixed".to_string(),
        items,
    })
}

#[allow(dead_code)]
pub fn save_playlists(lists: &[Playlist]) -> Result<()> {
    let path = playlists_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(lists)?;
    fs::write(path, json)?;
    Ok(())
}

pub fn library_cache_path() -> PathBuf {
    app_cache_dir().join("library_cache.json")
}

pub fn load_library_cache() -> Vec<MediaEntry> {
    let path = library_cache_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_library_cache(items: &[MediaEntry]) {
    let path = library_cache_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string(items) {
        let _ = fs::write(path, json);
    }
}

fn civil_from_days(days_since_epoch: i64) -> (i32, u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    (year as i32, m as u32, d as u32)
}

pub fn probe_media(path: &Path) -> Result<MediaInfo> {
    let size_mb = fs::metadata(path)
        .map(|m| m.len() as f64 / (1024.0 * 1024.0))
        .unwrap_or(0.0);

    let mut cmd = Command::new("ffprobe");
    cmd.args([
        "-v",
        "quiet",
        "-print_format",
        "json",
        "-show_format",
        "-show_streams",
    ])
    .arg(path)
    .stdout(Stdio::piped())
    .stderr(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let out = cmd.output()?;
    let val: Value = serde_json::from_slice(&out.stdout)?;

    let duration = val
        .get("format")
        .and_then(|f| f.get("duration"))
        .and_then(|d| d.as_str())
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);

    let tags = val.get("format").and_then(|f| f.get("tags"));
    let artist = tags
        .and_then(|t| {
            t.get("artist")
                .or_else(|| t.get("ARTIST"))
                .or_else(|| t.get("album_artist"))
                .or_else(|| t.get("ALBUM_ARTIST"))
        })
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let title = tags
        .and_then(|t| t.get("title").or_else(|| t.get("TITLE")))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let mut width = 0u32;
    let mut height = 0u32;
    let mut fps = 30.0f64;
    let mut codec = "AUDIO".to_string();
    let mut has_audio = false;

    if let Some(streams) = val.get("streams").and_then(|s| s.as_array()) {
        for s in streams {
            let disp_attached = s
                .get("disposition")
                .and_then(|d| d.get("attached_pic"))
                .and_then(|a| a.as_u64())
                .unwrap_or(0)
                == 1;
            match s.get("codec_type").and_then(|t| t.as_str()) {
                Some("video") if !disp_attached => {
                    width = s.get("width").and_then(|w| w.as_u64()).unwrap_or(1280) as u32;
                    height = s.get("height").and_then(|h| h.as_u64()).unwrap_or(720) as u32;
                    codec = s
                        .get("codec_name")
                        .and_then(|c| c.as_str())
                        .unwrap_or("h264")
                        .to_uppercase();
                    if let Some(rate) = s.get("r_frame_rate").and_then(|r| r.as_str()) {
                        let parts: Vec<&str> = rate.split('/').collect();
                        if parts.len() == 2 {
                            let num = parts[0].parse::<f64>().unwrap_or(30.0);
                            let den = parts[1].parse::<f64>().unwrap_or(1.0);
                            if den > 0.0 && num > 0.0 {
                                fps = (num / den).clamp(1.0, 120.0);
                            }
                        }
                    }
                }
                Some("audio") => {
                    has_audio = true;
                    if codec == "AUDIO" {
                        codec = s
                            .get("codec_name")
                            .and_then(|c| c.as_str())
                            .unwrap_or("mp3")
                            .to_uppercase();
                    }
                }
                _ => {}
            }
        }
    }

    Ok(MediaInfo {
        duration,
        width,
        height,
        fps,
        codec,
        has_audio,
        size_mb,
        artist,
        title,
    })
}

pub fn thumb_cache_dir() -> PathBuf {
    app_cache_dir().join("thumbnails")
}

pub fn thumb_cache_path(video_path: &Path) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    video_path.to_string_lossy().hash(&mut hasher);
    let h = hasher.finish();
    thumb_cache_dir().join(format!("{h:x}.jpg"))
}

pub fn clear_thumbnail_cache() -> Result<usize> {
    let dir = thumb_cache_dir();
    if !dir.exists() {
        return Ok(0);
    }
    let mut removed = 0usize;
    for entry in fs::read_dir(&dir)?.flatten() {
        let path = entry.path();
        if path.is_file() && fs::remove_file(&path).is_ok() {
            removed += 1;
        }
    }
    Ok(removed)
}

pub fn is_audio_path(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    AUDIO_EXTENSIONS.contains(&ext.as_str())
}

pub fn ensure_thumbnail_sync(media_path: &Path) -> Option<PathBuf> {
    let out = thumb_cache_path(media_path);
    if out.exists() {
        return Some(out);
    }
    let _ = fs::create_dir_all(out.parent()?);

    if is_audio_path(media_path) {
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-y", "-hide_banner", "-loglevel", "error", "-i"])
            .arg(media_path)
            .args([
                "-map",
                "0:v:0",
                "-vframes",
                "1",
                "-vf",
                "scale=512:512:force_original_aspect_ratio=increase,crop=512:512,format=yuvj420p",
            ])
            .arg(&out)
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        if cmd.status().ok().map(|s| s.success()) == Some(true) && out.exists() {
            return Some(out);
        }
        if let Some(parent) = media_path.parent() {
            let in_downloads = parent
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.eq_ignore_ascii_case("downloads"))
                .unwrap_or(false);
            if !in_downloads {
                for candidate in [
                    "cover.jpg",
                    "cover.png",
                    "folder.jpg",
                    "folder.png",
                    "album.jpg",
                    "album.png",
                    "front.jpg",
                    "artwork.jpg",
                ] {
                    let p = parent.join(candidate);
                    if p.exists() {
                        let mut ccmd = Command::new("ffmpeg");
                        ccmd.args(["-y", "-hide_banner", "-loglevel", "error", "-i"])
                            .arg(&p)
                            .args([
                                "-vframes",
                                "1",
                                "-vf",
                                "scale=512:512:force_original_aspect_ratio=increase,crop=512:512,format=yuvj420p",
                            ])
                            .arg(&out)
                            .stdout(Stdio::null())
                            .stderr(Stdio::null());
                        #[cfg(windows)]
                        ccmd.creation_flags(CREATE_NO_WINDOW);
                        if ccmd.status().ok().map(|s| s.success()) == Some(true) && out.exists() {
                            return Some(out);
                        }
                    }
                }
            }
        }
        return None;
    }

    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-y", "-hide_banner", "-loglevel", "error", "-ss", "3", "-i"])
        .arg(media_path)
        .args([
            "-vframes",
            "1",
            "-vf",
            "scale=480:270:force_original_aspect_ratio=increase,crop=480:270",
        ])
        .arg(&out)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    if cmd.status().ok().map(|s| s.success()) == Some(true) && out.exists() {
        Some(out)
    } else {
        None
    }
}

#[derive(Debug, Clone)]
pub struct SubtitleCue {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

fn parse_srt_timestamp(s: &str) -> Option<f64> {
    let s = s.trim().replace(',', ".");
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 3 {
        return None;
    }
    let h: f64 = parts[0].parse().ok()?;
    let m: f64 = parts[1].parse().ok()?;
    let sec: f64 = parts[2].parse().ok()?;
    Some(h * 3600.0 + m * 60.0 + sec)
}

pub fn find_subtitle_path(media_path: &Path) -> Option<PathBuf> {
    let parent = media_path.parent()?;
    let stem = media_path.file_stem()?.to_string_lossy();
    for suffix in [".srt", ".es.srt", ".en.srt", ".vtt"] {
        let p = parent.join(format!("{stem}{suffix}"));
        if p.exists() {
            return Some(p);
        }
    }
    None
}

pub fn load_sidecar_subtitles(media_path: &Path) -> Vec<SubtitleCue> {
    let Some(sub_path) = find_subtitle_path(media_path) else {
        return Vec::new();
    };
    let Ok(raw) = fs::read_to_string(sub_path) else {
        return Vec::new();
    };
    let mut cues = Vec::new();
    let normalized = raw.replace("\r\n", "\n");
    for block in normalized.split("\n\n") {
        let lines: Vec<&str> = block.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
        if lines.len() < 2 {
            continue;
        }
        let time_idx = if lines[0].contains("-->") { 0 } else { 1 };
        if time_idx >= lines.len() || !lines[time_idx].contains("-->") {
            continue;
        }
        let mut parts = lines[time_idx].split("-->");
        let Some(start_str) = parts.next() else {
            continue;
        };
        let Some(end_str) = parts.next() else {
            continue;
        };
        let end_clean = end_str.split_whitespace().next().unwrap_or(end_str);
        if let (Some(start), Some(end)) = (parse_srt_timestamp(start_str), parse_srt_timestamp(end_clean)) {
            let text = lines[time_idx + 1..].join(" ");
            if !text.is_empty() {
                cues.push(SubtitleCue { start, end, text });
            }
        }
    }
    cues
}

#[derive(Debug, Clone, Default)]
pub struct VerificationReport {
    pub total_files: usize,
    pub ffmpeg_ok: bool,
    pub ffprobe_ok: bool,
    pub folder_stats: Vec<(String, String, usize)>,
    pub missing_subtitles_count: usize,
    pub missing_covers_count: usize,
    pub downloads_linked: bool,
}

pub fn check_tool_available(tool: &str) -> bool {
    use std::sync::OnceLock;
    static FFMPEG_OK: OnceLock<bool> = OnceLock::new();
    static FFPROBE_OK: OnceLock<bool> = OnceLock::new();
    let probe = |name: &str| {
        let mut cmd = Command::new(name);
        cmd.arg("-version")
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.status().map(|s| s.success()).unwrap_or(false)
    };
    match tool {
        "ffmpeg" => *FFMPEG_OK.get_or_init(|| probe("ffmpeg")),
        "ffprobe" => *FFPROBE_OK.get_or_init(|| probe("ffprobe")),
        _ => probe(tool),
    }
}

pub fn compute_verification_report(library: &[MediaEntry], config: &PlayerConfig) -> VerificationReport {
    let mut folder_stats = Vec::new();
    for root in default_media_roots(config) {
        if root.exists() {
            let root_lower = root.to_string_lossy().to_ascii_lowercase();
            let count = library
                .iter()
                .filter(|m| m.path.to_string_lossy().to_ascii_lowercase().starts_with(&root_lower))
                .count();
            if count > 0 || config.folders.iter().any(|f| f.eq_ignore_ascii_case(&root.to_string_lossy())) {
                let name = root
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Carpeta")
                    .to_string();
                folder_stats.push((name, root.to_string_lossy().to_string(), count));
            }
        }
    }
    let missing_subtitles_count = library
        .iter()
        .filter(|m| !m.is_audio && find_subtitle_path(&m.path).is_none())
        .count();
    let missing_covers_count = library
        .iter()
        .filter(|m| m.thumb_path.is_none())
        .count();
    let downloads_linked = folder_stats
        .iter()
        .any(|(n, p, _)| n.eq_ignore_ascii_case("downloads") || p.to_ascii_lowercase().contains("download"));
    VerificationReport {
        total_files: library.len(),
        ffmpeg_ok: check_tool_available("ffmpeg"),
        ffprobe_ok: check_tool_available("ffprobe"),
        folder_stats,
        missing_subtitles_count,
        missing_covers_count,
        downloads_linked,
    }
}

const MAX_SCAN_DEPTH: usize = 4;

const VIDEO_EXTENSIONS: &[&str] = &[
    "mp4", "mkv", "webm", "mov", "avi", "flv", "wmv", "m4v", "3gp", "mpg", "mpeg", "vob",
    "ogv",
];

const AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "wav", "m4a", "ogg", "flac", "aac", "opus", "wma", "aiff", "alac",
];

pub fn register_windows_file_associations() -> Result<()> {
    let exe = std::env::current_exe()?;
    let exe_str = exe.to_string_lossy().to_string();
    let cmd_val = format!("\"{exe_str}\" \"%1\"");
    let icon_val = format!("{exe_str},0");

    let run_reg = |args: &[&str]| -> Result<()> {
        let mut cmd = Command::new("reg");
        cmd.args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        let status = cmd.status()?;
        if !status.success() {
            return Err(anyhow!("reg.exe failed for {:?}", args));
        }
        Ok(())
    };

    run_reg(&[
        "add",
        r"HKCU\Software\Classes\KinoPlay.Media",
        "/ve",
        "/t",
        "REG_SZ",
        "/d",
        "KinoPlay Media",
        "/f",
    ])?;
    run_reg(&[
        "add",
        r"HKCU\Software\Classes\KinoPlay.Media\DefaultIcon",
        "/ve",
        "/t",
        "REG_SZ",
        "/d",
        &icon_val,
        "/f",
    ])?;
    run_reg(&[
        "add",
        r"HKCU\Software\Classes\KinoPlay.Media\shell\open\command",
        "/ve",
        "/t",
        "REG_SZ",
        "/d",
        &cmd_val,
        "/f",
    ])?;
    run_reg(&[
        "add",
        r"HKCU\Software\Classes\Applications\kinoplay.exe",
        "/v",
        "FriendlyAppName",
        "/t",
        "REG_SZ",
        "/d",
        "KinoPlay",
        "/f",
    ])?;
    run_reg(&[
        "add",
        r"HKCU\Software\Classes\Applications\kinoplay.exe\shell\open\command",
        "/ve",
        "/t",
        "REG_SZ",
        "/d",
        &cmd_val,
        "/f",
    ])?;
    run_reg(&[
        "add",
        r"HKCU\Software\Classes\SystemFileAssociations\video\OpenWithList\kinoplay.exe",
        "/ve",
        "/t",
        "REG_SZ",
        "/d",
        "",
        "/f",
    ])?;
    run_reg(&[
        "add",
        r"HKCU\Software\Classes\SystemFileAssociations\audio\OpenWithList\kinoplay.exe",
        "/ve",
        "/t",
        "REG_SZ",
        "/d",
        "",
        "/f",
    ])?;
    cleanup_legacy_rustyplay_associations();
    run_reg(&[
        "add",
        r"HKCU\Software\RegisteredApplications",
        "/v",
        "KinoPlay",
        "/t",
        "REG_SZ",
        "/d",
        r"Software\KinoPlay\Capabilities",
        "/f",
    ])?;
    run_reg(&[
        "add",
        r"HKCU\Software\KinoPlay\Capabilities",
        "/v",
        "ApplicationName",
        "/t",
        "REG_SZ",
        "/d",
        "KinoPlay",
        "/f",
    ])?;
    run_reg(&[
        "add",
        r"HKCU\Software\KinoPlay\Capabilities",
        "/v",
        "ApplicationDescription",
        "/t",
        "REG_SZ",
        "/d",
        "Reproductor multimedia ligero para Windows",
        "/f",
    ])?;

    for ext in VIDEO_EXTENSIONS.iter().chain(AUDIO_EXTENSIONS.iter()) {
        let dotted = format!(".{ext}");
        let open_with_progids = format!(r"HKCU\Software\Classes\{dotted}\OpenWithProgids");
        let open_with_list = format!(r"HKCU\Software\Classes\{dotted}\OpenWithList\kinoplay.exe");
        run_reg(&[
            "add",
            r"HKCU\Software\Classes\Applications\kinoplay.exe\SupportedTypes",
            "/v",
            &dotted,
            "/t",
            "REG_SZ",
            "/d",
            "",
            "/f",
        ])?;
        run_reg(&[
            "add",
            &open_with_progids,
            "/v",
            "KinoPlay.Media",
            "/t",
            "REG_SZ",
            "/d",
            "",
            "/f",
        ])?;
        run_reg(&[
            "add",
            &open_with_list,
            "/ve",
            "/t",
            "REG_SZ",
            "/d",
            "",
            "/f",
        ])?;
        run_reg(&[
            "add",
            r"HKCU\Software\KinoPlay\Capabilities\FileAssociations",
            "/v",
            &dotted,
            "/t",
            "REG_SZ",
            "/d",
            "KinoPlay.Media",
            "/f",
        ])?;
    }

    let mut ie4 = Command::new("ie4uinit.exe");
    ie4.arg("-show")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    ie4.creation_flags(CREATE_NO_WINDOW);
    let _ = ie4.status();

    let mut ps = Command::new("powershell");
    ps.args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        "Add-Type -Namespace Win32 -Name Shell -MemberDefinition '[DllImport(\"shell32.dll\")] public static extern void SHChangeNotify(int wEventId, int uFlags, IntPtr dwItem1, IntPtr dwItem2);'; [Win32.Shell]::SHChangeNotify(0x08000000, 0x0000, [IntPtr]::Zero, [IntPtr]::Zero)",
    ])
    .stdout(Stdio::null())
    .stderr(Stdio::null());
    #[cfg(windows)]
    ps.creation_flags(CREATE_NO_WINDOW);
    let _ = ps.status();

    Ok(())
}

fn cleanup_legacy_rustyplay_associations() {
    let run_reg_ignore = |args: &[&str]| {
        let mut cmd = Command::new("reg");
        cmd.args(args).stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        let _ = cmd.status();
    };
    run_reg_ignore(&["delete", r"HKCU\Software\Classes\RustyPlay.Media", "/f"]);
    run_reg_ignore(&[
        "delete",
        r"HKCU\Software\Classes\Applications\rustyplay.exe",
        "/f",
    ]);
    run_reg_ignore(&["delete", r"HKCU\Software\RustyPlay", "/f"]);
    run_reg_ignore(&[
        "delete",
        r"HKCU\Software\RegisteredApplications",
        "/v",
        "RustyPlay",
        "/f",
    ]);
    run_reg_ignore(&[
        "delete",
        r"HKCU\Software\Classes\SystemFileAssociations\video\OpenWithList\rustyplay.exe",
        "/f",
    ]);
    run_reg_ignore(&[
        "delete",
        r"HKCU\Software\Classes\SystemFileAssociations\audio\OpenWithList\rustyplay.exe",
        "/f",
    ]);
    for ext in VIDEO_EXTENSIONS.iter().chain(AUDIO_EXTENSIONS.iter()) {
        let dotted = format!(".{ext}");
        let open_with_progids = format!(r"HKCU\Software\Classes\{dotted}\OpenWithProgids");
        let open_with_list = format!(r"HKCU\Software\Classes\{dotted}\OpenWithList\rustyplay.exe");
        run_reg_ignore(&["delete", &open_with_progids, "/v", "RustyPlay.Media", "/f"]);
        run_reg_ignore(&["delete", &open_with_list, "/f"]);
    }
}

pub fn unregister_windows_file_associations() -> Result<()> {
    let run_reg_ignore = |args: &[&str]| {
        let mut cmd = Command::new("reg");
        cmd.args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        let _ = cmd.status();
    };

    run_reg_ignore(&["delete", r"HKCU\Software\Classes\KinoPlay.Media", "/f"]);
    run_reg_ignore(&[
        "delete",
        r"HKCU\Software\Classes\Applications\kinoplay.exe",
        "/f",
    ]);
    run_reg_ignore(&["delete", r"HKCU\Software\KinoPlay", "/f"]);
    run_reg_ignore(&[
        "delete",
        r"HKCU\Software\RegisteredApplications",
        "/v",
        "KinoPlay",
        "/f",
    ]);
    run_reg_ignore(&[
        "delete",
        r"HKCU\Software\Classes\SystemFileAssociations\video\OpenWithList\kinoplay.exe",
        "/f",
    ]);
    run_reg_ignore(&[
        "delete",
        r"HKCU\Software\Classes\SystemFileAssociations\audio\OpenWithList\kinoplay.exe",
        "/f",
    ]);

    for ext in VIDEO_EXTENSIONS.iter().chain(AUDIO_EXTENSIONS.iter()) {
        let dotted = format!(".{ext}");
        let open_with_progids = format!(r"HKCU\Software\Classes\{dotted}\OpenWithProgids");
        let open_with_list = format!(r"HKCU\Software\Classes\{dotted}\OpenWithList\kinoplay.exe");
        run_reg_ignore(&["delete", &open_with_progids, "/v", "KinoPlay.Media", "/f"]);
        run_reg_ignore(&["delete", &open_with_list, "/f"]);
    }

    let mut ie4 = Command::new("ie4uinit.exe");
    ie4.arg("-show")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    ie4.creation_flags(CREATE_NO_WINDOW);
    let _ = ie4.status();

    let mut ps = Command::new("powershell");
    ps.args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        "Add-Type -Namespace Win32 -Name Shell -MemberDefinition '[DllImport(\"shell32.dll\")] public static extern void SHChangeNotify(int wEventId, int uFlags, IntPtr dwItem1, IntPtr dwItem2);'; [Win32.Shell]::SHChangeNotify(0x08000000, 0x0000, [IntPtr]::Zero, [IntPtr]::Zero)",
    ])
    .stdout(Stdio::null())
    .stderr(Stdio::null());
    #[cfg(windows)]
    ps.creation_flags(CREATE_NO_WINDOW);
    let _ = ps.status();

    Ok(())
}

fn is_skipped_dir(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    matches!(
        name.to_ascii_lowercase().as_str(),
        "node_modules"
            | "target"
            | ".git"
            | "cache"
            | "venv"
            | ".venv"
            | "__pycache__"
            | "build"
            | "dist"
            | "$recycle.bin"
            | "system volume information"
    )
}

fn default_media_roots(config: &PlayerConfig) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(profile) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        let base = PathBuf::from(profile);
        roots.push(base.join("Music"));
        roots.push(base.join("Videos"));
        roots.push(base.join("Downloads"));
    }
    for folder in &config.folders {
        let trimmed = folder.trim();
        if !trimmed.is_empty() {
            roots.push(PathBuf::from(trimmed));
        }
    }
    roots
}

fn scan_dir_recursive(
    dir: &Path,
    depth: usize,
    seen: &mut HashSet<String>,
    items: &mut Vec<MediaEntry>,
) {
    if depth > MAX_SCAN_DEPTH || is_skipped_dir(dir) {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            scan_dir_recursive(&p, depth + 1, seen, items);
            continue;
        }
        let ext = p
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        let is_video = VIDEO_EXTENSIONS.contains(&ext.as_str());
        let is_audio = AUDIO_EXTENSIONS.contains(&ext.as_str());
        if !is_video && !is_audio {
            continue;
        }
        let key = p.to_string_lossy().to_ascii_lowercase();
        if !seen.insert(key) {
            continue;
        }
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("media")
            .to_string();
        let meta = e.metadata().ok();
        let size_mb = meta
            .as_ref()
            .map(|m| m.len() as f64 / (1024.0 * 1024.0))
            .unwrap_or(0.0);
        let modified_secs = meta
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let cached = thumb_cache_path(&p);
        let thumb_path = if cached.exists() {
            Some(cached)
        } else {
            None
        };
        items.push(MediaEntry {
            path: p,
            name,
            is_audio,
            thumb_path,
            size_mb,
            modified_secs,
            duration_secs: 0.0,
            artist: String::new(),
            resolution: if is_audio { "Audio".to_string() } else { "Video".to_string() },
        });
    }
}

pub fn sort_media_entries(items: &mut [MediaEntry], sort_mode: &str) {
    match sort_mode {
        "date_asc" => items.sort_by(|a, b| {
            a.modified_secs
                .cmp(&b.modified_secs)
                .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
        }),
        "name_asc" => {
            items.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
        }
        "size_desc" => items.sort_by(|a, b| {
            b.size_mb
                .partial_cmp(&a.size_mb)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
        }),
        _ => items.sort_by(|a, b| {
            b.modified_secs
                .cmp(&a.modified_secs)
                .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
        }),
    }
}

pub fn scan_media_library_with_config(config: &PlayerConfig) -> Vec<MediaEntry> {
    let mut seen = HashSet::new();
    let mut items = Vec::new();
    for root in default_media_roots(config) {
        if root.exists() {
            scan_dir_recursive(&root, 0, &mut seen, &mut items);
        }
    }
    sort_media_entries(&mut items, &config.sort_mode);
    items
}

pub struct SharedPlayerState {
    pub generation: AtomicU64,
    pub playing: AtomicBool,
    pub ended: AtomicBool,
    pub frame_dirty: AtomicBool,
    pub frame: Mutex<Option<Arc<RenderImage>>>,
    pub position_ms: AtomicU64,
    pub active_pids: Mutex<Vec<u32>>,
}

pub struct MediaEngine {
    pub shared: Arc<SharedPlayerState>,
    _audio_stream: Option<OutputStream>,
    audio_handle: Option<OutputStreamHandle>,
    sink: Arc<Mutex<Option<Arc<Sink>>>>,
}

impl MediaEngine {
    pub fn new() -> Self {
        let (stream, handle) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(_) => (None, None),
        };
        Self {
            shared: Arc::new(SharedPlayerState {
                generation: AtomicU64::new(0),
                playing: AtomicBool::new(false),
                ended: AtomicBool::new(false),
                frame_dirty: AtomicBool::new(false),
                frame: Mutex::new(None),
                position_ms: AtomicU64::new(0),
                active_pids: Mutex::new(Vec::new()),
            }),
            _audio_stream: stream,
            audio_handle: handle,
            sink: Arc::new(Mutex::new(None)),
        }
    }

    pub fn stop(&self) {
        self.shared.generation.fetch_add(1, Ordering::SeqCst);
        self.shared.playing.store(false, Ordering::SeqCst);
        self.shared.ended.store(false, Ordering::SeqCst);
        if let Ok(mut guard) = self.sink.lock() {
            if let Some(s) = guard.take() {
                s.stop();
            }
        }
        if let Ok(mut f) = self.shared.frame.lock() {
            *f = None;
        }
        kill_active_pids_async(&self.shared.active_pids);
    }

    pub fn set_paused(&self, paused: bool) {
        self.shared.playing.store(!paused, Ordering::SeqCst);
        if let Ok(guard) = self.sink.lock() {
            if let Some(s) = guard.as_ref() {
                if paused {
                    s.pause();
                } else {
                    s.play();
                }
            }
        }
    }

    pub fn set_volume(&self, vol: f32) {
        if let Ok(guard) = self.sink.lock() {
            if let Some(s) = guard.as_ref() {
                s.set_volume(vol);
            }
        }
    }

    pub fn start_playback(
        &self,
        path: PathBuf,
        info: MediaInfo,
        start_secs: f64,
        speed: f64,
        volume: f32,
    ) {
        let gen = self.shared.generation.fetch_add(1, Ordering::SeqCst) + 1;
        kill_active_pids_async(&self.shared.active_pids);
        self.shared.playing.store(true, Ordering::SeqCst);
        self.shared.ended.store(false, Ordering::SeqCst);
        self.shared
            .position_ms
            .store((start_secs * 1000.0) as u64, Ordering::SeqCst);

        if let Ok(mut guard) = self.sink.lock() {
            if let Some(s) = guard.take() {
                s.stop();
            }
            if info.has_audio {
                if let Some(ref handle) = self.audio_handle {
                    if let Ok(new_sink) = Sink::try_new(handle) {
                        new_sink.set_volume(volume);
                        *guard = Some(Arc::new(new_sink));
                    }
                }
            }
        }

        if info.width > 0 && info.height > 0 {
            let (dec_w, dec_h) = compute_decode_size(info.width, info.height, 1280);
            let frame_bytes = (dec_w * dec_h * 4) as usize;
            let fps = info.fps.max(1.0);
            let shared_v = Arc::clone(&self.shared);
            let path_v = path.clone();

            thread::spawn(move || {
                let mut cmd = Command::new("ffmpeg");
                cmd.args(["-hide_banner", "-loglevel", "error", "-ss"])
                    .arg(format!("{start_secs:.3}"))
                    .arg("-i")
                    .arg(&path_v)
                    .args([
                        "-vf",
                        &format!("scale={dec_w}:{dec_h},format=bgra"),
                        "-f",
                        "rawvideo",
                        "-pix_fmt",
                        "bgra",
                        "-",
                    ])
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null());
                #[cfg(windows)]
                cmd.creation_flags(CREATE_NO_WINDOW);

                let Ok(mut child) = cmd.spawn() else {
                    return;
                };
                let pid = child.id();
                register_pid(&shared_v.active_pids, pid);
                let Some(mut stdout) = child.stdout.take() else {
                    let _ = child.kill();
                    let _ = child.wait();
                    unregister_pid(&shared_v.active_pids, pid);
                    return;
                };

                let mut buf = vec![0u8; frame_bytes];
                let frame_interval = Duration::from_secs_f64(1.0 / (fps * speed));
                let mut next_frame_at = Instant::now();
                let mut frame_idx = 0u64;

                loop {
                    if shared_v.generation.load(Ordering::SeqCst) != gen {
                        break;
                    }
                    while !shared_v.playing.load(Ordering::SeqCst) {
                        if shared_v.generation.load(Ordering::SeqCst) != gen {
                            let _ = child.kill();
                            let _ = child.wait();
                            unregister_pid(&shared_v.active_pids, pid);
                            return;
                        }
                        thread::sleep(Duration::from_millis(25));
                        next_frame_at = Instant::now();
                    }

                    if stdout.read_exact(&mut buf).is_err() {
                        if shared_v.generation.load(Ordering::SeqCst) == gen {
                            shared_v.ended.store(true, Ordering::SeqCst);
                            shared_v.playing.store(false, Ordering::SeqCst);
                        }
                        break;
                    }

                    for px in buf.chunks_exact_mut(4) {
                        px[3] = 255;
                    }

                    let now = Instant::now();
                    if next_frame_at > now {
                        thread::sleep(next_frame_at - now);
                    }
                    next_frame_at = Instant::now() + frame_interval;

                    if let Some(rgba) = RgbaImage::from_raw(dec_w, dec_h, buf.clone()) {
                        let render_img = Arc::new(RenderImage::new(vec![Frame::new(rgba)]));
                        if let Ok(mut f) = shared_v.frame.lock() {
                            *f = Some(render_img);
                        }
                        shared_v.frame_dirty.store(true, Ordering::Release);
                    }

                    frame_idx += 1;
                    if shared_v.generation.load(Ordering::SeqCst) == gen {
                        let elapsed_secs = start_secs + (frame_idx as f64 / fps);
                        shared_v
                            .position_ms
                            .store((elapsed_secs * 1000.0) as u64, Ordering::Relaxed);
                    }
                }

                let _ = child.kill();
                let _ = child.wait();
                unregister_pid(&shared_v.active_pids, pid);
            });
        }

        if info.width == 0 || info.height == 0 {
            let shared_clock = Arc::clone(&self.shared);
            let total_dur = info.duration;
            thread::spawn(move || {
                let mut elapsed = start_secs;
                let mut last_tick = Instant::now();
                loop {
                    if shared_clock.generation.load(Ordering::SeqCst) != gen {
                        break;
                    }
                    thread::sleep(Duration::from_millis(80));
                    let now = Instant::now();
                    if shared_clock.playing.load(Ordering::SeqCst)
                        && shared_clock.generation.load(Ordering::SeqCst) == gen
                    {
                        elapsed += now.duration_since(last_tick).as_secs_f64() * speed;
                        if total_dur > 0.0 && elapsed >= total_dur {
                            elapsed = total_dur;
                        }
                        if shared_clock.generation.load(Ordering::SeqCst) == gen {
                            shared_clock
                                .position_ms
                                .store((elapsed * 1000.0) as u64, Ordering::Relaxed);
                        }
                    }
                    last_tick = now;
                }
            });
        }

        if info.has_audio {
            let shared_a = Arc::clone(&self.shared);
            let sink_a = Arc::clone(&self.sink);
            let path_a = path;
            let is_audio_only = info.width == 0 || info.height == 0;
            thread::spawn(move || {
                let mut cmd = Command::new("ffmpeg");
                cmd.args(["-hide_banner", "-loglevel", "error", "-ss"])
                    .arg(format!("{start_secs:.3}"))
                    .arg("-i")
                    .arg(&path_a)
                    .arg("-vn");
                if (speed - 1.0).abs() > 0.01 {
                    cmd.args(["-filter:a", &format!("atempo={speed:.2}")]);
                }
                cmd.args(["-f", "s16le", "-ac", "2", "-ar", "48000", "-"])
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null());
                #[cfg(windows)]
                cmd.creation_flags(CREATE_NO_WINDOW);

                let Ok(mut child) = cmd.spawn() else {
                    return;
                };
                let pid = child.id();
                register_pid(&shared_a.active_pids, pid);
                let Some(mut stdout) = child.stdout.take() else {
                    let _ = child.kill();
                    let _ = child.wait();
                    unregister_pid(&shared_a.active_pids, pid);
                    return;
                };

                let mut raw = vec![0u8; 48000 * 2 * 2 / 5];
                loop {
                    if shared_a.generation.load(Ordering::SeqCst) != gen {
                        break;
                    }
                    let Ok(n) = stdout.read(&mut raw) else {
                        break;
                    };
                    if n == 0 {
                        if is_audio_only {
                            let active_sink = sink_a
                                .lock()
                                .ok()
                                .and_then(|guard| guard.as_ref().map(Arc::clone));
                            if let Some(s) = active_sink {
                                while !s.empty() && shared_a.generation.load(Ordering::SeqCst) == gen {
                                    thread::sleep(Duration::from_millis(50));
                                }
                            }
                            if shared_a.generation.load(Ordering::SeqCst) == gen {
                                shared_a.ended.store(true, Ordering::SeqCst);
                                shared_a.playing.store(false, Ordering::SeqCst);
                            }
                        }
                        break;
                    }
                    let sample_count = n / 2;
                    let mut samples = Vec::with_capacity(sample_count);
                    for chunk in raw[..sample_count * 2].chunks_exact(2) {
                        samples.push(i16::from_le_bytes([chunk[0], chunk[1]]));
                    }
                    let active_sink = sink_a
                        .lock()
                        .ok()
                        .and_then(|guard| guard.as_ref().map(Arc::clone));
                    if let Some(s) = active_sink {
                        while s.len() > 8 && shared_a.generation.load(Ordering::SeqCst) == gen {
                            thread::sleep(Duration::from_millis(15));
                        }
                        if shared_a.generation.load(Ordering::SeqCst) != gen {
                            break;
                        }
                        s.append(SamplesBuffer::new(2, 48000, samples));
                    }
                }
                let _ = child.kill();
                let _ = child.wait();
                unregister_pid(&shared_a.active_pids, pid);
            });
        }
    }

    pub fn save_snapshot(&self, out_dir: &Path) -> Result<PathBuf> {
        let guard = self
            .shared
            .frame
            .lock()
            .map_err(|_| anyhow!("Error de lock en frame"))?;
        let frame = guard
            .as_ref()
            .ok_or_else(|| anyhow!("No hay frame activo para capturar"))?;
        let sz = frame.size(0);
        let w = sz.width.0 as u32;
        let h = sz.height.0 as u32;
        let raw = frame
            .as_bytes(0)
            .ok_or_else(|| anyhow!("No hay bytes en el frame"))?;
        let mut rgba_bytes = raw.to_vec();
        for px in rgba_bytes.chunks_exact_mut(4) {
            px.swap(0, 2);
        }
        let img = RgbaImage::from_raw(w, h, rgba_bytes)
            .ok_or_else(|| anyhow!("Buffer de imagen invalido"))?;
        fs::create_dir_all(out_dir)?;
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let out = out_dir.join(format!("kinoplay_snap_{ts}.png"));
        img.save(&out)?;
        Ok(out)
    }
}

impl Drop for MediaEngine {
    fn drop(&mut self) {
        self.stop();
    }
}

fn register_pid(pids: &Mutex<Vec<u32>>, pid: u32) {
    if let Ok(mut guard) = pids.lock() {
        if !guard.contains(&pid) {
            guard.push(pid);
        }
    }
}

fn unregister_pid(pids: &Mutex<Vec<u32>>, pid: u32) {
    if let Ok(mut guard) = pids.lock() {
        guard.retain(|&p| p != pid);
    }
}

fn kill_active_pids_async(pids: &Mutex<Vec<u32>>) {
    let to_kill: Vec<u32> = if let Ok(mut guard) = pids.lock() {
        std::mem::take(&mut *guard)
    } else {
        return;
    };
    if to_kill.is_empty() {
        return;
    }
    thread::spawn(move || {
        for pid in to_kill {
            let mut cmd = Command::new("taskkill");
            cmd.args(["/F", "/T", "/PID", &pid.to_string()])
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            #[cfg(windows)]
            cmd.creation_flags(CREATE_NO_WINDOW);
            let _ = cmd.status();
        }
    });
}

fn compute_decode_size(w: u32, h: u32, max_w: u32) -> (u32, u32) {
    if w == 0 || h == 0 {
        return (1280, 720);
    }
    if w <= max_w {
        return (w & !1, h & !1);
    }
    let scale = max_w as f64 / w as f64;
    let nw = max_w & !1;
    let nh = ((h as f64 * scale).round() as u32).max(2) & !1;
    (nw, nh)
}

#[derive(Debug, Clone, Deserialize)]
pub struct HostLookColors {
    pub accent: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HostLookSnapshot {
    pub theme: Option<String>,
    pub language: Option<String>,
    pub accent: Option<String>,
    pub material: Option<String>,
    pub colors: Option<HostLookColors>,
}

pub fn resolve_look_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("RUSTYFILES_LOOK") {
        let pb = PathBuf::from(p);
        if !pb.as_os_str().is_empty() {
            return Some(pb);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent2) = exe.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
            let candidate = parent2.join("look.json");
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    None
}

pub fn read_host_look(path: &Path) -> Option<HostLookSnapshot> {
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<HostLookSnapshot>(&raw).ok()
}

fn parse_hex_rgb(raw: &str) -> Option<u32> {
    let hex = raw.trim().trim_start_matches('#');
    if hex.len() >= 6 {
        u32::from_str_radix(&hex[..6], 16).ok()
    } else {
        None
    }
}

pub fn map_supported_language(raw: &str) -> String {
    let lower = raw.trim().to_ascii_lowercase();
    let code = lower.split(['-', '_']).next().unwrap_or("en");
    match code {
        "es" | "en" | "fr" => code.to_string(),
        "pt" => "pt-BR".to_string(),
        _ => "en".to_string(),
    }
}

pub fn apply_host_look_to_config(cfg: &mut PlayerConfig, snap: &HostLookSnapshot) -> bool {
    let mut changed = false;
    let is_black = snap.theme.as_deref() == Some("black");

    if let Some(theme) = snap.theme.as_deref() {
        let mapped = match theme {
            "light" => "light",
            "dark" | "black" => "dark",
            "system" => "system",
            _ => "system",
        };
        if cfg.theme_mode != mapped {
            cfg.theme_mode = mapped.to_string();
            changed = true;
        }
    }

    if is_black {
        if cfg.bg_style != "solid" {
            cfg.bg_style = "solid".to_string();
            changed = true;
        }
        if cfg.bg_color != 0x050505 {
            cfg.bg_color = 0x050505;
            changed = true;
        }
    } else if let Some(material) = snap.material.as_deref() {
        let mapped_style = match material {
            "solid" => "solid",
            "glass" | "acrylic" | "mica" | "mica_alt" => "blurred",
            _ => "blurred",
        };
        if cfg.bg_style != mapped_style {
            cfg.bg_style = mapped_style.to_string();
            changed = true;
        }
        if cfg.bg_color != 0 {
            cfg.bg_color = 0;
            changed = true;
        }
    }

    let accent_str = snap
        .accent
        .as_deref()
        .or_else(|| snap.colors.as_ref().and_then(|c| c.accent.as_deref()));
    if let Some(acc) = accent_str.and_then(parse_hex_rgb) {
        if cfg.accent_color != acc {
            cfg.accent_color = acc;
            changed = true;
        }
    }

    if let Some(lang) = snap.language.as_deref() {
        let mapped_lang = map_supported_language(lang);
        if cfg.language != mapped_lang {
            cfg.language = mapped_lang;
            changed = true;
        }
    }

    changed
}
