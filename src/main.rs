#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod player;
mod theme;
mod ui_library;
mod ui_onboarding;
mod ui_player;
mod ui_playlists_folders;
mod ui_settings;

use assets::PlayerAssets;
use theme::{resolve_theme_custom, ThemeColors};
use gpui::{
    div, point, prelude::*, px, rgba, svg, App, AppContext, Application, Bounds, Context,
    KeyDownEvent, Render, SharedString, Size, TitlebarOptions, Window,
    WindowBackgroundAppearance, WindowBounds, WindowControlArea, WindowOptions,
};
use player::{
    apply_host_look_to_config, compute_verification_report, ensure_thumbnail_sync,
    load_library_cache, load_playlists, load_sidecar_subtitles, map_supported_language,
    probe_media, read_host_look, register_windows_file_associations, resolve_look_path,
    save_library_cache, save_playlists, scan_media_library_with_config, snapshots_dir,
    sort_media_entries, unregister_windows_file_associations, MediaEngine, MediaEntry, MediaInfo,
    PlayerConfig, Playlist, RecentProgress, SubtitleCue, VerificationReport,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver};
use std::thread;
use std::time::{Duration, Instant, UNIX_EPOCH};

#[derive(PartialEq, Eq, Clone, Copy)]
pub(crate) enum NavSection {
    Home,
    Videos,
    Music,
    Folders,
    Playlists,
    Favorites,
    Settings,
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub(crate) enum ViewMode {
    Onboarding,
    Library,
    Player,
}

pub(crate) struct KinoPlayApp {
    pub(crate) engine: MediaEngine,
    pub(crate) config: PlayerConfig,
    pub(crate) mode: ViewMode,
    pub(crate) section: NavSection,
    pub(crate) search_query: String,
    pub(crate) search_focused: bool,
    pub(crate) new_playlist_name: String,
    pub(crate) playlist_input_focused: bool,
    pub(crate) playlists: Vec<Playlist>,
    pub(crate) selected_playlist_idx: usize,
    pub(crate) library: Vec<MediaEntry>,
    pub(crate) queue: Vec<MediaEntry>,
    pub(crate) current_path: Option<PathBuf>,
    pub(crate) current_cover_path: Option<PathBuf>,
    pub(crate) info: MediaInfo,
    pub(crate) subtitles: Vec<SubtitleCue>,
    pub(crate) subtitles_enabled: bool,
    pub(crate) show_queue_drawer: bool,
    pub(crate) show_properties: bool,
    pub(crate) show_audio_cc_popover: bool,
    pub(crate) paused: bool,
    pub(crate) muted: bool,
    pub(crate) loop_video: bool,
    pub(crate) shuffle_mode: bool,
    pub(crate) volume: f32,
    pub(crate) speed: f64,
    pub(crate) is_scrubbing: bool,
    pub(crate) scrub_secs: f64,
    pub(crate) disc_angle: f32,
    pub(crate) disc_pulse: f32,
    pub(crate) video_period_filter: String,
    pub(crate) video_res_filter: String,
    pub(crate) video_group_by_date: bool,
    pub(crate) music_filter: String,
    pub(crate) fav_filter: String,
    pub(crate) selected_folder_idx: usize,
    pub(crate) current_folder_path: Option<PathBuf>,
    pub(crate) queue_from_playlist: bool,
    pub(crate) playlist_editor_open: bool,
    pub(crate) editing_playlist_idx: Option<usize>,
    pub(crate) pl_draft_name: String,
    pub(crate) pl_draft_desc: String,
    pub(crate) pl_draft_kind: String,
    pub(crate) pl_draft_items: Vec<String>,
    pub(crate) pl_lib_filter: String,
    pub(crate) pl_lib_search: String,
    pub(crate) pl_focus_field: u8,
    pub(crate) onboarding_step: u8,
    pub(crate) last_seek_hold: Option<(f64, Instant)>,
    pub(crate) status_text: String,
    pub(crate) is_scanning: bool,
    pub(crate) verification: VerificationReport,
    pub(crate) scan_rx: Receiver<(Vec<MediaEntry>, bool)>,
    pub(crate) thumb_rx: Receiver<(PathBuf, PathBuf)>,
    pub(crate) last_mouse_move: Instant,
    pub(crate) controls_visible: bool,
    pub(crate) show_support_dialog: bool,
    pub(crate) support_copied: bool,
}

impl KinoPlayApp {
    fn new(initial_files: Vec<PathBuf>, config: PlayerConfig, cx: &mut Context<Self>) -> Self {
        let mut cached = load_library_cache();
        sort_media_entries(&mut cached, &config.sort_mode);
        let playlists = load_playlists();
        let verification = compute_verification_report(&cached, &config);

        let (scan_tx, scan_rx) = channel();
        let mut cfg_bg = config.clone();
        thread::spawn(move || {
            let mut assoc_now = false;
            if register_windows_file_associations().is_ok() && !cfg_bg.associations_registered {
                cfg_bg.associations_registered = true;
                let _ = cfg_bg.save();
                assoc_now = true;
            }
            let mut lib = scan_media_library_with_config(&cfg_bg);
            sort_media_entries(&mut lib, &cfg_bg.sort_mode);
            let _ = scan_tx.send((lib, assoc_now));
        });

        let (tx, thumb_rx) = channel();
        if !cached.is_empty() {
            Self::spawn_thumb_loader(&cached, tx);
        }

        let initial_mode = if !initial_files.is_empty() {
            ViewMode::Player
        } else if !config.onboarding_completed {
            ViewMode::Onboarding
        } else {
            ViewMode::Library
        };

        let mut app = Self {
            engine: MediaEngine::new(),
            config,
            mode: initial_mode,
            section: NavSection::Home,
            search_query: String::new(),
            search_focused: false,
            new_playlist_name: String::new(),
            playlist_input_focused: false,
            playlists,
            selected_playlist_idx: 0,
            library: cached,
            queue: Vec::new(),
            current_path: None,
            current_cover_path: None,
            info: MediaInfo::default(),
            subtitles: Vec::new(),
            subtitles_enabled: true,
            show_queue_drawer: false,
            show_properties: false,
            show_audio_cc_popover: false,
            paused: true,
            muted: false,
            loop_video: false,
            shuffle_mode: false,
            volume: 0.85,
            speed: 1.0,
            is_scrubbing: false,
            scrub_secs: 0.0,
            disc_angle: 0.0,
            disc_pulse: 0.0,
            video_period_filter: "all".to_string(),
            video_res_filter: "all".to_string(),
            video_group_by_date: true,
            music_filter: "albums".to_string(),
            fav_filter: "all".to_string(),
            selected_folder_idx: 0,
            current_folder_path: None,
            queue_from_playlist: false,
            playlist_editor_open: false,
            editing_playlist_idx: None,
            pl_draft_name: String::new(),
            pl_draft_desc: String::new(),
            pl_draft_kind: "mixed".to_string(),
            pl_draft_items: Vec::new(),
            pl_lib_filter: "all".to_string(),
            pl_lib_search: String::new(),
            pl_focus_field: 0,
            onboarding_step: 1,
            last_seek_hold: None,
            status_text: "Biblioteca lista".into(),
            is_scanning: true,
            verification,
            scan_rx,
            thumb_rx,
            last_mouse_move: Instant::now(),
            controls_visible: true,
            show_support_dialog: false,
            support_copied: false,
        };

        if initial_files.len() > 1 {
            let entries: Vec<MediaEntry> = initial_files
                .iter()
                .filter(|p| p.exists())
                .map(|p| Self::make_entry_for_path(p))
                .collect();
            if let Some(first) = entries.first().map(|m| m.path.clone()) {
                app.queue = entries;
                app.queue_from_playlist = true;
                app.show_queue_drawer = true;
                app.open_media(first, true);
            }
        } else if let Some(p) = initial_files.into_iter().next() {
            app.open_media(p, true);
        }

        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let mut last_ui_tick = Instant::now();
            let mut last_look_check = Instant::now();
            let look_path = resolve_look_path();
            let mut last_look_mtime = look_path
                .as_ref()
                .and_then(|p| std::fs::metadata(p).ok())
                .and_then(|m| m.modified().ok());
            loop {
                cx.background_executor().timer(Duration::from_millis(16)).await;
                let look_changed_snap = if last_look_check.elapsed() >= Duration::from_secs(1) {
                    last_look_check = Instant::now();
                    if let Some(ref lp) = look_path {
                        let cur_mtime = std::fs::metadata(lp).ok().and_then(|m| m.modified().ok());
                        if cur_mtime != last_look_mtime {
                            last_look_mtime = cur_mtime;
                            read_host_look(lp)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                };
                let res = this.update(cx, |app, cx| {
                    let mut dirty = false;
                    if let Some(ref snap) = look_changed_snap {
                        if app.config.follow_host_look
                            && apply_host_look_to_config(&mut app.config, snap)
                        {
                            dirty = true;
                        }
                    }
                    while let Ok((mut scanned, assoc_now)) = app.scan_rx.try_recv() {
                        if assoc_now {
                            app.config.associations_registered = true;
                        }
                        sort_media_entries(&mut scanned, &app.config.sort_mode);
                        save_library_cache(&scanned);
                        let (tx, rx) = channel();
                        Self::spawn_thumb_loader(&scanned, tx);
                        app.thumb_rx = rx;
                        app.status_text = format!("Biblioteca lista: {} elementos", scanned.len());
                        app.library = scanned;
                        if let Some(ref cur) = app.current_path {
                            if !app.library.iter().any(|m| &m.path == cur) {
                                app.library.insert(0, Self::make_entry_for_path(cur));
                            }
                        }
                        app.verification = compute_verification_report(&app.library, &app.config);
                        app.is_scanning = false;
                        dirty = true;
                    }
                    while let Ok((vid, thumb)) = app.thumb_rx.try_recv() {
                        if app.current_path.as_ref() == Some(&vid) {
                            app.current_cover_path = Some(thumb.clone());
                        }
                        if let Some(item) = app.library.iter_mut().find(|m| m.path == vid) {
                            item.thumb_path = Some(thumb);
                            app.verification.missing_covers_count =
                                app.library.iter().filter(|m| m.thumb_path.is_none()).count();
                            dirty = true;
                        }
                    }
                    if app.engine.shared.frame_dirty.swap(false, Ordering::AcqRel) {
                        dirty = true;
                    }
                    if app.disc_pulse > 0.001 {
                        app.disc_pulse = (app.disc_pulse - 0.12).max(0.0);
                        dirty = true;
                    }
                    let is_audio_playing = !app.paused
                        && app.current_path.is_some()
                        && app.info.width == 0;
                    if is_audio_playing {
                        app.disc_angle = (app.disc_angle + 0.004) % 1.0;
                        if app.mode == ViewMode::Player {
                            dirty = true;
                        }
                    }
                    if !app.paused
                        && app.current_path.is_some()
                        && last_ui_tick.elapsed() >= Duration::from_millis(180)
                    {
                        last_ui_tick = Instant::now();
                        dirty = true;
                    }
                    if app.engine.shared.ended.swap(false, Ordering::SeqCst) {
                        dirty = true;
                        if app.loop_video {
                            if let Some(p) = app.current_path.clone() {
                                app.open_media(p, false);
                            }
                        } else if app.config.continuous_play {
                            app.play_next();
                        } else {
                            app.paused = true;
                        }
                    }
                    if app.mode == ViewMode::Player
                        && app.config.auto_hide_controls
                        && app.info.width > 0
                        && !app.paused
                        && !app.show_queue_drawer
                        && !app.show_properties
                        && !app.show_audio_cc_popover
                        && app.controls_visible
                        && app.last_mouse_move.elapsed() >= Duration::from_millis(2800)
                    {
                        app.controls_visible = false;
                        dirty = true;
                    }
                    if dirty {
                        cx.notify();
                    }
                });
                if res.is_err() {
                    break;
                }
            }
        })
        .detach();

        app
    }

