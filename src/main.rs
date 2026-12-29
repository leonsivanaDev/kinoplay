#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod i18n;
mod launch;
mod player;

use i18n::text as tr;

use assets::PlayerAssets;
use gpui::{
    div, img, prelude::*, px, rgb, rgba, svg, App, AppContext, Application, Bounds, Context,
    FontWeight, ImageSource, KeyDownEvent, MouseDownEvent, MouseMoveEvent, ObjectFit, Render,
    RenderImage, SharedString, Size, TitlebarOptions, Window, WindowBackgroundAppearance,
    WindowBounds, WindowControlArea, WindowOptions,
};
use player::{
    clear_thumbnail_cache, ensure_thumbnail_sync, load_library_cache, probe_media,
    register_windows_file_associations, save_library_cache, scan_media_library_with_config,
    snapshots_dir, sort_media_entries, unregister_windows_file_associations, MediaEngine,
    MediaEntry, MediaInfo, PlayerConfig,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, UNIX_EPOCH};

#[derive(PartialEq, Eq, Clone, Copy)]
enum NavSection {
    Home,
    Music,
    Videos,
    Queue,
    Playlists,
    Settings,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum ViewMode {
    Library,
    Player,
}

struct RustyPlayApp {
    engine: MediaEngine,
    config: PlayerConfig,
    mode: ViewMode,
    section: NavSection,
    search_query: String,
    search_focused: bool,
    hex_input: String,
    hex_input_focused: bool,
    support_thanked: bool,
    show_support_dialog: bool,
    library: Vec<MediaEntry>,
    queue: Vec<MediaEntry>,
    current_path: Option<PathBuf>,
    info: MediaInfo,
    show_queue_drawer: bool,
    show_properties: bool,
    paused: bool,
    muted: bool,
    loop_video: bool,
    volume: f32,
    speed: f64,
    status_text: String,
    is_scanning: bool,
    scan_rx: Receiver<(Vec<MediaEntry>, bool)>,
    thumb_rx: Receiver<(PathBuf, PathBuf)>,
    last_bg_key: Option<(ViewMode, String)>,
    last_rendered_frame: Option<Arc<RenderImage>>,
    last_mouse_move: Instant,
    controls_visible: bool,
}

impl RustyPlayApp {
    fn new(initial_file: Option<PathBuf>, cx: &mut Context<Self>) -> Self {
        let config = PlayerConfig::load();
        let hex_input = format!("{:06x}", config.solid_color & 0xffffff);
        let mut cached = load_library_cache();
        sort_media_entries(&mut cached, &config.sort_mode);

        let (scan_tx, scan_rx) = channel();
        let mut cfg_bg = config.clone();
        thread::spawn(move || {
            let mut assoc_now = false;
            if !cfg_bg.associations_registered && register_windows_file_associations().is_ok() {
                cfg_bg.associations_registered = true;
                // Persist on the UI thread, with the current configuration.
                // Saving this snapshot could overwrite a changed language preference.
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

        let initial_status = if cached.is_empty() {
            tr("Cargando biblioteca...", "라이브러리 불러오는 중...").into()
        } else {
            crate::localized_format!("Biblioteca lista: {} elementos", "라이브러리 준비 완료: 항목 {}개", cached.len())
        };

        let mut app = Self {
            engine: MediaEngine::new(),
            config,
            mode: if initial_file.is_some() {
                ViewMode::Player
            } else {
                ViewMode::Library
            },
            section: NavSection::Home,
            search_query: String::new(),
            search_focused: false,
            hex_input,
            hex_input_focused: false,
            support_thanked: false,
            show_support_dialog: false,
            library: cached,
            queue: Vec::new(),
            current_path: None,
            info: MediaInfo::default(),
            show_queue_drawer: false,
            show_properties: false,
            paused: true,
            muted: false,
            loop_video: false,
            volume: 0.85,
            speed: 1.0,
            status_text: initial_status,
            is_scanning: true,
            scan_rx,
            thumb_rx,
            last_bg_key: None,
            last_rendered_frame: None,
            last_mouse_move: Instant::now(),
            controls_visible: true,
        };

        if let Some(p) = initial_file {
            app.open_media(p, true);
        }

        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(16)).await;
                let res = this.update(cx, |app, cx| {
                    let mut dirty = false;
                    while let Ok((mut scanned, assoc_now)) = app.scan_rx.try_recv() {
                        if assoc_now {
                            app.config.associations_registered = true;
                            let _ = app.config.save();
                        }
                        sort_media_entries(&mut scanned, &app.config.sort_mode);
                        save_library_cache(&scanned);
                        let (tx, rx) = channel();
                        Self::spawn_thumb_loader(&scanned, tx);
                        app.thumb_rx = rx;
                        app.status_text = crate::localized_format!("Biblioteca lista: {} elementos", "라이브러리 준비 완료: 항목 {}개", scanned.len());
                        app.library = scanned;
                        app.is_scanning = false;
                        dirty = true;
                    }
                    while let Ok((vid, thumb)) = app.thumb_rx.try_recv() {
                        if let Some(item) = app.library.iter_mut().find(|m| m.path == vid) {
                            item.thumb_path = Some(thumb);
                            dirty = true;
                        }
                    }
                    if app.engine.shared.frame_dirty.swap(false, Ordering::AcqRel) {
                        dirty = true;
                    }
                    if app.engine.shared.ended.swap(false, Ordering::SeqCst) {
                        dirty = true;
                        if app.loop_video {
                            if let Some(p) = app.current_path.clone() {
                                app.open_media(p, false);
                            }
                        } else {
                            app.play_next();
                        }
                    }
                    if app.mode == ViewMode::Player
                        && !app.paused
                        && !app.show_queue_drawer
                        && !app.show_properties
                        && app.controls_visible
                        && app.last_mouse_move.elapsed() >= Duration::from_millis(2500)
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

    fn spawn_thumb_loader(library: &[MediaEntry], tx: std::sync::mpsc::Sender<(PathBuf, PathBuf)>) {
        let paths_for_thumbs: Vec<PathBuf> = library
            .iter()
            .filter(|m| !m.is_audio && m.thumb_path.is_none())
            .take(24)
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

    fn rescan_library(&mut self) {
        let (scan_tx, scan_rx) = channel();
        let cfg_bg = self.config.clone();
        self.scan_rx = scan_rx;
        self.is_scanning = true;
        self.status_text = tr("Escaneando biblioteca...", "라이브러리 검색 중...").into();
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
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        let is_audio = matches!(
            ext.as_str(),
            "mp3" | "wav" | "m4a" | "ogg" | "flac" | "aac" | "opus" | "wma" | "aiff" | "alac"
        );
        MediaEntry {
            path: path.to_path_buf(),
            name,
            is_audio,
            thumb_path: if is_audio {
                None
            } else {
                ensure_thumbnail_sync(path)
            },
            size_mb,
            modified_secs,
        }
    }

    fn open_media(&mut self, path: PathBuf, enter_player: bool) {
        if !path.exists() {
            self.status_text = crate::localized_format!("No encontrado: {}", "찾을 수 없음: {}", path.display());
            return;
        }
        if !self.library.iter().any(|m| m.path == path) {
            let entry = Self::make_entry_for_path(&path);
            self.library.insert(0, entry);
        }
        if !self.queue.iter().any(|m| m.path == path) {
            if let Some(found) = self.library.iter().find(|m| m.path == path).cloned() {
                self.queue.push(found);
            }
        }

        match probe_media(&path) {
            Ok(info) => {
                let is_video = info.width > 0;
                self.info = info.clone();
                self.current_path = Some(path.clone());
                self.paused = false;
                self.last_mouse_move = Instant::now();
                self.controls_visible = true;
                if enter_player && is_video {
                    self.mode = ViewMode::Player;
                }
                let vol = if self.muted { 0.0 } else { self.volume };
                self.engine
                    .start_playback(path.clone(), info, 0.0, self.speed, vol);
                self.status_text = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(tr("Reproduciendo", "재생 중"))
                    .to_string();
            }
            Err(e) => {
                self.status_text = crate::localized_format!("Error al abrir: {e}", "열기 오류: {e}");
            }
        }
    }

    fn stop_playback(&mut self) {
        self.engine.stop();
        self.current_path = None;
        self.paused = true;
        self.mode = ViewMode::Library;
        self.show_properties = false;
        self.show_queue_drawer = false;
        self.status_text = tr("Reproduccion detenida", "재생 중지됨").into();
    }

    fn seek_to(&mut self, target_secs: f64) {
        let Some(path) = self.current_path.clone() else {
            return;
        };
        let clamped = target_secs.clamp(0.0, self.info.duration.max(0.0));
        self.paused = false;
        self.last_mouse_move = Instant::now();
        self.controls_visible = true;
        let vol = if self.muted { 0.0 } else { self.volume };
        self.engine
            .start_playback(path, self.info.clone(), clamped, self.speed, vol);
    }

    fn toggle_pause(&mut self) {
        self.last_mouse_move = Instant::now();
        self.controls_visible = true;
        if self.current_path.is_none() {
            if let Some(first) = self.active_list().first().map(|m| m.path.clone()) {
                self.open_media(first, true);
            }
            return;
        }
        self.paused = !self.paused;
        self.engine.set_paused(self.paused);
    }

    fn cycle_speed(&mut self) {
        let speeds = [1.0, 1.25, 1.5, 2.0, 0.5];
        let idx = speeds
            .iter()
            .position(|&s| (s - self.speed).abs() < 0.05)
            .unwrap_or(0);
        self.speed = speeds[(idx + 1) % speeds.len()];
        let pos = self.current_secs();
        self.seek_to(pos);
    }

    fn set_volume(&mut self, vol: f32) {
        self.volume = vol.clamp(0.0, 1.0);
        self.muted = self.volume <= 0.001;
        self.engine
            .set_volume(if self.muted { 0.0 } else { self.volume });
    }

    fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        self.engine
            .set_volume(if self.muted { 0.0 } else { self.volume });
    }

    fn active_list(&self) -> &[MediaEntry] {
        if !self.queue.is_empty() {
            &self.queue
        } else {
            &self.library
        }
    }

    fn play_next(&mut self) {
        let list = self.active_list();
        if list.is_empty() {
            return;
        }
        let idx = self
            .current_path
            .as_ref()
            .and_then(|cur| list.iter().position(|m| &m.path == cur))
            .map(|i| (i + 1) % list.len())
            .unwrap_or(0);
        let next = list[idx].path.clone();
        self.open_media(next, false);
    }

    fn play_prev(&mut self) {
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

    fn current_secs(&self) -> f64 {
        (self.engine.shared.position_ms.load(Ordering::Relaxed) as f64) / 1000.0
    }

    fn open_file_dialog(&mut self) {
        if let Some(file) = rfd::FileDialog::new()
            .add_filter(
                tr("Multimedia", "미디어"),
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

    fn glass_panel_rgba(&self, base_rgb: u32, max_alpha: u8) -> gpui::Rgba {
        let alpha = if self.config.bg_style == "opaque" {
            0xff
        } else {
            ((self.config.glass_opacity as u32 * max_alpha as u32) / 100).clamp(8, 220) as u8
        };
        rgba((base_rgb << 8) | (alpha as u32))
    }

    fn set_sort_mode(&mut self, mode: &str) {
        self.config.sort_mode = mode.to_string();
        sort_media_entries(&mut self.library, &self.config.sort_mode);
        let _ = self.config.save();
    }

    fn set_grid_size(&mut self, size: &str) {
        self.config.grid_size = size.to_string();
        let _ = self.config.save();
    }

    fn nav_item(
        &self,
        id: &'static str,
        label: &'static str,
        icon: &'static str,
        target: NavSection,
        expanded: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.section == target;
        div()
            .id(id)
            .cursor_pointer()
            .h(px(36.0))
            .px(px(if expanded { 10.0 } else { 0.0 }))
            .rounded_lg()
            .bg(rgba(if active { 0xffffff1c } else { 0x00000000 }))
            .border_l_2()
            .border_color(rgba(if active { 0xa5b4fcff } else { 0x00000000 }))
            .flex()
            .items_center()
            .when(!expanded, |d| d.justify_center())
            .gap_3()
            .text_xs()
            .font_weight(if active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            })
            .text_color(rgb(if active { 0xffffff } else { 0xcbd5e1 }))
            .hover(|h| h.bg(rgba(0xffffff14)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.section = target;
                this.search_focused = false;
                this.hex_input_focused = false;
                cx.notify();
            }))
            .child(svg().path(icon).size(px(16.0)).text_color(rgb(if active {
                0xa5b4fc
            } else {
                0x94a3b8
            })))
            .when(expanded, |d| d.child(label))
    }

    fn icon_btn(
        &self,
        id: &'static str,
        icon: &'static str,
        active: bool,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .cursor_pointer()
            .size(px(30.0))
            .rounded_lg()
            .bg(rgba(if active { 0xa5b4fc33 } else { 0x00000000 }))
            .flex()
            .items_center()
            .justify_center()
            .hover(|h| h.bg(rgba(0xffffff1a)))
            .active(|a| a.bg(rgba(0xffffff2a)))
            .child(
                svg()
                    .path(icon)
                    .size(px(14.0))
                    .text_color(rgb(if active { 0xa5b4fc } else { 0xe2e8f0 })),
            )
    }

    fn render_window_controls(&self, prefix: &'static str, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_1()
            .child(
                div()
                    .id(SharedString::from(format!("{prefix}-min")))
                    .cursor_pointer()
                    .w(px(32.0))
                    .h(px(26.0))
                    .rounded_md()
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(|h| h.bg(rgba(0xffffff1a)))
                    .on_click(|_, window, _| {
                        window.minimize_window();
                    })
                    .child(
                        svg()
                            .path("icons/minimize.svg")
                            .size(px(13.0))
                            .text_color(rgb(0xcbd5e1)),
                    ),
            )
            .child(
                div()
                    .id(SharedString::from(format!("{prefix}-max")))
                    .cursor_pointer()
                    .w(px(32.0))
                    .h(px(26.0))
                    .rounded_md()
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(|h| h.bg(rgba(0xffffff1a)))
                    .on_click(|_, window, _| {
                        window.zoom_window();
                    })
                    .child(
                        svg()
                            .path("icons/maximize.svg")
                            .size(px(13.0))
                            .text_color(rgb(0xcbd5e1)),
                    ),
            )
            .child(
                div()
                    .id(SharedString::from(format!("{prefix}-close")))
                    .cursor_pointer()
                    .w(px(32.0))
                    .h(px(26.0))
                    .rounded_md()
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(|h| h.bg(rgba(0xef4444cc)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.engine.stop();
                        cx.quit();
                    }))
                    .child(
                        svg()
                            .path("icons/close.svg")
                            .size(px(13.0))
                            .text_color(rgb(0xe2e8f0)),
                    ),
            )
    }

    fn render_custom_titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .h(px(38.0))
            .w_full()
            .flex_shrink_0()
            .px_3()
            .bg(self.glass_panel_rgba(0x090c14, 0x58))
            .border_b_1()
            .border_color(rgba(0xffffff10))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag)
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .child(
                        img("icons/app_icon.png")
                            .size(px(20.0))
                            .rounded_sm()
                            .object_fit(ObjectFit::Contain),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(0xf1f5f9))
                            .child("KinoPlay"),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(0x94a3b8))
                            .child(format!("· {}", self.status_text)),
                    ),
            )
            .child(self.render_window_controls("win", cx))
    }

