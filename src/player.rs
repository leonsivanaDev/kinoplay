use crate::i18n::text as tr;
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
}

fn default_solid_color() -> u32 {
    0x12151e
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerConfig {
    pub folders: Vec<String>,
    pub language: String,
    pub grid_size: String,
    pub sidebar_expanded: bool,
    pub bg_style: String,
    pub glass_opacity: u8,
    pub sort_mode: String,
    #[serde(default = "default_solid_color")]
    pub solid_color: u32,
    #[serde(default)]
    pub associations_registered: bool,
}

impl Default for PlayerConfig {
    fn default() -> Self {
        Self {
            folders: Vec::new(),
            language: "system".to_string(),
            grid_size: "medium".to_string(),
            sidebar_expanded: true,
            bg_style: "blurred".to_string(),
            glass_opacity: 85,
            sort_mode: "date_desc".to_string(),
            solid_color: default_solid_color(),
            associations_registered: false,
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
            return tr("Hoy", "오늘").to_string();
        }
        let diff_days = now_days - mod_days;
        if diff_days == 1 {
            return tr("Ayer", "어제").to_string();
        }
        if diff_days <= 7 {
            return tr("Esta semana", "이번 주").to_string();
        }
        let (now_year, now_month, _) = civil_from_days(now_days);
        let (mod_year, mod_month, _) = civil_from_days(mod_days);
        if now_year == mod_year && now_month == mod_month {
            return tr("Este mes", "이번 달").to_string();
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
            _ => tr("Otros", "기타"),
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Playlist {
    pub name: String,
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

    let mut width = 0u32;
    let mut height = 0u32;
    let mut fps = 30.0f64;
    let mut codec = "AUDIO".to_string();
    let mut has_audio = false;

    if let Some(streams) = val.get("streams").and_then(|s| s.as_array()) {
        for s in streams {
            match s.get("codec_type").and_then(|t| t.as_str()) {
                Some("video") => {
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

pub fn ensure_thumbnail_sync(video_path: &Path) -> Option<PathBuf> {
    let out = thumb_cache_path(video_path);
    if out.exists() {
        return Some(out);
    }
    let _ = fs::create_dir_all(out.parent()?);
    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-y", "-hide_banner", "-loglevel", "error", "-ss", "3", "-i"])
        .arg(video_path)
        .args([
            "-vframes",
            "1",
            "-vf",
            "scale=320:180:force_original_aspect_ratio=increase,crop=320:180",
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

const MAX_SCAN_DEPTH: usize = 4;

const VIDEO_EXTENSIONS: &[&str] = &[
    "mp4", "mkv", "webm", "mov", "avi", "flv", "wmv", "ts", "m4v", "3gp", "mpg", "mpeg", "vob",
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
            return Err(anyhow!(crate::localized_format!("reg.exe failed for {:?}", "reg.exe 실행 실패: {:?}", args)));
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
        tr("KinoPlay Media", "KinoPlay 미디어"),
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
        tr("Reproductor multimedia ligero para Windows", "Windows용 경량 미디어 플레이어"),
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
        let thumb_path = if !is_audio && cached.exists() {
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
                    let elapsed_secs = start_secs + (frame_idx as f64 / fps);
                    shared_v
                        .position_ms
                        .store((elapsed_secs * 1000.0) as u64, Ordering::Relaxed);
                }

                let _ = child.kill();
                let _ = child.wait();
                unregister_pid(&shared_v.active_pids, pid);
            });
        }

        if info.has_audio {
            let shared_a = Arc::clone(&self.shared);
            let sink_a = Arc::clone(&self.sink);
            let path_a = path;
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
            .map_err(|_| anyhow!(tr("Error de lock en frame", "프레임 잠금 오류")))?;
        let frame = guard
            .as_ref()
            .ok_or_else(|| anyhow!(tr("No hay frame activo para capturar", "캡처할 활성 프레임이 없습니다")))?;
        let sz = frame.size(0);
        let w = sz.width.0 as u32;
        let h = sz.height.0 as u32;
        let raw = frame
            .as_bytes(0)
            .ok_or_else(|| anyhow!(tr("No hay bytes en el frame", "프레임 데이터가 없습니다")))?;
        let mut rgba_bytes = raw.to_vec();
        for px in rgba_bytes.chunks_exact_mut(4) {
            px.swap(0, 2);
        }
        let img = RgbaImage::from_raw(w, h, rgba_bytes)
            .ok_or_else(|| anyhow!(tr("Buffer de imagen invalido", "잘못된 이미지 버퍼")))?;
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


#[cfg(test)]
mod localization_tests {
    use super::*;

    #[test]
    fn older_configuration_defaults_to_system_language() {
        let config: PlayerConfig = serde_json::from_str(r#"{"grid_size":"large","glass_opacity":65}"#).unwrap();
        assert_eq!(config.language, "system");
        assert_eq!(config.grid_size, "large");
        assert_eq!(config.glass_opacity, 65);
    }

    #[test]
    fn explicit_korean_setting_round_trips() {
        let config = PlayerConfig {
            language: "ko".into(),
            ..PlayerConfig::default()
        };
        let json = serde_json::to_string(&config).unwrap();
        let saved: PlayerConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(saved.language, "ko");
    }
}