    pub(crate) fn spawn_thumb_loader(
        library: &[MediaEntry],
        tx: std::sync::mpsc::Sender<(PathBuf, PathBuf)>,
    ) {
        let paths_for_thumbs: Vec<PathBuf> = library
            .iter()
            .filter(|m| m.thumb_path.is_none())
            .map(|m| m.path.clone())
            .collect();
        if !paths_for_thumbs.is_empty() {
            thread::spawn(move || {
                for p in paths_for_thumbs {
                    if let Some(t) = ensure_thumbnail_sync(&p) {
                        let _ = tx.send((p, t));
                    }
                }
            });
        }
    }

    pub(crate) fn rescan_library(&mut self) {
        let (scan_tx, scan_rx) = channel();
        let cfg_bg = self.config.clone();
        self.scan_rx = scan_rx;
        self.is_scanning = true;
        self.status_text = "Escaneando biblioteca...".into();
        thread::spawn(move || {
            let mut lib = scan_media_library_with_config(&cfg_bg);
            sort_media_entries(&mut lib, &cfg_bg.sort_mode);
            let _ = scan_tx.send((lib, false));
        });
    }

    fn make_entry_for_path(path: &Path) -> MediaEntry {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("media")
            .to_string();
        let meta = std::fs::metadata(path).ok();
        let size_mb = meta
            .as_ref()
            .map(|m| m.len() as f64 / (1024.0 * 1024.0))
            .unwrap_or(0.0);
        let modified_secs = meta
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let is_audio = player::is_audio_path(path);
        MediaEntry {
            path: path.to_path_buf(),
            name,
            is_audio,
            thumb_path: ensure_thumbnail_sync(path),
            size_mb,
            modified_secs,
            duration_secs: 0.0,
            artist: String::new(),
            resolution: if is_audio {
                "Audio".to_string()
            } else {
                "Video".to_string()
            },
        }
    }