    fn render_mini_player(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let cur_secs = self.current_secs();
        let dur_secs = self.info.duration.max(0.01);
        let pct = (cur_secs / dur_secs).clamp(0.0, 1.0) as f32;
        let vol_pct = if self.muted { 0.0 } else { self.volume };

        let cur_entry = self
            .current_path
            .as_ref()
            .and_then(|cp| self.library.iter().find(|m| &m.path == cp));
        let cur_thumb = cur_entry.and_then(|m| m.thumb_path.clone());
        let is_audio = cur_entry.map(|m| m.is_audio).unwrap_or(false);

        let title = self
            .current_path
            .as_ref()
            .and_then(|p| p.file_name().and_then(|n| n.to_str()))
            .unwrap_or(tr("Sin reproduccion activa", "재생 중인 미디어 없음"))
            .to_string();

        div()
            .id("player-controls-bar")
            .w_full()
            .px_3()
            .py_2()
            .rounded_xl()
            .bg(self.glass_panel_rgba(0x111522, 0xb8))
            .border_1()
            .border_color(rgba(0xffffff1a))
            .flex()
            .flex_col()
            .gap_1p5()
            .child(
                div()
                    .id("mini-seek-bar")
                    .w_full()
                    .h(px(6.0))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                            let win_w = window.bounds().size.width.to_f64() as f32;
                            let track_w = (win_w - 56.0).max(200.0);
                            let x = (ev.position.x.to_f64() as f32 - 28.0).clamp(0.0, track_w);
                            let target = (x / track_w) as f64 * this.info.duration;
                            this.seek_to(target);
                            cx.notify();
                        }),
                    )
                    .child(
                        div()
                            .w_full()
                            .h(px(3.0))
                            .rounded_full()
                            .bg(rgba(0xffffff22))
                            .child(
                                div()
                                    .w(px((pct * 960.0).max(4.0)))
                                    .h_full()
                                    .rounded_full()
                                    .bg(rgb(0xa5b4fc)),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2p5()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .w(px(44.0))
                                    .h(px(30.0))
                                    .flex_shrink_0()
                                    .rounded_md()
                                    .overflow_hidden()
                                    .bg(rgba(0xffffff10))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .children(if let Some(tp) = cur_thumb {
                                        vec![img(tp)
                                            .size_full()
                                            .object_fit(ObjectFit::Cover)
                                            .into_any_element()]
                                    } else {
                                        vec![svg()
                                            .path(if is_audio {
                                                "icons/music.svg"
                                            } else {
                                                "icons/video.svg"
                                            })
                                            .size(px(14.0))
                                            .text_color(rgb(0xa5b4fc))
                                            .into_any_element()]
                                    }),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(0xf1f5f9))
                                            .child(truncate_name(&title, 48)),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .text_color(rgb(0x94a3b8))
                                            .child(format!(
                                                "{} / {}",
                                                format_time(cur_secs),
                                                format_time(self.info.duration)
                                            )),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(
                                self.icon_btn("mini-prev", "icons/prev.svg", false)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.play_prev();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                self.icon_btn(
                                    "mini-play",
                                    if self.paused {
                                        "icons/play.svg"
                                    } else {
                                        "icons/pause.svg"
                                    },
                                    !self.paused,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_pause();
                                    cx.notify();
                                })),
                            )
                            .child(
                                self.icon_btn("mini-next", "icons/next.svg", false)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.play_next();
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(
                                self.icon_btn(
                                    "mini-mute",
                                    if self.muted {
                                        "icons/mute.svg"
                                    } else {
                                        "icons/volume.svg"
                                    },
                                    self.muted,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_mute();
                                    cx.notify();
                                })),
                            )
                            .child(
                                div()
                                    .w(px(48.0))
                                    .h(px(4.0))
                                    .rounded_full()
                                    .bg(rgba(0xffffff26))
                                    .child(
                                        div()
                                            .w(px((vol_pct * 48.0).max(3.0)))
                                            .h_full()
                                            .rounded_full()
                                            .bg(rgb(0xa5b4fc)),
                                    ),
                            )
                            .child(
                                self.icon_btn("mini-expand", "icons/chevron-up.svg", false)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if this.current_path.is_some() {
                                            this.mode = ViewMode::Player;
                                            this.last_mouse_move = Instant::now();
                                            this.controls_visible = true;
                                            cx.notify();
                                        }
                                    })),
                            )
                            .child(
                                self.icon_btn("mini-stop", "icons/close.svg", false)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.stop_playback();
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
    }

    fn render_player_controls(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let cur_secs = self.current_secs();
        let dur_secs = self.info.duration.max(0.01);
        let pct = (cur_secs / dur_secs).clamp(0.0, 1.0) as f32;
        let vol_pct = if self.muted { 0.0 } else { self.volume };

        div()
            .id("player-controls-bar")
            .w_full()
            .px_4()
            .py_3()
            .rounded_xl()
            .bg(rgba(0x0b0d14d8))
            .border_1()
            .border_color(rgba(0xffffff18))
            .flex()
            .flex_col()
            .gap_1p5()
            .on_mouse_down(gpui::MouseButton::Left, cx.listener(|_, _, _, cx| {
                cx.stop_propagation();
            }))
            .on_click(cx.listener(|_, _, _, cx| {
                cx.stop_propagation();
            }))
            .child(
                div()
                    .id("seek-bar-area")
                    .w_full()
                    .h(px(12.0))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                            let win_w = window.bounds().size.width.to_f64() as f32;
                            let track_w = (win_w - 64.0).max(200.0);
                            let x = (ev.position.x.to_f64() as f32 - 32.0).clamp(0.0, track_w);
                            let target = (x / track_w) as f64 * this.info.duration;
                            this.seek_to(target);
                            cx.notify();
                        }),
                    )
                    .child(
                        div()
                            .w_full()
                            .h(px(4.0))
                            .rounded_full()
                            .bg(rgba(0xffffff28))
                            .flex()
                            .items_center()
                            .child(
                                div()
                                    .w(gpui::relative(pct.clamp(0.0, 1.0)))
                                    .h_full()
                                    .rounded_full()
                                    .bg(rgb(0xa5b4fc)),
                            )
                            .child(
                                div()
                                    .size(px(10.0))
                                    .flex_shrink_0()
                                    .rounded_full()
                                    .bg(rgb(0xc7d2fe))
                                    .border_2()
                                    .border_color(rgb(0x4f46e5)),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(
                                self.icon_btn(
                                    "ctrl-play",
                                    if self.paused {
                                        "icons/play.svg"
                                    } else {
                                        "icons/pause.svg"
                                    },
                                    !self.paused,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_pause();
                                    cx.notify();
                                })),
                            )
                            .child(
                                self.icon_btn("ctrl-prev", "icons/prev.svg", false)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.play_prev();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                self.icon_btn("ctrl-next", "icons/next.svg", false)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.play_next();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .pl_2()
                                    .text_xs()
                                    .text_color(rgb(0xcbd5e1))
                                    .child(format!(
                                        "{} / {}",
                                        format_time(cur_secs),
                                        format_time(self.info.duration)
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(
                                self.icon_btn(
                                    "ctrl-mute",
                                    if self.muted {
                                        "icons/mute.svg"
                                    } else {
                                        "icons/volume.svg"
                                    },
                                    self.muted,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_mute();
                                    cx.notify();
                                })),
                            )
                            .child(
                                div()
                                    .id("vol-slider")
                                    .w(px(72.0))
                                    .h(px(14.0))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .on_mouse_down(
                                        gpui::MouseButton::Left,
                                        cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                                            let win_w =
                                                window.bounds().size.width.to_f64() as f32;
                                            let slider_start = win_w - 285.0;
                                            let ratio = ((ev.position.x.to_f64() as f32
                                                - slider_start)
                                                / 72.0)
                                                .clamp(0.0, 1.0);
                                            this.set_volume(ratio);
                                            cx.notify();
                                        }),
                                    )
                                    .child(
                                        div()
                                            .w_full()
                                            .h(px(4.0))
                                            .rounded_full()
                                            .bg(rgba(0xffffff28))
                                            .child(
                                                div()
                                                    .w(px((vol_pct * 72.0).max(4.0)))
                                                    .h_full()
                                                    .rounded_full()
                                                    .bg(rgb(0xa5b4fc)),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .id("ctrl-speed")
                                    .cursor_pointer()
                                    .px_2()
                                    .py_1()
                                    .rounded_md()
                                    .bg(rgba(0xffffff12))
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xe2e8f0))
                                    .hover(|h| h.bg(rgba(0xffffff24)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.cycle_speed();
                                        cx.notify();
                                    }))
                                    .child(format!("{}x", self.speed)),
                            )
                            .child(
                                self.icon_btn("ctrl-loop", "icons/repeat.svg", self.loop_video)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.loop_video = !this.loop_video;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                self.icon_btn("ctrl-info", "icons/info.svg", self.show_properties)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_properties = !this.show_properties;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                self.icon_btn("ctrl-snap", "icons/camera.svg", false)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let _ = this
                                            .engine
                                            .save_snapshot(&snapshots_dir());
                                        cx.notify();
                                    })),
                            )
                            .child(
                                self.icon_btn("ctrl-full", "icons/fullscreen.svg", false)
                                    .on_click(|_, window, _| {
                                        window.toggle_fullscreen();
                                    }),
                            ),
                    ),
            )
    }

    fn render_properties_overlay(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let name = self
            .current_path
            .as_ref()
            .and_then(|p| p.file_name().and_then(|n| n.to_str()))
            .unwrap_or(tr("Sin archivo", "파일 없음"))
            .to_string();
        let full = self
            .current_path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "-".into());

        div()
            .absolute()
            .top(px(56.0))
            .right(px(20.0))
            .w(px(320.0))
            .p_4()
            .rounded_xl()
            .bg(rgba(0x161925ee))
            .border_1()
            .border_color(rgba(0xa5b4fc55))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0xf8fafc))
                            .child(tr("Propiedades del archivo", "파일 속성")),
                    )
                    .child(
                        div()
                            .id("close-props")
                            .cursor_pointer()
                            .text_xs()
                            .text_color(rgb(0xa5b4fc))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_properties = false;
                                cx.notify();
                            }))
                            .child(tr("Cerrar", "닫기")),
                    ),
            )
            .child(prop_row(tr("Archivo", "파일"), name))
            .child(prop_row(
                tr("Resolucion", "해상도"),
                format!("{} x {}", self.info.width, self.info.height),
            ))
            .child(prop_row(
                tr("Codec", "코덱"),
                if self.info.codec == "AUDIO" {
                    tr("AUDIO", "오디오").to_string()
                } else {
                    self.info.codec.clone()
                },
            ))
            .child(prop_row("FPS", format!("{:.2}", self.info.fps)))
            .child(prop_row(tr("Duracion", "재생 시간"), format_time(self.info.duration)))
            .child(prop_row(tr("Tamano", "크기"), format!("{:.2} MB", self.info.size_mb)))
            .child(prop_row(tr("Ruta", "경로"), full))
    }

    fn render_toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let search_placeholder = if self.search_query.is_empty() {
            if self.search_focused {
                tr("Escribe para buscar...", "검색어 입력...")
            } else {
                tr("Buscar por nombre...", "이름으로 검색...")
            }
        } else {
            self.search_query.as_str()
        };

        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_2()
            .pb_1()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("search-box")
                            .cursor_text()
                            .w(px(210.0))
                            .h(px(30.0))
                            .px_2p5()
                            .rounded_lg()
                            .bg(self.glass_panel_rgba(0x161b28, 0x70))
                            .border_1()
                            .border_color(rgba(if self.search_focused {
                                0xa5b4fcbb
                            } else {
                                0xffffff1a
                            }))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.search_focused = true;
                                this.hex_input_focused = false;
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .min_w_0()
                                    .flex_1()
                                    .child(
                                        svg()
                                            .path("icons/search.svg")
                                            .size(px(13.0))
                                            .text_color(rgb(0x94a3b8)),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(if self.search_query.is_empty() {
                                                0x64748b
                                            } else {
                                                0xf1f5f9
                                            }))
                                            .child(truncate_name(search_placeholder, 22)),
                                    ),
                            )
                            .when(!self.search_query.is_empty(), |d| {
                                d.child(
                                    div()
                                        .id("search-clear")
                                        .cursor_pointer()
                                        .size(px(18.0))
                                        .rounded_sm()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .hover(|h| h.bg(rgba(0xffffff20)))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.search_query.clear();
                                            cx.notify();
                                        }))
                                        .child(
                                            svg()
                                                .path("icons/close.svg")
                                                .size(px(10.0))
                                                .text_color(rgb(0x94a3b8)),
                                        ),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .px_1p5()
                            .py_0p5()
                            .rounded_lg()
                            .bg(self.glass_panel_rgba(0x161b28, 0x60))
                            .border_1()
                            .border_color(rgba(0xffffff14))
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(
                                svg()
                                    .path("icons/sort.svg")
                                    .size(px(12.0))
                                    .text_color(rgb(0x94a3b8)),
                            )
                            .child(self.sort_pill("sort-dd", tr("Fecha ↓", "날짜 ↓"), "date_desc", cx))
                            .child(self.sort_pill("sort-da", tr("Fecha ↑", "날짜 ↑"), "date_asc", cx))
                            .child(self.sort_pill("sort-na", tr("Nombre", "이름"), "name_asc", cx))
                            .child(self.sort_pill("sort-sd", tr("Tamano", "크기"), "size_desc", cx)),
                    )
                    .child(
                        div()
                            .px_1p5()
                            .py_0p5()
                            .rounded_lg()
                            .bg(self.glass_panel_rgba(0x161b28, 0x60))
                            .border_1()
                            .border_color(rgba(0xffffff14))
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(
                                svg()
                                    .path("icons/grid.svg")
                                    .size(px(12.0))
                                    .text_color(rgb(0x94a3b8)),
                            )
                            .child(self.grid_pill("grd-c", "S", "compact", cx))
                            .child(self.grid_pill("grd-m", "M", "medium", cx))
                            .child(self.grid_pill("grd-l", "L", "large", cx)),
                    )
                    .child(
                        self.icon_btn("toolbar-rescan", "icons/refresh.svg", false)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.rescan_library();
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id("toolbar-open-btn")
                            .cursor_pointer()
                            .h(px(30.0))
                            .px_2p5()
                            .rounded_lg()
                            .bg(rgba(0xa5b4fc2a))
                            .border_1()
                            .border_color(rgba(0xa5b4fc55))
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(0xe0e7ff))
                            .hover(|h| h.bg(rgba(0xa5b4fc44)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.search_focused = false;
                                this.open_file_dialog();
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path("icons/plus.svg")
                                    .size(px(12.0))
                                    .text_color(rgb(0xe0e7ff)),
                            )
                            .child(tr("Abrir", "열기")),
                    ),
            )
    }

    fn sort_pill(
        &self,
        id: &'static str,
        label: &'static str,
        mode: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.config.sort_mode == mode;
        div()
            .id(id)
            .cursor_pointer()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(rgba(if active { 0xa5b4fc30 } else { 0x00000000 }))
            .text_size(px(11.0))
            .font_weight(if active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            })
            .text_color(rgb(if active { 0xe0e7ff } else { 0x94a3b8 }))
            .hover(|h| h.bg(rgba(0xffffff14)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.set_sort_mode(mode);
                this.search_focused = false;
                cx.notify();
            }))
            .child(label)
    }

    fn grid_pill(
        &self,
        id: &'static str,
        label: &'static str,
        size: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.config.grid_size == size;
        div()
            .id(id)
            .cursor_pointer()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(rgba(if active { 0xa5b4fc30 } else { 0x00000000 }))
            .text_size(px(11.0))
            .font_weight(if active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            })
            .text_color(rgb(if active { 0xe0e7ff } else { 0x94a3b8 }))
            .hover(|h| h.bg(rgba(0xffffff14)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.set_grid_size(size);
                this.search_focused = false;
                cx.notify();
            }))
            .child(label)
    }

    fn render_media_card(
        &self,
        idx: usize,
        item: &MediaEntry,
        card_w: f32,
        card_h: f32,
        thumb_h: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let max_chars = ((card_w - 42.0) / 6.8).floor().max(12.0) as usize;
        let p_click = item.path.clone();
        let p_info = item.path.clone();
        let thumb = item.thumb_path.clone();
        let is_audio = item.is_audio;
        let is_playing = self.current_path.as_ref() == Some(&item.path);
        let display_name = truncate_name(&item.name, max_chars);

        div()
            .id(SharedString::from(format!("card-{idx}")))
            .w(px(card_w))
            .h(px(card_h))
            .flex_shrink_0()
            .overflow_hidden()
            .cursor_pointer()
            .rounded_xl()
            .bg(self.glass_panel_rgba(0x161b28, 0x56))
            .border_1()
            .border_color(rgba(if is_playing {
                0xa5b4fcaa
            } else {
                0xffffff16
            }))
            .p_2()
            .flex()
            .flex_col()
            .justify_between()
            .gap_1p5()
            .hover(|h| {
                h.bg(self.glass_panel_rgba(0x1e2538, 0x72))
                    .border_color(rgba(0xa5b4fc77))
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.search_focused = false;
                this.open_media(p_click.clone(), true);
                cx.notify();
            }))
            .child(
                div()
                    .w_full()
                    .h(px(thumb_h))
                    .flex_shrink_0()
                    .rounded_lg()
                    .overflow_hidden()
                    .bg(rgba(0x00000044))
                    .flex()
                    .items_center()
                    .justify_center()
                    .children(if let Some(tp) = thumb {
                        vec![img(tp)
                            .size_full()
                            .object_fit(ObjectFit::Cover)
                            .into_any_element()]
                    } else {
                        vec![svg()
                            .path(if is_audio {
                                "icons/music.svg"
                            } else {
                                "icons/video.svg"
                            })
                            .size(px(26.0))
                            .text_color(rgb(if is_audio { 0xa5b4fc } else { 0x94a3b8 }))
                            .into_any_element()]
                    }),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_1()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .overflow_hidden()
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(0xf1f5f9))
                                    .child(display_name),
                            )
                            .child(
                                div()
                                    .id(SharedString::from(format!("card-info-{idx}")))
                                    .size(px(22.0))
                                    .flex_shrink_0()
                                    .rounded_md()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .hover(|h| h.bg(rgba(0xffffff22)))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if let Ok(inf) = probe_media(&p_info) {
                                            this.info = inf;
                                            this.current_path = Some(p_info.clone());
                                            this.show_properties = true;
                                        }
                                        cx.notify();
                                    }))
                                    .child(
                                        svg()
                                            .path("icons/info.svg")
                                            .size(px(12.0))
                                            .text_color(rgb(0x94a3b8)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_size(px(10.5))
                            .text_color(rgb(0x94a3b8))
                            .child(format!("{:.1} MB", item.size_mb))
                            .child(if is_audio { tr("Audio", "오디오") } else { tr("Video", "동영상") }),
                    ),
            )
    }

    fn render_queue_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .pb_6()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x94a3b8))
                            .child(crate::localized_format!("{} elementos en cola", "대기열에 {}개 항목", self.queue.len())),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("q-load-lib")
                                    .cursor_pointer()
                                    .px_2p5()
                                    .py_1p5()
                                    .rounded_lg()
                                    .bg(rgba(0xa5b4fc28))
                                    .text_xs()
                                    .text_color(rgb(0xe0e7ff))
                                    .hover(|h| h.bg(rgba(0xa5b4fc44)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.queue = this.library.iter().take(40).cloned().collect();
                                        cx.notify();
                                    }))
                                    .child(tr("Cargar biblioteca", "라이브러리 불러오기")),
                            )
                            .child(
                                div()
                                    .id("q-clear")
                                    .cursor_pointer()
                                    .px_2p5()
                                    .py_1p5()
                                    .rounded_lg()
                                    .bg(rgba(0xef444428))
                                    .text_xs()
                                    .text_color(rgb(0xfecaca))
                                    .hover(|h| h.bg(rgba(0xef444444)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.queue.clear();
                                        cx.notify();
                                    }))
                                    .child(tr("Limpiar cola", "재생 대기열 비우기")),
                            ),
                    ),
            )
            .children(if self.queue.is_empty() {
                vec![div()
                    .p_8()
                    .rounded_xl()
                    .bg(self.glass_panel_rgba(0x161b28, 0x50))
                    .border_1()
                    .border_color(rgba(0xffffff14))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .text_color(rgb(0x94a3b8))
                    .child(tr("La cola esta vacia. Reproduce un archivo o carga la biblioteca.", "재생 대기열이 비어 있습니다. 파일을 재생하거나 라이브러리를 불러오세요."))
                    .into_any_element()]
            } else {
                self.queue
                    .iter()
                    .enumerate()
                    .map(|(i, item)| {
                        let active = self.current_path.as_ref() == Some(&item.path);
                        let p_play = item.path.clone();
                        let len = self.queue.len();
                        div()
                            .px_3()
                            .py_2()
                            .rounded_lg()
                            .bg(self.glass_panel_rgba(
                                if active { 0x222a42 } else { 0x161b28 },
                                0x66,
                            ))
                            .border_1()
                            .border_color(rgba(if active {
                                0xa5b4fc88
                            } else {
                                0xffffff14
                            }))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .id(SharedString::from(format!("q-play-{i}")))
                                    .cursor_pointer()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .items_center()
                                    .gap_2p5()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.open_media(p_play.clone(), true);
                                        cx.notify();
                                    }))
                                    .child(
                                        svg()
                                            .path(if item.is_audio {
                                                "icons/music.svg"
                                            } else {
                                                "icons/video.svg"
                                            })
                                            .size(px(14.0))
                                            .text_color(rgb(if active {
                                                0xa5b4fc
                                            } else {
                                                0x94a3b8
                                            })),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(if active {
                                                FontWeight::SEMIBOLD
                                            } else {
                                                FontWeight::NORMAL
                                            })
                                            .text_color(rgb(0xf1f5f9))
                                            .child(truncate_name(&item.name, 56)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(rgb(0x94a3b8))
                                            .pr_2()
                                            .child(format!("{:.1} MB", item.size_mb)),
                                    )
                                    .when(i > 0, |d| {
                                        d.child(
                                            self.icon_btn(
                                                if i % 2 == 0 { "q-up-e" } else { "q-up-o" },
                                                "icons/chevron-up.svg",
                                                false,
                                            )
                                            .id(SharedString::from(format!("q-up-{i}")))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if i > 0 && i < this.queue.len() {
                                                    this.queue.swap(i, i - 1);
                                                }
                                                cx.notify();
                                            })),
                                        )
                                    })
                                    .when(i + 1 < len, |d| {
                                        d.child(
                                            self.icon_btn(
                                                if i % 2 == 0 { "q-dn-e" } else { "q-dn-o" },
                                                "icons/chevron-down.svg",
                                                false,
                                            )
                                            .id(SharedString::from(format!("q-dn-{i}")))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if i + 1 < this.queue.len() {
                                                    this.queue.swap(i, i + 1);
                                                }
                                                cx.notify();
                                            })),
                                        )
                                    })
                                    .child(
                                        self.icon_btn(
                                            if i % 2 == 0 { "q-rm-e" } else { "q-rm-o" },
                                            "icons/trash.svg",
                                            false,
                                        )
                                        .id(SharedString::from(format!("q-rm-{i}")))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if i < this.queue.len() {
                                                this.queue.remove(i);
                                            }
                                            cx.notify();
                                        })),
                                    ),
                            )
                            .into_any_element()
                    })
                    .collect()
            })
    }

    fn render_playlists_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("player-controls-bar")
            .w_full()
            .py_12()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(420.0))
                    .p_8()
                    .rounded_2xl()
                    .bg(self.glass_panel_rgba(0x161b28, 0x62))
                    .border_1()
                    .border_color(rgba(0xffffff18))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_4()
                    .child(
                        div()
                            .size(px(76.0))
                            .rounded_full()
                            .bg(rgba(0xa5b4fc1e))
                            .border_1()
                            .border_color(rgba(0xa5b4fc44))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                svg()
                                    .path("icons/support.svg")
                                    .size(px(36.0))
                                    .text_color(rgb(0xa5b4fc)),
                            ),
                    )
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0xf8fafc))
                            .child(tr("Playlists en desarrollo", "재생 목록 기능 개발 중")),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x94a3b8))
                            .text_center()
                            .child(tr("Esta seccion estara disponible proximamente para crear y organizar tus listas de reproduccion.", "곧 이곳에서 재생 목록을 만들고 관리할 수 있습니다.")),
                    )
                    .child(
                        div()
                            .id("playlists-support-btn")
                            .cursor_pointer()
                            .px_4()
                            .py_2()
                            .rounded_lg()
                            .bg(rgba(0xa5b4fc30))
                            .border_1()
                            .border_color(rgba(0xa5b4fc66))
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(0xe0e7ff))
                            .hover(|h| h.bg(rgba(0xa5b4fc48)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.support_thanked = true;
                                this.show_support_dialog = true;
                                this.status_text = tr("Gracias por apoyar KinoPlay!", "KinoPlay를 후원해 주셔서 감사합니다!").into();
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path("icons/support.svg")
                                    .size(px(14.0))
                                    .text_color(rgb(0xe0e7ff)),
                            )
                            .child(tr("Support", "후원")),
                    )
                    .when(self.support_thanked, |d| {
                        d.child(
                            div()
                                .px_3()
                                .py_1p5()
                                .rounded_md()
                                .bg(rgba(0xa5b4fc1a))
                                .text_size(px(11.0))
                                .text_color(rgb(0xc7d2fe))
                                .child(tr("Gracias por tu apoyo al desarrollo de KinoPlay.", "KinoPlay 개발을 지원해 주셔서 감사합니다.")),
                        )
                    }),
            )
    }

    fn render_settings_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let bg_options = [
            ("blurred", tr("Blurred", "흐림")),
            ("transparent", tr("Transparent", "투명")),
            ("mica", tr("Mica", "미카")),
            ("opaque", tr("Solido", "단색")),
        ];
        let language_options = if i18n::following_host() {
            Vec::new()
        } else {
            vec![
                ("system", tr("Sistema", "시스템")),
                ("es", "Español"),
                ("ko", "한국어"),
            ]
        };
        let opacity_presets: [u8; 5] = [25, 45, 65, 85, 100];
        let grid_options = [
            ("compact", tr("Compacto", "작게")),
            ("medium", tr("Medio", "보통")),
            ("large", tr("Grande", "크게")),
        ];

        div()
            .flex()
            .flex_col()
            .gap_4()
            .pb_6()
            .child(
                div()
                    .p_4()
                    .rounded_xl()
                    .bg(self.glass_panel_rgba(0x161b28, 0x62))
                    .border_1()
                    .border_color(rgba(0xffffff16))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(0xf8fafc))
                            .child(tr("Apariencia y Cristal", "모양 및 유리 효과")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0xcbd5e1))
                                    .child(tr("Idioma", "언어")),
                            )
                            .child(div().flex().items_center().gap_1p5().children(
                                language_options.into_iter().map(|(val, label)| {
                                    let active = self.config.language == val;
                                    div()
                                        .id(SharedString::from(format!("set-language-{val}")))
                                        .cursor_pointer()
                                        .px_2p5()
                                        .py_1()
                                        .rounded_md()
                                        .bg(rgba(if active { 0xa5b4fc38 } else { 0xffffff10 }))
                                        .border_1()
                                        .border_color(rgba(if active {
                                            0xa5b4fc88
                                        } else {
                                            0xffffff14
                                        }))
                                        .text_xs()
                                        .text_color(rgb(if active { 0xffffff } else { 0xcbd5e1 }))
                                        .hover(|h| h.bg(rgba(0xffffff1e)))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            let previous = this.config.language.clone();
                                            this.config.language = val.to_string();
                                            if let Err(e) = this.config.save() {
                                                this.config.language = previous;
                                                this.status_text = crate::localized_format!(
                                                    "Error guardando el idioma: {e}",
                                                    "언어 저장 오류: {e}"
                                                );
                                            } else {
                                                this.status_text = tr(
                                                    "Reinicia KinoPlay para aplicar el idioma.",
                                                    "언어를 적용하려면 KinoPlay를 다시 시작하세요.",
                                                )
                                                .into();
                                            }
                                            cx.notify();
                                        }))
                                        .child(label)
                                }),
                            ))
                            .child(div().text_xs().text_color(rgb(0x94a3b8)).child(
                                if i18n::following_host() {
                                    tr(
                                        "El idioma sigue a RustyFiles. Reinicia KinoPlay después de cambiarlo.",
                                        "언어는 RustyFiles 설정을 따릅니다. 변경 후 KinoPlay를 다시 시작하세요.",
                                    )
                                } else {
                                    tr("El cambio se aplica al reiniciar.", "다시 시작하면 변경 사항이 적용됩니다.")
                                },
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0xcbd5e1))
                                    .child(tr("Estilo de fondo", "배경 스타일")),
                            )
                            .child(div().flex().items_center().gap_1p5().children(
                                bg_options.into_iter().map(|(val, label)| {
                                    let active = self.config.bg_style == val;
                                    div()
                                        .id(SharedString::from(format!("set-bg-{val}")))
                                        .cursor_pointer()
                                        .px_2p5()
                                        .py_1()
                                        .rounded_md()
                                        .bg(rgba(if active { 0xa5b4fc38 } else { 0xffffff10 }))
                                        .border_1()
                                        .border_color(rgba(if active {
                                            0xa5b4fc88
                                        } else {
                                            0xffffff14
                                        }))
                                        .text_xs()
                                        .text_color(rgb(if active { 0xffffff } else { 0xcbd5e1 }))
                                        .hover(|h| h.bg(rgba(0xffffff1e)))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.config.bg_style = val.to_string();
                                            let _ = this.config.save();
                                            cx.notify();
                                        }))
                                        .child(label)
                                }),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div().text_xs().text_color(rgb(0xcbd5e1)).child(crate::localized_format!("Opacidad del cristal ({}%)", "유리 불투명도({}%)",
                                    self.config.glass_opacity
                                )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .id("op-minus")
                                            .cursor_pointer()
                                            .px_2()
                                            .py_1()
                                            .rounded_md()
                                            .bg(rgba(0xffffff12))
                                            .text_xs()
                                            .hover(|h| h.bg(rgba(0xffffff22)))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.config.glass_opacity =
                                                    this.config.glass_opacity.saturating_sub(10).max(10);
                                                let _ = this.config.save();
                                                cx.notify();
                                            }))
                                            .child("-"),
                                    )
                                    .children(opacity_presets.into_iter().map(|pct| {
                                        let active = self.config.glass_opacity == pct;
                                        div()
                                            .id(SharedString::from(format!("op-{pct}")))
                                            .cursor_pointer()
                                            .px_2()
                                            .py_1()
                                            .rounded_md()
                                            .bg(rgba(if active { 0xa5b4fc38 } else { 0xffffff10 }))
                                            .text_xs()
                                            .text_color(rgb(if active { 0xffffff } else { 0xcbd5e1 }))
                                            .hover(|h| h.bg(rgba(0xffffff1e)))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.config.glass_opacity = pct;
                                                let _ = this.config.save();
                                                cx.notify();
                                            }))
                                            .child(format!("{pct}%"))
                                    }))
                                    .child(
                                        div()
                                            .id("op-plus")
                                            .cursor_pointer()
                                            .px_2()
                                            .py_1()
                                            .rounded_md()
                                            .bg(rgba(0xffffff12))
                                            .text_xs()
                                            .hover(|h| h.bg(rgba(0xffffff22)))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.config.glass_opacity =
                                                    (this.config.glass_opacity + 10).min(100);
                                                let _ = this.config.save();
                                                cx.notify();
                                            }))
                                            .child("+"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0xcbd5e1))
                                    .child(tr("Barra lateral", "사이드바")),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .id("sb-exp")
                                            .cursor_pointer()
                                            .px_2p5()
                                            .py_1()
                                            .rounded_md()
                                            .bg(rgba(if self.config.sidebar_expanded {
                                                0xa5b4fc38
                                            } else {
                                                0xffffff10
                                            }))
                                            .text_xs()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.config.sidebar_expanded = true;
                                                let _ = this.config.save();
                                                cx.notify();
                                            }))
                                            .child(tr("Expandida", "펼침")),
                                    )
                                    .child(
                                        div()
                                            .id("sb-col")
                                            .cursor_pointer()
                                            .px_2p5()
                                            .py_1()
                                            .rounded_md()
                                            .bg(rgba(if !self.config.sidebar_expanded {
                                                0xa5b4fc38
                                            } else {
                                                0xffffff10
                                            }))
                                            .text_xs()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.config.sidebar_expanded = false;
                                                let _ = this.config.save();
                                                cx.notify();
                                            }))
                                            .child(tr("Compacta (iconos)", "접힘(아이콘)")),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0xcbd5e1))
                                    .child(tr("Tamano de tarjetas", "카드 크기")),
                            )
                            .child(div().flex().items_center().gap_1p5().children(
                                grid_options.into_iter().map(|(val, label)| {
                                    let active = self.config.grid_size == val;
                                    div()
                                        .id(SharedString::from(format!("set-grd-{val}")))
                                        .cursor_pointer()
                                        .px_2p5()
                                        .py_1()
                                        .rounded_md()
                                        .bg(rgba(if active { 0xa5b4fc38 } else { 0xffffff10 }))
                                        .text_xs()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.set_grid_size(val);
                                            cx.notify();
                                        }))
                                        .child(label)
                                }),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0xcbd5e1))
                                    .child(tr("Color solido", "단색")),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .children(
                                        [
                                            0x12151e_u32,
                                            0x0b0d14,
                                            0x0f172a,
                                            0x1a1625,
                                            0x101f1c,
                                            0x241418,
                                            0x1e2430,
                                        ]
                                        .into_iter()
                                        .enumerate()
                                        .map(|(si, col)| {
                                            let active = self.config.solid_color == col;
                                            div()
                                                .id(SharedString::from(format!("solid-sw-{si}")))
                                                .cursor_pointer()
                                                .size(px(22.0))
                                                .rounded_full()
                                                .bg(rgb(col))
                                                .border_2()
                                                .border_color(rgba(if active {
                                                    0xa5b4fcff
                                                } else {
                                                    0xffffff28
                                                }))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.config.solid_color = col;
                                                    this.hex_input = format!("{col:06x}");
                                                    this.hex_input_focused = false;
                                                    let _ = this.config.save();
                                                    cx.notify();
                                                }))
                                        }),
                                    )
                                    .child(
                                        div()
                                            .id("solid-hex-input")
                                            .cursor_text()
                                            .w(px(86.0))
                                            .h(px(26.0))
                                            .px_2()
                                            .rounded_md()
                                            .bg(rgba(0x00000044))
                                            .border_1()
                                            .border_color(rgba(if self.hex_input_focused {
                                                0xa5b4fcbb
                                            } else {
                                                0xffffff22
                                            }))
                                            .flex()
                                            .items_center()
                                            .text_xs()
                                            .text_color(rgb(0xf1f5f9))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.hex_input_focused = true;
                                                this.search_focused = false;
                                                cx.notify();
                                            }))
                                            .child(format!("#{}", self.hex_input)),
                                    )
                                    .child(
                                        div()
                                            .id("solid-hex-apply")
                                            .cursor_pointer()
                                            .px_2()
                                            .py_1()
                                            .rounded_md()
                                            .bg(rgba(0xa5b4fc28))
                                            .text_size(px(11.0))
                                            .text_color(rgb(0xe0e7ff))
                                            .hover(|h| h.bg(rgba(0xa5b4fc44)))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                if let Ok(parsed) =
                                                    u32::from_str_radix(this.hex_input.trim(), 16)
                                                {
                                                    this.config.solid_color = parsed & 0xffffff;
                                                    let _ = this.config.save();
                                                    this.hex_input_focused = false;
                                                }
                                                cx.notify();
                                            }))
                                            .child(tr("Aplicar", "적용")),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .p_4()
                    .rounded_xl()
                    .bg(self.glass_panel_rgba(0x161b28, 0x62))
                    .border_1()
                    .border_color(rgba(0xffffff16))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xf8fafc))
                                    .child(tr("Carpetas de biblioteca", "라이브러리 폴더")),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .id("add-folder-btn")
                                            .cursor_pointer()
                                            .px_2p5()
                                            .py_1p5()
                                            .rounded_lg()
                                            .bg(rgba(0xa5b4fc28))
                                            .border_1()
                                            .border_color(rgba(0xa5b4fc55))
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .text_color(rgb(0xe0e7ff))
                                            .hover(|h| h.bg(rgba(0xa5b4fc40)))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                if let Some(folder) =
                                                    rfd::FileDialog::new().pick_folder()
                                                {
                                                    let s = folder.display().to_string();
                                                    if !this.config.folders.contains(&s) {
                                                        this.config.folders.push(s);
                                                        let _ = this.config.save();
                                                        this.rescan_library();
                                                    }
                                                }
                                                cx.notify();
                                            }))
                                            .child(
                                                svg()
                                                    .path("icons/plus.svg")
                                                    .size(px(12.0))
                                                    .text_color(rgb(0xe0e7ff)),
                                            )
                                            .child(tr("Agregar carpeta", "폴더 추가")),
                                    )
                                    .child(
                                        div()
                                            .id("rescan-btn")
                                            .cursor_pointer()
                                            .px_2p5()
                                            .py_1p5()
                                            .rounded_lg()
                                            .bg(rgba(0xffffff14))
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .text_color(rgb(0xf1f5f9))
                                            .hover(|h| h.bg(rgba(0xffffff24)))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.rescan_library();
                                                cx.notify();
                                            }))
                                            .child(
                                                svg()
                                                    .path("icons/refresh.svg")
                                                    .size(px(12.0))
                                                    .text_color(rgb(0xe2e8f0)),
                                            )
                                            .child(tr("Reescanear", "다시 검색")),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(0x94a3b8))
                            .child(tr("Carpetas del sistema incluidas: Musica, Videos, Descargas", "포함된 시스템 폴더: 음악, 동영상, 다운로드")),
                    )
                    .children(if self.config.folders.is_empty() {
                        vec![div()
                            .text_xs()
                            .text_color(rgb(0x64748b))
                            .child(tr("No hay carpetas personalizadas agregadas.", "추가한 사용자 지정 폴더가 없습니다."))
                            .into_any_element()]
                    } else {
                        self.config
                            .folders
                            .iter()
                            .enumerate()
                            .map(|(i, folder)| {
                                div()
                                    .px_3()
                                    .py_2()
                                    .rounded_lg()
                                    .bg(rgba(0xffffff0b))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0xe2e8f0))
                                            .child(folder.clone()),
                                    )
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("rm-folder-{i}")))
                                            .cursor_pointer()
                                            .size(px(24.0))
                                            .rounded_md()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .hover(|h| h.bg(rgba(0xef444444)))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if i < this.config.folders.len() {
                                                    this.config.folders.remove(i);
                                                    let _ = this.config.save();
                                                    this.rescan_library();
                                                }
                                                cx.notify();
                                            }))
                                            .child(
                                                svg()
                                                    .path("icons/trash.svg")
                                                    .size(px(13.0))
                                                    .text_color(rgb(0xfca5a5)),
                                            ),
                                    )
                                    .into_any_element()
                            })
                            .collect()
                    }),
            )
            .child(
                div()
                    .p_4()
                    .rounded_xl()
                    .bg(self.glass_panel_rgba(0x161b28, 0x62))
                    .border_1()
                    .border_color(rgba(0xffffff16))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xf8fafc))
                                    .child(tr("Integracion con Windows / RustyFiles y Cache", "Windows / RustyFiles 연동 및 캐시")),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x94a3b8))
                                    .child(tr("Motor FFmpeg BGRA + Rodio Audio · Configuracion en config.json", "FFmpeg BGRA + Rodio 오디오 엔진 · config.json 설정")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("assoc-win-btn")
                                    .cursor_pointer()
                                    .px_3()
                                    .py_1p5()
                                    .rounded_lg()
                                    .bg(rgba(0xa5b4fc28))
                                    .border_1()
                                    .border_color(rgba(0xa5b4fc55))
                                    .text_xs()
                                    .text_color(rgb(0xe0e7ff))
                                    .hover(|h| h.bg(rgba(0xa5b4fc44)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        match register_windows_file_associations() {
                                            Ok(()) => {
                                                this.status_text =
                                                    tr("Asociado con Windows / RustyFiles", "Windows / RustyFiles 연결 완료").into();
                                            }
                                            Err(e) => {
                                                this.status_text =
                                                    crate::localized_format!("Error al asociar: {e}", "연결 오류: {e}");
                                            }
                                        }
                                        cx.notify();
                                    }))
                                    .child(tr("Asociar con RustyFiles / Windows", "RustyFiles / Windows에 연결")),
                            )
                            .child(
                                div()
                                    .id("clear-cache-btn")
                                    .cursor_pointer()
                                    .px_3()
                                    .py_1p5()
                                    .rounded_lg()
                                    .bg(rgba(0xef444428))
                                    .border_1()
                                    .border_color(rgba(0xef444455))
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .text_color(rgb(0xfecaca))
                                    .hover(|h| h.bg(rgba(0xef444444)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        match clear_thumbnail_cache() {
                                            Ok(removed) => {
                                                for item in &mut this.library {
                                                    item.thumb_path = None;
                                                }
                                                let (tx, rx) = channel();
                                                Self::spawn_thumb_loader(&this.library, tx);
                                                this.thumb_rx = rx;
                                                this.status_text = crate::localized_format!("Cache limpiado ({removed} miniaturas)", "캐시 삭제 완료(미리 보기 {removed}개)"
                                                );
                                            }
                                            Err(e) => {
                                                this.status_text =
                                                    crate::localized_format!("Error limpiando cache: {e}", "캐시 삭제 오류: {e}");
                                            }
                                        }
                                        cx.notify();
                                    }))
                                    .child(
                                        svg()
                                            .path("icons/trash.svg")
                                            .size(px(13.0))
                                            .text_color(rgb(0xfecaca)),
                                    )
                                    .child(tr("Limpiar cache", "캐시 지우기")),
                            ),
                    ),
            )
            .child(
                div()
                    .p_4()
                    .rounded_xl()
                    .bg(self.glass_panel_rgba(0x161b28, 0x62))
                    .border_1()
                    .border_color(rgba(0xffffff16))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(0xf8fafc))
                            .child(tr("Atajos de teclado", "키보드 단축키")),
                    )
                    .child(prop_row(tr("Espacio", "스페이스바"), tr("Reproducir / Pausar", "재생 / 일시 정지").into()))
                    .child(prop_row(tr("Izquierda / Derecha", "왼쪽 / 오른쪽"), tr("Retroceder / Avanzar 5s", "5초 뒤로 / 앞으로").into()))
                    .child(prop_row(tr("Arriba / Abajo", "위 / 아래"), tr("Subir / Bajar volumen", "볼륨 높이기 / 낮추기").into()))
                    .child(prop_row("M", tr("Silenciar", "음소거").into()))
                    .child(prop_row("F", tr("Pantalla completa", "전체 화면").into()))
                    .child(prop_row("O", tr("Abrir archivo", "파일 열기").into()))
                    .child(prop_row("Esc", tr("Cerrar propiedades / Volver a biblioteca", "속성 닫기 / 라이브러리로 돌아가기").into())),
            )
    }

    fn render_library_grid(&self, avail_w: f32, cx: &mut Context<Self>) -> Vec<gpui::AnyElement> {
        let query = self.search_query.trim().to_ascii_lowercase();
        let filtered: Vec<(usize, &MediaEntry)> = self
            .library
            .iter()
            .enumerate()
            .filter(|(_, m)| match self.section {
                NavSection::Music => m.is_audio,
                NavSection::Videos => !m.is_audio,
                _ => true,
            })
            .filter(|(_, m)| query.is_empty() || m.name.to_ascii_lowercase().contains(&query))
            .take(120)
            .collect();

        if filtered.is_empty() {
            let empty_msg = if self.is_scanning && self.library.is_empty() {
                tr("Cargando biblioteca...", "라이브러리 불러오는 중...")
            } else {
                tr("No se encontraron archivos multimedia con estos filtros.", "이 필터와 일치하는 미디어 파일이 없습니다.")
            };
            return vec![div()
                .w_full()
                .py_10()
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(rgb(0x94a3b8))
                .child(empty_msg)
                .into_any_element()];
        }

        let (target_w, card_h, thumb_h) = match self.config.grid_size.as_str() {
            "compact" => (155.0, 164.0, 90.0),
            "large" => (235.0, 226.0, 142.0),
            _ => (185.0, 192.0, 112.0),
        };
        let gap = 14.0;
        let cols = ((avail_w + gap) / (target_w + gap)).floor().max(1.0);
        let card_w = ((avail_w - gap * (cols - 1.0)) / cols).floor().max(120.0);

        let mut groups: Vec<(String, Vec<(usize, &MediaEntry)>)> = Vec::new();
        for (idx, item) in filtered {
            let label = match self.config.sort_mode.as_str() {
                "name_asc" => item.name_group().to_string(),
                "size_desc" => item.size_group().to_string(),
                _ => item.date_group(),
            };
            if let Some(last) = groups.last_mut() {
                if last.0 == label {
                    last.1.push((idx, item));
                    continue;
                }
            }
            groups.push((label, vec![(idx, item)]));
        }

        groups
            .into_iter()
            .map(|(label, items)| {
                let count = items.len();
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap_2p5()
                    .pb_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xe2e8f0))
                                    .child(label),
                            )
                            .child(
                                div()
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded_full()
                                    .bg(rgba(0xffffff14))
                                    .text_size(px(10.0))
                                    .text_color(rgb(0x94a3b8))
                                    .child(format!("{count}")),
                            )
                            .child(div().flex_1().h(px(1.0)).bg(rgba(0xffffff12))),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_wrap()
                            .items_start()
                            .gap(px(gap))
                            .children(items.into_iter().map(|(idx, item)| {
                                self.render_media_card(idx, item, card_w, card_h, thumb_h, cx)
                                    .into_any_element()
                            })),
                    )
                    .into_any_element()
            })
            .collect()
    }

    fn render_library_mode(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let expanded = self.config.sidebar_expanded;
        let sidebar_w = if expanded { 200.0 } else { 58.0 };
        let viewport_w = (window.viewport_size().width.to_f64() as f32).max(600.0);
        let avail_w = (viewport_w - sidebar_w - 54.0).max(240.0);

        let section_title = match self.section {
            NavSection::Home => tr("Inicio", "홈"),
            NavSection::Music => tr("Musica", "음악"),
            NavSection::Videos => tr("Videos", "동영상"),
            NavSection::Queue => tr("Cola de reproduccion", "재생 대기열"),
            NavSection::Playlists => tr("Playlists", "재생 목록"),
            NavSection::Settings => tr("Configuracion", "설정"),
        };

        let show_toolbar = matches!(
            self.section,
            NavSection::Home | NavSection::Music | NavSection::Videos
        );

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(if self.config.bg_style == "opaque" {
                rgba((self.config.solid_color << 8) | 0xff)
            } else {
                self.glass_panel_rgba(0x0d1018, 0x56)
            })
            .child(self.render_custom_titlebar(cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(
                        div()
                            .w(px(sidebar_w))
                            .flex_shrink_0()
                            .h_full()
                            .bg(self.glass_panel_rgba(0x0a0d14, 0x62))
                            .border_r_1()
                            .border_color(rgba(0xffffff12))
                            .px(px(if expanded { 10.0 } else { 8.0 }))
                            .py_3()
                            .flex()
                            .flex_col()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .when(expanded, |d| d.justify_between().px_1())
                                            .when(!expanded, |d| d.justify_center())
                                            .child(
                                                div()
                                                    .id("sidebar-toggle")
                                                    .cursor_pointer()
                                                    .size(px(30.0))
                                                    .rounded_md()
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .hover(|h| h.bg(rgba(0xffffff16)))
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.config.sidebar_expanded =
                                                            !this.config.sidebar_expanded;
                                                        let _ = this.config.save();
                                                        cx.notify();
                                                    }))
                                                    .child(
                                                        svg()
                                                            .path("icons/sidebar.svg")
                                                            .size(px(15.0))
                                                            .text_color(rgb(0xcbd5e1)),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(self.nav_item(
                                                "nav-home",
                                                tr("Inicio", "홈"),
                                                "icons/home.svg",
                                                NavSection::Home,
                                                expanded,
                                                cx,
                                            ))
                                            .child(self.nav_item(
                                                "nav-music",
                                                tr("Musica", "음악"),
                                                "icons/music.svg",
                                                NavSection::Music,
                                                expanded,
                                                cx,
                                            ))
                                            .child(self.nav_item(
                                                "nav-videos",
                                                tr("Videos", "동영상"),
                                                "icons/video.svg",
                                                NavSection::Videos,
                                                expanded,
                                                cx,
                                            ))
                                            .child(self.nav_item(
                                                "nav-queue",
                                                tr("Cola", "대기열"),
                                                "icons/playlist.svg",
                                                NavSection::Queue,
                                                expanded,
                                                cx,
                                            ))
                                            .child(self.nav_item(
                                                "nav-playlists",
                                                tr("Playlists", "재생 목록"),
                                                "icons/folder.svg",
                                                NavSection::Playlists,
                                                expanded,
                                                cx,
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .id("nav-support")
                                            .cursor_pointer()
                                            .h(px(36.0))
                                            .px(px(if expanded { 10.0 } else { 0.0 }))
                                            .rounded_lg()
                                            .bg(rgba(if self.show_support_dialog {
                                                0xa5b4fc24
                                            } else {
                                                0x00000000
                                            }))
                                            .flex()
                                            .items_center()
                                            .when(!expanded, |d| d.justify_center())
                                            .gap_3()
                                            .text_xs()
                                            .text_color(rgb(0xcbd5e1))
                                            .hover(|h| h.bg(rgba(0xffffff14)))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.show_support_dialog = true;
                                                this.search_focused = false;
                                                this.hex_input_focused = false;
                                                cx.notify();
                                            }))
                                            .child(
                                                svg()
                                                    .path("icons/support.svg")
                                                    .size(px(16.0))
                                                    .text_color(rgb(0xf472b6)),
                                            )
                                            .when(expanded, |d| d.child(tr("Apoyar", "후원"))),
                                    )
                                    .child(self.nav_item(
                                        "nav-settings",
                                        tr("Configuracion", "설정"),
                                        "icons/settings.svg",
                                        NavSection::Settings,
                                        expanded,
                                        cx,
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .flex_col()
                            .p_5()
                            .gap_3p5()
                            .child(
                                div()
                                    .text_xl()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(0xf8fafc))
                                    .child(section_title),
                            )
                            .when(show_toolbar, |col| col.child(self.render_toolbar(cx)))
                            .child(
                                div()
                                    .id("grid-scroll")
                                    .flex_1()
                                    .min_h_0()
                                    .overflow_y_scroll()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .children(match self.section {
                                        NavSection::Settings => {
                                            vec![self.render_settings_view(cx).into_any_element()]
                                        }
                                        NavSection::Queue => {
                                            vec![self.render_queue_view(cx).into_any_element()]
                                        }
                                        NavSection::Playlists => {
                                            vec![self.render_playlists_view(cx).into_any_element()]
                                        }
                                        _ => self.render_library_grid(avail_w, cx),
                                    }),
                            )
                            .when(self.current_path.is_some(), |col| {
                                col.child(
                                    div()
                                        .pt_1()
                                        .flex_shrink_0()
                                        .child(self.render_mini_player(cx)),
                                )
                            }),
                    ),
            )
    }

    fn render_support_dialog(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("support-modal-backdrop")
            .absolute()
            .inset_0()
            .bg(rgba(0x00000088))
            .flex()
            .items_center()
            .justify_center()
            .on_click(cx.listener(|this, _, _, cx| {
                this.show_support_dialog = false;
                cx.notify();
            }))
            .child(
                div()
                    .id("support-modal-card")
                    .w(px(440.0))
                    .p_6()
                    .rounded_2xl()
                    .bg(rgba(0x141824f2))
                    .border_1()
                    .border_color(rgba(0xa5b4fc55))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .on_click(|_, _, _| {})
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2p5()
                                    .child(
                                        svg()
                                            .path("icons/support.svg")
                                            .size(px(20.0))
                                            .text_color(rgb(0xf472b6)),
                                    )
                                    .child(
                                        div()
                                            .text_base()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(0xf8fafc))
                                            .child(tr("Apoyar a KinoPlay", "KinoPlay 후원")),
                                    ),
                            )
                            .child(
                                div()
                                    .id("support-modal-x")
                                    .cursor_pointer()
                                    .size(px(26.0))
                                    .rounded_md()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .hover(|h| h.bg(rgba(0xffffff1a)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_support_dialog = false;
                                        cx.notify();
                                    }))
                                    .child(
                                        svg()
                                            .path("icons/close.svg")
                                            .size(px(12.0))
                                            .text_color(rgb(0x94a3b8)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0xcbd5e1))
                            .child(tr("¿Deseas apoyar este proyecto? KinoPlay es 100% nativo en Rust, sin anuncios y hecho con pasion. Tu apoyo en Ko-fi ayuda a seguir mejorandolo.", "이 프로젝트를 후원하시겠습니까? KinoPlay는 광고 없이 Rust로 직접 개발한 앱입니다. Ko-fi 후원은 지속적인 개발과 개선에 도움이 됩니다.")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .child(
                                div()
                                    .id("support-modal-close")
                                    .cursor_pointer()
                                    .px_3()
                                    .py_2()
                                    .rounded_lg()
                                    .bg(rgba(0xffffff14))
                                    .text_xs()
                                    .text_color(rgb(0xcbd5e1))
                                    .hover(|h| h.bg(rgba(0xffffff22)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_support_dialog = false;
                                        cx.notify();
                                    }))
                                    .child(tr("Cerrar", "닫기")),
                            )
                            .child(
                                div()
                                    .id("support-modal-kofi")
                                    .cursor_pointer()
                                    .px_3p5()
                                    .py_2()
                                    .rounded_lg()
                                    .bg(rgba(0xa5b4fc38))
                                    .border_1()
                                    .border_color(rgba(0xa5b4fc77))
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xffffff))
                                    .hover(|h| h.bg(rgba(0xa5b4fc55)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        #[cfg(target_os = "windows")]
                                        {
                                            use std::os::windows::process::CommandExt;
                                            let _ = std::process::Command::new("cmd")
                                                .args(["/C", "start", "", "https://ko-fi.com/leonsivana"])
                                                .creation_flags(0x08000000)
                                                .spawn();
                                        }
                                        this.support_thanked = true;
                                        this.status_text = tr("Gracias por apoyar KinoPlay!", "KinoPlay를 후원해 주셔서 감사합니다!").into();
                                        this.show_support_dialog = false;
                                        cx.notify();
                                    }))
                                    .child(
                                        svg()
                                            .path("icons/support.svg")
                                            .size(px(14.0))
                                            .text_color(rgb(0xf472b6)),
                                    )
                                    .child(tr("Apoyar en Ko-fi (ko-fi.com/leonsivana)", "Ko-fi에서 후원하기 (ko-fi.com/leonsivana)")),
                            ),
                    ),
            )
    }

    fn render_player_mode(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current_frame = self
            .engine
            .shared
            .frame
            .lock()
            .ok()
            .and_then(|g| g.clone());

        let filename = self
            .current_path
            .as_ref()
            .and_then(|p| p.file_name().and_then(|n| n.to_str()))
            .unwrap_or("KinoPlay")
            .to_string();

        let show_overlays =
            self.controls_visible || self.paused || self.show_queue_drawer || self.show_properties;

        div()
            .id("player-root")
            .size_full()
            .relative()
            .bg(rgb(0x000000))
            .on_mouse_move(cx.listener(|this, _: &MouseMoveEvent, _, cx| {
                this.last_mouse_move = Instant::now();
                if !this.controls_visible {
                    this.controls_visible = true;
                    cx.notify();
                }
            }))
            .child(
                div()
                    .id("full-video-canvas")
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_pause();
                        cx.notify();
                    }))
                    .children(if let Some(frame) = current_frame {
                        vec![img(ImageSource::Render(frame))
                            .size_full()
                            .object_fit(ObjectFit::Contain)
                            .into_any_element()]
                    } else {
                        vec![div()
                            .text_sm()
                            .text_color(rgb(0x64748b))
                            .child(self.status_text.clone())
                            .into_any_element()]
                    }),
            )
            .when(show_overlays, |root| {
                root.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .px_4()
                        .py_2p5()
                        .bg(rgba(0x00000099))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .min_w_0()
                                .flex_1()
                                .child(
                                    self.icon_btn(
                                        "player-collapse",
                                        "icons/chevron-down.svg",
                                        false,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.mode = ViewMode::Library;
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    self.icon_btn(
                                        "player-queue",
                                        "icons/playlist.svg",
                                        self.show_queue_drawer,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_queue_drawer = !this.show_queue_drawer;
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .h_full()
                                        .min_w_0()
                                        .flex()
                                        .items_center()
                                        .window_control_area(WindowControlArea::Drag)
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(0xf8fafc))
                                        .child(truncate_name(&filename, 64)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    self.icon_btn(
                                        "player-props",
                                        "icons/info.svg",
                                        self.show_properties,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_properties = !this.show_properties;
                                        cx.notify();
                                    })),
                                )
                                .child(self.render_window_controls("pwin", cx)),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .bottom(px(14.0))
                        .left(px(16.0))
                        .right(px(16.0))
                        .child(self.render_player_controls(cx)),
                )
            })
            .when(self.show_queue_drawer, |root| {
                let drawer_items: Vec<MediaEntry> = if !self.queue.is_empty() {
                    self.queue.clone()
                } else {
                    let mut list: Vec<MediaEntry> = Vec::new();
                    if let Some(ref cur) = self.current_path {
                        if let Some(parent) = cur.parent() {
                            list = self
                                .library
                                .iter()
                                .filter(|m| m.path.parent() == Some(parent))
                                .take(50)
                                .cloned()
                                .collect();
                        }
                        if !list.iter().any(|m| &m.path == cur) {
                            list.insert(
                                0,
                                MediaEntry {
                                    path: cur.clone(),
                                    name: cur
                                        .file_name()
                                        .and_then(|n| n.to_str())
                                        .unwrap_or(tr("Actual", "현재"))
                                        .to_string(),
                                    is_audio: false,
                                    thumb_path: None,
                                    size_mb: self.info.size_mb,
                                    modified_secs: 0,
                                },
                            );
                        }
                    }
                    if list.is_empty() {
                        list = self.library.iter().take(50).cloned().collect();
                    }
                    list
                };
                let count = drawer_items.len();
                root.child(
                    div()
                        .id("player-queue-drawer")
                        .absolute()
                        .top(px(52.0))
                        .left(px(16.0))
                        .bottom(px(110.0))
                        .w(px(300.0))
                        .rounded_xl()
                        .bg(rgba(0x111420ee))
                        .border_1()
                        .border_color(rgba(0xffffff22))
                        .p_3()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .on_mouse_down(gpui::MouseButton::Left, cx.listener(|_, _, _, cx| {
                            cx.stop_propagation();
                        }))
                        .on_click(cx.listener(|_, _, _, cx| {
                            cx.stop_propagation();
                        }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(0xf1f5f9))
                                        .child(crate::localized_format!("Cola ({count})", "대기열 ({count})")),
                                )
                                .child(
                                    div()
                                        .id("qd-close")
                                        .cursor_pointer()
                                        .px_2()
                                        .py_1()
                                        .rounded_md()
                                        .hover(|h| h.bg(rgba(0xffffff1a)))
                                        .text_xs()
                                        .text_color(rgb(0x94a3b8))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.show_queue_drawer = false;
                                            cx.notify();
                                        }))
                                        .child(tr("Cerrar", "닫기")),
                                ),
                        )
                        .child(
                            div()
                                .id("queue-drawer-scroll")
                                .flex_1()
                                .overflow_y_scroll()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .children(drawer_items.into_iter().enumerate().map(|(i, m)| {
                                    let p = m.path.clone();
                                    let active = self.current_path.as_ref() == Some(&p);
                                    div()
                                        .id(SharedString::from(format!("qd-{i}")))
                                        .cursor_pointer()
                                        .px_2p5()
                                        .py_1p5()
                                        .rounded_md()
                                        .bg(rgba(if active { 0xa5b4fc33 } else { 0x00000000 }))
                                        .hover(|h| h.bg(rgba(0xffffff18)))
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .text_xs()
                                        .text_color(rgb(if active { 0xffffff } else { 0xe2e8f0 }))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.open_media(p.clone(), true);
                                            cx.notify();
                                        }))
                                        .child(truncate_name(&m.name, 28))
                                        .child(
                                            div()
                                                .text_size(px(10.0))
                                                .text_color(rgb(0x94a3b8))
                                                .child(if m.is_audio { tr("Audio", "오디오") } else { tr("Video", "동영상") }),
                                        )
                                })),
                        ),
                )
            })
    }
}