    pub(crate) fn open_media(&mut self, path: PathBuf, enter_player: bool) {
        if !path.exists() {
            self.status_text = format!("No encontrado: {}", path.display());
            return;
        }
        if !self.library.iter().any(|m| m.path == path) {
            let entry = Self::make_entry_for_path(&path);
            self.library.insert(0, entry);
        } else if let Some(item) = self.library.iter_mut().find(|m| m.path == path) {
            if item.thumb_path.is_none() {
                item.thumb_path = ensure_thumbnail_sync(&path);
            }
        }
        if !self.queue_from_playlist || !self.queue.iter().any(|m| m.path == path) {
            self.queue_from_playlist = false;
            if let Some(found) = self.library.iter().find(|m| m.path == path).cloned() {
                self.queue = vec![found];
            } else {
                self.queue = vec![Self::make_entry_for_path(&path)];
            }
        }

        match probe_media(&path) {
            Ok(info) => {
                if let Some(item) = self.library.iter_mut().find(|m| m.path == path) {
                    item.duration_secs = info.duration;
                    if !info.artist.is_empty() {
                        item.artist = info.artist.clone();
                    }
                    if info.height >= 2160 {
                        item.resolution = "4K".to_string();
                    } else if info.height >= 1080 {
                        item.resolution = "1080p".to_string();
                    } else if info.height > 0 {
                        item.resolution = format!("{}p", info.height);
                    } else {
                        item.resolution = info.codec.clone();
                    }
                }
                self.subtitles = load_sidecar_subtitles(&path);
                self.info = info.clone();
                self.current_path = Some(path.clone());
                self.current_cover_path = ensure_thumbnail_sync(&path);
                self.paused = false;
                self.last_mouse_move = Instant::now();
                self.controls_visible = true;
                if enter_player {
                    self.mode = ViewMode::Player;
                }
                let p_str = path.to_string_lossy().to_string();
                self.config.recent_progress.retain(|r| r.path != p_str);
                self.config.recent_progress.insert(
                    0,
                    RecentProgress {
                        path: p_str,
                        position_secs: 0.0,
                        duration_secs: info.duration,
                    },
                );
                self.config.recent_progress.truncate(6);
                let _ = self.config.save();

                let vol = if self.muted { 0.0 } else { self.volume };
                self.engine
                    .start_playback(path.clone(), info, 0.0, self.speed, vol);
                self.status_text = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Reproduciendo")
                    .to_string();
            }
            Err(e) => {
                self.status_text = format!("Error al abrir: {e}");
            }
        }
    }

    pub(crate) fn play_playlist(&mut self, pl: &Playlist) {
        let mut entries = Vec::new();
        for p_str in &pl.items {
            let pb = PathBuf::from(p_str);
            if pb.exists() {
                if let Some(found) = self.library.iter().find(|m| m.path == pb).cloned() {
                    entries.push(found);
                } else {
                    entries.push(Self::make_entry_for_path(&pb));
                }
            }
        }
        if let Some(first) = entries.first().map(|m| m.path.clone()) {
            self.queue = entries;
            self.queue_from_playlist = true;
            self.show_queue_drawer = true;
            self.open_media(first, true);
        }
    }

    pub(crate) fn up_next_items(&self) -> Vec<MediaEntry> {
        if !self.queue.is_empty() {
            return self.queue.clone();
        }
        let mut list = Vec::new();
        if let Some(ref cur) = self.current_path {
            if let Some(parent) = cur.parent() {
                list = self
                    .library
                    .iter()
                    .filter(|m| m.path.parent() == Some(parent))
                    .take(30)
                    .cloned()
                    .collect();
            }
        }
        list
    }

    pub(crate) fn play_folder(&mut self, dir: &Path) {
        let mut entries: Vec<MediaEntry> = self
            .library
            .iter()
            .filter(|m| m.path.parent() == Some(dir))
            .cloned()
            .collect();
        if entries.is_empty() {
            if let Ok(rd) = std::fs::read_dir(dir) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.is_file() {
                        let ext = p
                            .extension()
                            .and_then(|s| s.to_str())
                            .map(|s| s.to_ascii_lowercase())
                            .unwrap_or_default();
                        if matches!(
                            ext.as_str(),
                            "mp4"
                                | "mkv"
                                | "webm"
                                | "mov"
                                | "avi"
                                | "flv"
                                | "wmv"
                                | "m4v"
                                | "3gp"
                                | "mpg"
                                | "mpeg"
                                | "vob"
                                | "ogv"
                                | "mp3"
                                | "wav"
                                | "m4a"
                                | "ogg"
                                | "flac"
                                | "aac"
                                | "opus"
                                | "wma"
                                | "aiff"
                                | "alac"
                        ) {
                            entries.push(Self::make_entry_for_path(&p));
                        }
                    }
                }
            }
        }
        if let Some(first) = entries.first().map(|m| m.path.clone()) {
            self.queue = entries;
            self.queue_from_playlist = true;
            self.show_queue_drawer = true;
            self.open_media(first, true);
        }
    }

    pub(crate) fn seek_to(&mut self, target_secs: f64) {
        let Some(path) = self.current_path.clone() else {
            return;
        };
        let clamped = target_secs.clamp(0.0, self.info.duration.max(0.0));
        self.paused = false;
        self.last_mouse_move = Instant::now();
        self.controls_visible = true;
        self.last_seek_hold = Some((clamped, Instant::now()));
        let vol = if self.muted { 0.0 } else { self.volume };
        self.engine
            .start_playback(path, self.info.clone(), clamped, self.speed, vol);
    }

    pub(crate) fn save_recent_position(&mut self) {
        let Some(ref cur) = self.current_path else {
            return;
        };
        let p_str = cur.to_string_lossy().to_string();
        let pos = self.current_secs();
        if let Some(rp) = self.config.recent_progress.iter_mut().find(|r| r.path == p_str) {
            rp.position_secs = pos;
            rp.duration_secs = self.info.duration;
        }
        let _ = self.config.save();
    }

    pub(crate) fn toggle_pause(&mut self) {
        self.last_mouse_move = Instant::now();
        self.controls_visible = true;
        if self.current_path.is_none() {
            if let Some(first) = self.active_list().first().map(|m| m.path.clone()) {
                self.open_media(first, true);
            }
            return;
        }
        self.paused = !self.paused;
        self.disc_pulse = 1.0;
        self.engine.set_paused(self.paused);
        self.save_recent_position();
    }

    pub(crate) fn cycle_speed(&mut self) {
        let speeds = [1.0, 1.25, 1.5, 2.0, 0.5];
        let idx = speeds
            .iter()
            .position(|&s| (s - self.speed).abs() < 0.05)
            .unwrap_or(0);
        self.speed = speeds[(idx + 1) % speeds.len()];
        let pos = self.current_secs();
        self.seek_to(pos);
    }

    pub(crate) fn set_volume(&mut self, vol: f32) {
        self.volume = vol.clamp(0.0, 1.0);
        self.muted = self.volume <= 0.001;
        self.engine
            .set_volume(if self.muted { 0.0 } else { self.volume });
    }

    pub(crate) fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        self.engine
            .set_volume(if self.muted { 0.0 } else { self.volume });
    }

    pub(crate) fn active_list(&self) -> &[MediaEntry] {
        if !self.queue.is_empty() {
            &self.queue
        } else {
            &self.library
        }
    }

    pub(crate) fn play_next(&mut self) {
        let list = self.active_list();
        if list.is_empty() {
            return;
        }
        let idx = if self.shuffle_mode && list.len() > 1 {
            let secs = std::time::SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.subsec_nanos() as usize)
                .unwrap_or(1);
            secs % list.len()
        } else {
            self.current_path
                .as_ref()
                .and_then(|cur| list.iter().position(|m| &m.path == cur))
                .map(|i| (i + 1) % list.len())
                .unwrap_or(0)
        };
        let next = list[idx].path.clone();
        self.open_media(next, false);
    }

    pub(crate) fn play_prev(&mut self) {
        let list = self.active_list();
        if list.is_empty() {
            return;
        }
        let idx = self
            .current_path
            .as_ref()
            .and_then(|cur| list.iter().position(|m| &m.path == cur))
            .map(|i| if i == 0 { list.len() - 1 } else { i - 1 })
            .unwrap_or(0);
        let prev = list[idx].path.clone();
        self.open_media(prev, false);
    }

    pub(crate) fn current_secs(&self) -> f64 {
        if let Some((target, at)) = self.last_seek_hold {
            if at.elapsed() < Duration::from_millis(550) {
                return (target + at.elapsed().as_secs_f64() * self.speed)
                    .clamp(0.0, self.info.duration.max(target));
            }
        }
        (self.engine.shared.position_ms.load(Ordering::Relaxed) as f64) / 1000.0
    }

    pub(crate) fn toggle_current_favorite(&mut self) {
        let Some(ref p) = self.current_path else {
            return;
        };
        let s = p.to_string_lossy().to_string();
        if let Some(pos) = self.config.favorites.iter().position(|x| x == &s) {
            self.config.favorites.remove(pos);
        } else {
            self.config.favorites.push(s);
        }
        let _ = self.config.save();
    }

    pub(crate) fn toggle_current_bookmark(&mut self) {
        let Some(ref p) = self.current_path else {
            return;
        };
        let s = p.to_string_lossy().to_string();
        if let Some(pos) = self.config.bookmarks.iter().position(|x| x == &s) {
            self.config.bookmarks.remove(pos);
        } else {
            self.config.bookmarks.push(s);
        }
        let _ = self.config.save();
    }

    pub(crate) fn take_snapshot(&mut self) {
        let dir = snapshots_dir();
        if let Ok(path) = self.engine.save_snapshot(&dir) {
            self.status_text = format!("Captura guardada: {}", path.display());
        }
    }

    pub(crate) fn open_file_dialog(&mut self) {
        if let Some(file) = rfd::FileDialog::new()
            .add_filter(
                "Multimedia",
                &[
                    "mp4", "mkv", "webm", "mov", "avi", "flv", "wmv", "ts", "m4v", "3gp", "mpg",
                    "mpeg", "vob", "ogv", "mp3", "wav", "m4a", "ogg", "flac", "aac", "opus", "wma",
                    "aiff", "alac",
                ],
            )
            .pick_file()
        {
            self.open_media(file, true);
        }
    }

    pub(crate) fn add_folder_dialog(&mut self) {
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            let s = folder.to_string_lossy().to_string();
            if !self
                .config
                .folders
                .iter()
                .any(|f| f.eq_ignore_ascii_case(&s))
            {
                self.config.folders.push(s);
                let _ = self.config.save();
                self.rescan_library();
            }
        }
    }

    pub(crate) fn app_theme(&self) -> ThemeColors {
        resolve_theme_custom(
            &self.config.theme_mode,
            self.config.accent_color,
            self.config.bg_color,
            &self.config.bg_style,
            self.config.glass_opacity,
        )
    }

    pub(crate) fn save_window_state(&mut self, window: &Window) {
        let is_max = window.is_maximized();
        let b = window.bounds();
        self.config.window_maximized = is_max;
        if !is_max && !window.is_fullscreen() {
            let w: f32 = b.size.width.into();
            let h: f32 = b.size.height.into();
            if w >= 600.0 && h >= 400.0 {
                self.config.window_x = Some(b.origin.x.into());
                self.config.window_y = Some(b.origin.y.into());
                self.config.window_w = w;
                self.config.window_h = h;
            }
        }
        let _ = self.config.save();
    }

    pub(crate) fn render_window_controls(
        &self,
        prefix: &'static str,
        icon_color: gpui::Rgba,
        hover_bg: gpui::Rgba,
        window: &Window,
        _cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let is_max = window.is_maximized();
        div()
            .flex()
            .items_center()
            .gap_0p5()
            .child(
                div()
                    .id(SharedString::from(format!("{prefix}-min")))
                    .window_control_area(WindowControlArea::Min)
                    .cursor_pointer()
                    .w(px(30.0))
                    .h(px(26.0))
                    .rounded_md()
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(move |h| h.bg(hover_bg))
                    .child(
                        svg()
                            .path("icons/minimize.svg")
                            .size(px(12.0))
                            .text_color(icon_color),
                    ),
            )
            .child(
                div()
                    .id(SharedString::from(format!("{prefix}-max")))
                    .window_control_area(WindowControlArea::Max)
                    .cursor_pointer()
                    .w(px(30.0))
                    .h(px(26.0))
                    .rounded_md()
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(move |h| h.bg(hover_bg))
                    .child(
                        svg()
                            .path(if is_max {
                                "icons/restore.svg"
                            } else {
                                "icons/maximize.svg"
                            })
                            .size(px(12.0))
                            .text_color(icon_color),
                    ),
            )
            .child(
                div()
                    .id(SharedString::from(format!("{prefix}-close")))
                    .window_control_area(WindowControlArea::Close)
                    .cursor_pointer()
                    .w(px(30.0))
                    .h(px(26.0))
                    .rounded_md()
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(|h| h.bg(rgba(0xef4444cc)))
                    .child(
                        svg()
                            .path("icons/close.svg")
                            .size(px(12.0))
                            .text_color(icon_color),
                    ),
            )
    }
}