impl Render for RustyPlayApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bg_key = (self.mode, self.config.bg_style.clone());
        if self.last_bg_key.as_ref() != Some(&bg_key) {
            let appearance = match self.mode {
                ViewMode::Library => bg_appearance_from_style(&self.config.bg_style),
                ViewMode::Player => WindowBackgroundAppearance::Opaque,
            };
            window.set_background_appearance(appearance);
            self.last_bg_key = Some(bg_key);
        }

        if let Ok(guard) = self.engine.shared.frame.lock() {
            if let Some(ref current) = *guard {
                let changed = self
                    .last_rendered_frame
                    .as_ref()
                    .map(|prev| prev.id != current.id)
                    .unwrap_or(true);
                if changed {
                    if let Some(old) = self.last_rendered_frame.replace(Arc::clone(current)) {
                        let _ = window.drop_image(old);
                    }
                }
            }
        }

        div()
            .id("kinoplay-root")
            .size_full()
            .relative()
            .text_color(rgb(0xf8fafc))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                let typing_search = this.search_focused && this.mode == ViewMode::Library;
                let typing_hex = this.hex_input_focused && this.mode == ViewMode::Library;

                if typing_search || typing_hex {
                    let key = ev.keystroke.key.as_str();
                    if typing_hex {
                        match key {
                            "escape" => this.hex_input_focused = false,
                            "backspace" => {
                                this.hex_input.pop();
                            }
                            "enter" => {
                                if let Ok(parsed) = u32::from_str_radix(this.hex_input.trim(), 16) {
                                    this.config.solid_color = parsed & 0xffffff;
                                    let _ = this.config.save();
                                }
                                this.hex_input_focused = false;
                            }
                            _ => {
                                if this.hex_input.len() < 6 {
                                    let ch_opt = ev
                                        .keystroke
                                        .key_char
                                        .as_deref()
                                        .and_then(|s| s.chars().next())
                                        .or_else(|| {
                                            if key.len() == 1 {
                                                key.chars().next()
                                            } else {
                                                None
                                            }
                                        });
                                    if let Some(c) = ch_opt {
                                        if c.is_ascii_hexdigit() {
                                            this.hex_input.push(c.to_ascii_lowercase());
                                            if this.hex_input.len() == 6 {
                                                if let Ok(parsed) =
                                                    u32::from_str_radix(&this.hex_input, 16)
                                                {
                                                    this.config.solid_color = parsed & 0xffffff;
                                                    let _ = this.config.save();
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        cx.notify();
                        return;
                    }

                    match key {
                        "escape" => {
                            if !this.search_query.is_empty() {
                                this.search_query.clear();
                            } else {
                                this.search_focused = false;
                            }
                        }
                        "backspace" => {
                            this.search_query.pop();
                        }
                        "enter" => {
                            this.search_focused = false;
                        }
                        "space" => {
                            this.search_query.push(' ');
                        }
                        _ => {
                            if let Some(ch) = &ev.keystroke.key_char {
                                if !ch.chars().any(|c| c.is_control()) {
                                    this.search_query.push_str(ch);
                                }
                            } else if key.len() == 1 {
                                this.search_query.push_str(key);
                            }
                        }
                    }
                    cx.notify();
                    return;
                }

                match ev.keystroke.key.as_str() {
                    "space" => this.toggle_pause(),
                    "left" => {
                        let p = this.current_secs() - 5.0;
                        this.seek_to(p);
                    }
                    "right" => {
                        let p = this.current_secs() + 5.0;
                        this.seek_to(p);
                    }
                    "up" => this.set_volume(this.volume + 0.1),
                    "down" => this.set_volume(this.volume - 0.1),
                    "m" => this.toggle_mute(),
                    "f" => window.toggle_fullscreen(),
                    "o" => this.open_file_dialog(),
                    "escape" => {
                        if this.show_support_dialog {
                            this.show_support_dialog = false;
                        } else if this.show_properties {
                            this.show_properties = false;
                        } else if this.mode == ViewMode::Player {
                            this.mode = ViewMode::Library;
                        }
                    }
                    _ => {}
                }
                cx.notify();
            }))
            .child(match self.mode {
                ViewMode::Library => self.render_library_mode(window, cx).into_any_element(),
                ViewMode::Player => self.render_player_mode(cx).into_any_element(),
            })
            .when(self.show_properties, |root| {
                root.child(self.render_properties_overlay(cx))
            })
            .when(self.show_support_dialog, |root| {
                root.child(self.render_support_dialog(cx))
            })
    }
}

fn bg_appearance_from_style(style: &str) -> WindowBackgroundAppearance {
    match style {
        "transparent" => WindowBackgroundAppearance::Transparent,
        "opaque" => WindowBackgroundAppearance::Opaque,
        _ => WindowBackgroundAppearance::Blurred,
    }
}

fn truncate_name(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else {
        let truncated: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{truncated}…")
    }
}

fn prop_row(label: &'static str, val: String) -> impl IntoElement {
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap_2()
        .text_size(px(11.5))
        .child(div().text_color(rgb(0x94a3b8)).child(label))
        .child(
            div()
                .flex_1()
                .text_right()
                .text_color(rgb(0xe2e8f0))
                .child(val),
        )
}

fn format_time(secs: f64) -> String {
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

fn main() {
    let args = launch::LaunchArgs::parse(std::env::args_os().skip(1));
    if args.uninstall {
        let _ = unregister_windows_file_associations();
        return;
    }

    let look_path = std::env::var_os("RUSTYFILES_LOOK").map(PathBuf::from);
    let host_language = launch::host_language(look_path.as_deref(), args.language.as_deref());
    let initial_file = args.initial_file;
    let config = PlayerConfig::load();
    i18n::initialize(&config.language, host_language.as_deref());

    Application::with_platform(gpui_platform::current_platform(false))
        .with_assets(PlayerAssets)
        .run(move |cx: &mut App| {
            let initial_bg = if initial_file.is_some() {
                WindowBackgroundAppearance::Opaque
            } else {
                bg_appearance_from_style(&config.bg_style)
            };
            let bounds = Bounds::centered(None, Size::new(px(1120.0), px(700.0)), cx);
            let open_task = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_background: initial_bg,
                    titlebar: Some(TitlebarOptions {
                        title: Some("KinoPlay".into()),
                        appears_transparent: true,
                        ..Default::default()
                    }),
                    focus: true,
                    show: true,
                    ..Default::default()
                },
                move |_, cx| cx.new(|cx| RustyPlayApp::new(initial_file.clone(), cx)),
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