impl Render for KinoPlayApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("app-shell")
            .size_full()
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                let key = ev.keystroke.key.as_str();

                if this.search_focused || this.playlist_input_focused || this.pl_focus_field > 0 {
                    match key {
                        "escape" => {
                            this.show_support_dialog = false;
                            this.support_copied = false;
                            this.search_focused = false;
                            this.playlist_input_focused = false;
                            this.pl_focus_field = 0;
                        }
                        "backspace" => {
                            if this.search_focused {
                                this.search_query.pop();
                            } else if this.playlist_input_focused {
                                this.new_playlist_name.pop();
                            } else if this.pl_focus_field == 1 {
                                this.pl_draft_name.pop();
                            } else if this.pl_focus_field == 2 {
                                this.pl_draft_desc.pop();
                            } else if this.pl_focus_field == 3 {
                                this.pl_lib_search.pop();
                            }
                        }
                        "enter" => {
                            if this.playlist_input_focused && !this.new_playlist_name.trim().is_empty() {
                                let name = this.new_playlist_name.trim().to_string();
                                this.playlists.push(Playlist {
                                    name,
                                    description: String::new(),
                                    kind: "mixed".to_string(),
                                    items: Vec::new(),
                                });
                                this.selected_playlist_idx = this.playlists.len() - 1;
                                this.new_playlist_name.clear();
                                let _ = save_playlists(&this.playlists);
                            }
                            this.search_focused = false;
                            this.playlist_input_focused = false;
                            this.pl_focus_field = 0;
                        }
                        _ => {
                            if let Some(ch) = &ev.keystroke.key_char {
                                if !ev.keystroke.modifiers.control && !ev.keystroke.modifiers.alt {
                                    if this.search_focused {
                                        this.search_query.push_str(ch);
                                    } else if this.playlist_input_focused {
                                        this.new_playlist_name.push_str(ch);
                                    } else if this.pl_focus_field == 1 {
                                        this.pl_draft_name.push_str(ch);
                                    } else if this.pl_focus_field == 2 {
                                        this.pl_draft_desc.push_str(ch);
                                    } else if this.pl_focus_field == 3 {
                                        this.pl_lib_search.push_str(ch);
                                    }
                                }
                            }
                        }
                    }
                    cx.notify();
                    return;
                }

                if ev.keystroke.modifiers.control {
                    match key {
                        "o" => this.open_file_dialog(),
                        "f" => {
                            this.mode = ViewMode::Library;
                            this.search_focused = true;
                        }
                        _ => {}
                    }
                    cx.notify();
                    return;
                }

                match key {
                    "space" | "k" => this.toggle_pause(),
                    "left" => {
                        let p = (this.current_secs() - 5.0).max(0.0);
                        this.seek_to(p);
                    }
                    "right" => {
                        let p = this.current_secs() + 5.0;
                        this.seek_to(p);
                    }
                    "j" => {
                        let p = (this.current_secs() - 10.0).max(0.0);
                        this.seek_to(p);
                    }
                    "l" => {
                        let p = this.current_secs() + 10.0;
                        this.seek_to(p);
                    }
                    "up" => this.set_volume(this.volume + 0.1),
                    "down" => this.set_volume(this.volume - 0.1),
                    "m" => this.toggle_mute(),
                    "p" => {
                        if this.mode == ViewMode::Player {
                            this.show_queue_drawer = !this.show_queue_drawer;
                        }
                    }
                    "n" => this.play_next(),
                    "b" => this.play_prev(),
                    "s" => {
                        if this.info.width > 0 {
                            this.subtitles_enabled = !this.subtitles_enabled;
                        } else {
                            this.shuffle_mode = !this.shuffle_mode;
                        }
                    }
                    "r" => this.loop_video = !this.loop_video,
                    "escape" => {
                        if this.show_audio_cc_popover {
                            this.show_audio_cc_popover = false;
                        } else if this.show_properties {
                            this.show_properties = false;
                        } else if this.show_queue_drawer {
                            this.show_queue_drawer = false;
                        } else if window.is_fullscreen() {
                            window.toggle_fullscreen();
                        } else if this.mode == ViewMode::Player {
                            this.mode = ViewMode::Library;
                        }
                    }
                    _ => {}
                }
                cx.notify();
            }))
            .child(match self.mode {
                ViewMode::Onboarding => self.render_onboarding_mode(window, cx).into_any_element(),
                ViewMode::Library => self.render_library_mode(window, cx).into_any_element(),
                ViewMode::Player => self.render_player_mode(window, cx).into_any_element(),
            })
    }
}

pub(crate) fn truncate_name(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else {
        let truncated: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{truncated}…")
    }
}

pub(crate) fn format_time(secs: f64) -> String {
    let total = secs.max(0.0).floor() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

pub(crate) fn bg_appearance_from_style(style: &str) -> WindowBackgroundAppearance {
    match style {
        "transparent" => WindowBackgroundAppearance::Transparent,
        "blurred" => WindowBackgroundAppearance::Blurred,
        _ => WindowBackgroundAppearance::Opaque,
    }
}

fn parse_cli_args(args: &[String]) -> (Vec<PathBuf>, Option<String>, Option<String>) {
    let mut files = Vec::new();
    let mut cli_theme = None;
    let mut cli_lang = None;
    let mut i = 1;
    while i < args.len() {
        let arg = &args[i];
        if arg == "--theme" {
            if let Some(val) = args.get(i + 1) {
                cli_theme = Some(val.clone());
                i += 2;
                continue;
            }
        } else if let Some(val) = arg.strip_prefix("--theme=") {
            cli_theme = Some(val.to_string());
        } else if arg == "--lang" {
            if let Some(val) = args.get(i + 1) {
                cli_lang = Some(val.clone());
                i += 2;
                continue;
            }
        } else if let Some(val) = arg.strip_prefix("--lang=") {
            cli_lang = Some(val.to_string());
        } else if !arg.starts_with('-') {
            files.push(PathBuf::from(arg));
        }
        i += 1;
    }
    (files, cli_theme, cli_lang)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--uninstall") {
        let _ = unregister_windows_file_associations();
        return;
    }

    let (initial_files, cli_theme, cli_lang) = parse_cli_args(&args);
    let mut saved_cfg = PlayerConfig::load();
    if saved_cfg.follow_host_look {
        if let Some(snap) = resolve_look_path().as_deref().and_then(read_host_look) {
            apply_host_look_to_config(&mut saved_cfg, &snap);
        } else {
            if let Some(ref th) = cli_theme {
                match th.as_str() {
                    "light" => saved_cfg.theme_mode = "light".to_string(),
                    "dark" => saved_cfg.theme_mode = "dark".to_string(),
                    "black" => {
                        saved_cfg.theme_mode = "dark".to_string();
                        saved_cfg.bg_style = "solid".to_string();
                        saved_cfg.bg_color = 0x050505;
                    }
                    "system" => saved_cfg.theme_mode = "system".to_string(),
                    _ => {}
                }
            }
            if let Some(ref lg) = cli_lang {
                if lg != "system" {
                    saved_cfg.language = map_supported_language(lg);
                }
            }
        }
    }
    let cfg_for_app = saved_cfg.clone();

    Application::with_platform(gpui_platform::current_platform(false))
        .with_assets(PlayerAssets)
        .run(move |cx: &mut App| {
            let win_size = Size::new(
                px(saved_cfg.window_w.max(840.0)),
                px(saved_cfg.window_h.max(560.0)),
            );
            let bounds = match (saved_cfg.window_x, saved_cfg.window_y) {
                (Some(x), Some(y)) => Bounds::new(point(px(x), px(y)), win_size),
                _ => Bounds::centered(None, win_size, cx),
            };
            let win_bounds = if saved_cfg.window_maximized {
                WindowBounds::Maximized(bounds)
            } else {
                WindowBounds::Windowed(bounds)
            };
            let open_task = cx.open_window(
                WindowOptions {
                    window_bounds: Some(win_bounds),
                    window_background: bg_appearance_from_style(&saved_cfg.bg_style),
                    titlebar: Some(TitlebarOptions {
                        title: Some("KinoPlay".into()),
                        appears_transparent: true,
                        ..Default::default()
                    }),
                    focus: true,
                    show: true,
                    ..Default::default()
                },
                move |window, cx| {
                    let entity =
                        cx.new(|cx| KinoPlayApp::new(initial_files.clone(), cfg_for_app.clone(), cx));
                    let entity_for_close = entity.clone();
                    window.on_window_should_close(cx, move |window, cx| {
                        let is_max = window.is_maximized();
                        let b = window.bounds();
                        entity_for_close.update(cx, |app, _| {
                            app.engine.stop();
                            app.config.window_maximized = is_max;
                            if !is_max && !window.is_fullscreen() {
                                app.config.window_x = Some(b.origin.x.into());
                                app.config.window_y = Some(b.origin.y.into());
                                app.config.window_w = b.size.width.into();
                                app.config.window_h = b.size.height.into();
                            }
                            let _ = app.config.save();
                        });
                        cx.quit();
                        true
                    });
                    entity
                },
            );
            cx.spawn(async move |cx| {
                if open_task.await.is_err() {
                    let _ = cx.update(|cx| cx.quit());
                }
            })
            .detach();
            cx.activate(true);
        });
}
