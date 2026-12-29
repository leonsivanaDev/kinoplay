use gpui::{
    div, img, percentage, prelude::*, px, rgb, rgba, svg, Context, FontWeight, ImageSource,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ObjectFit, SharedString,
    Transformation, Window, WindowControlArea,
};
use std::time::Instant;

use crate::{format_time, truncate_name, KinoPlayApp, ViewMode};

impl KinoPlayApp {
    pub(crate) fn render_player_mode(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let th = self.app_theme();
        let is_audio = self.info.width == 0
            || self
                .current_path
                .as_ref()
                .map(|p| crate::player::is_audio_path(p))
                .unwrap_or(false);

        let filename = self
            .current_path
            .as_ref()
            .and_then(|p| p.file_name().and_then(|n| n.to_str()))
            .unwrap_or("KinoPlay")
            .to_string();
        let display_title = if !self.info.title.is_empty() {
            self.info.title.clone()
        } else {
            filename
                .rsplit_once('.')
                .map(|(stem, _)| stem.to_string())
                .unwrap_or(filename.clone())
        };
        let display_artist = if !self.info.artist.is_empty() {
            self.info.artist.clone()
        } else {
            format!("{} · Audio", self.info.codec)
        };

        let show_overlays = is_audio
            || self.controls_visible
            || self.paused
            || self.show_queue_drawer
            || self.show_properties
            || self.show_audio_cc_popover;

        let cur_secs = self.current_secs();
        let active_sub = if !is_audio && self.subtitles_enabled {
            self.subtitles
                .iter()
                .find(|c| cur_secs >= c.start && cur_secs <= c.end)
                .map(|c| c.text.clone())
        } else {
            None
        };

        let current_cover = self.current_cover_path.clone().or_else(|| {
            self.current_path.as_ref().and_then(|cur| {
                self.library
                    .iter()
                    .find(|m| &m.path == cur)
                    .and_then(|m| m.thumb_path.clone())
            })
        });

        let current_frame = if !is_audio {
            self.engine.shared.frame.lock().ok().and_then(|g| g.clone())
        } else {
            None
        };

        let pill_bg = if th.is_dark {
            rgba(0x211D1AF0)
        } else {
            rgba(0xFAF7F2F5)
        };
        let pill_border = th.border;

        div()
            .id("player-root")
            .size_full()
            .relative()
            .bg(if is_audio { th.music_bg } else { rgb(0x000000) })
            .on_mouse_move(cx.listener(|this, _: &MouseMoveEvent, _, cx| {
                this.last_mouse_move = Instant::now();
                if !this.controls_visible {
                    this.controls_visible = true;
                    cx.notify();
                }
            }))
            .child(if is_audio {
                // Music Player Centerpiece: Circular Vinyl Disc (Image 2 + user request)
                let disc_size = 276.0 - (self.disc_pulse * 12.0);
                div()
                    .id("music-center-stage")
                    .size_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .pb(px(90.0))
                    .gap_4()
                    .child(
                        div()
                            .id("music-vinyl-disc")
                            .cursor_pointer()
                            .size(px(disc_size))
                            .rounded_full()
                            .relative()
                            .overflow_hidden()
                            .bg(th.bg_card)
                            .border_4()
                            .border_color(if self.paused { th.border } else { th.accent_soft_border })
                            .shadow_lg()
                            .flex()
                            .items_center()
                            .justify_center()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_pause();
                                cx.stop_propagation();
                                cx.notify();
                            }))
                            .children(if let Some(cover) = current_cover {
                                vec![img(cover)
                                    .size_full()
                                    .rounded_full()
                                    .object_fit(ObjectFit::Cover)
                                    .into_any_element()]
                            } else {
                                vec![div()
                                    .size_full()
                                    .rounded_full()
                                    .bg(th.accent_soft)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        svg()
                                            .path("icons/music.svg")
                                            .size(px(72.0))
                                            .text_color(th.accent),
                                    )
                                    .into_any_element()]
                            })
                            // Subtle rotating vinyl ring indicator
                            .child(
                                div()
                                    .absolute()
                                    .inset_2()
                                    .rounded_full()
                                    .border_1()
                                    .border_color(rgba(0xffffff33))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        svg()
                                            .path("icons/repeat.svg")
                                            .size(px(disc_size - 24.0))
                                            .text_color(rgba(0xffffff14))
                                            .with_transformation(Transformation::rotate(percentage(
                                                self.disc_angle,
                                            ))),
                                    ),
                            )
                            // Vinyl center spindle hole
                            .child(
                                div()
                                    .absolute()
                                    .size(px(34.0))
                                    .rounded_full()
                                    .bg(th.music_bg)
                                    .border_2()
                                    .border_color(th.border)
                                    .shadow_sm()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        div()
                                            .size(px(10.0))
                                            .rounded_full()
                                            .bg(if self.paused { th.text_muted } else { th.accent }),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(24.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(th.text_primary)
                                    .child(truncate_name(&display_title, 48)),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(th.text_secondary)
                                    .child(truncate_name(&display_artist, 52)),
                            ),
                    )
                    .into_any_element()
            } else {
                // Video Canvas (Image 1)
                div()
                    .id("full-video-canvas")
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .on_click(cx.listener(|this, ev: &gpui::ClickEvent, window, cx| {
                        let pos = ev.position();
                        let py: f32 = pos.y.into();
                        let px_pos: f32 = pos.x.into();
                        let sz = window.viewport_size();
                        let vh: f32 = sz.height.into();
                        let vw: f32 = sz.width.into();
                        // Ignore clicks in top bar, bottom bar, or open Up Next drawer
                        if py < 64.0 || py > (vh - 132.0) {
                            return;
                        }
                        if this.show_queue_drawer && px_pos > (vw - 320.0) {
                            return;
                        }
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
                            .text_color(rgb(0x94a3b8))
                            .child(self.status_text.clone())
                            .into_any_element()]
                    })
                    .into_any_element()
            })
            // Floating Top Pills (outside Window Controls so Min/Max/Close work 100%)
            .when(show_overlays, |root| {
                root.child(
                    div()
                        .id("player-top-bar")
                        .absolute()
                        .top(px(16.0))
                        .left(px(18.0))
                        .right(px(18.0))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            // Top-left title pill + Minimize to Mini-Player
                            div()
                                .id("player-back-pill")
                                .occlude()
                                .cursor_pointer()
                                .h(px(34.0))
                                .px_3p5()
                                .rounded_full()
                                .bg(pill_bg)
                                .border_1()
                                .border_color(pill_border)
                                .shadow_sm()
                                .flex()
                                .items_center()
                                .gap_2()
                                .hover(|h| h.bg(th.bg_card))
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.save_recent_position();
                                    this.mode = ViewMode::Library;
                                    this.show_queue_drawer = false;
                                    this.show_properties = false;
                                    this.show_audio_cc_popover = false;
                                    cx.stop_propagation();
                                    cx.notify();
                                }))
                                .child(
                                    svg()
                                        .path("icons/chevron-down.svg")
                                        .size(px(14.0))
                                        .text_color(th.text_secondary),
                                )
                                .child(
                                    svg()
                                        .path(if is_audio { "icons/music.svg" } else { "icons/film.svg" })
                                        .size(px(14.0))
                                        .text_color(th.accent),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(th.text_primary)
                                        .child(if is_audio {
                                            "Hi-Fi Audio".to_string()
                                        } else {
                                            truncate_name(&display_title, 36)
                                        }),
                                ),
                        )
                        .child(
                            // Draggable middle spacer
                            div()
                                .flex_1()
                                .h(px(34.0))
                                .window_control_area(WindowControlArea::Drag),
                        )
                        .child(
                            // Top-right pills + Window controls
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .when(!is_audio, |d| {
                                    d.child(
                                        self.player_top_pill(
                                            "pill-audio-cc",
                                            "icons/subtitles.svg",
                                            "Audio & CC",
                                            self.show_audio_cc_popover,
                                            pill_bg,
                                            th,
                                        )
                                        .occlude()
                                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.show_audio_cc_popover = !this.show_audio_cc_popover;
                                            this.show_properties = false;
                                            cx.stop_propagation();
                                            cx.notify();
                                        })),
                                    )
                                })
                                .child(
                                    self.player_top_pill(
                                        "pill-cast-info",
                                        "icons/cast.svg",
                                        if is_audio { "Monitors" } else { "Cast" },
                                        self.show_properties,
                                        pill_bg,
                                        th,
                                    )
                                    .occlude()
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_properties = !this.show_properties;
                                        this.show_audio_cc_popover = false;
                                        cx.stop_propagation();
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    self.player_top_pill(
                                        "pill-playlist",
                                        "icons/playlist.svg",
                                        "Playlist",
                                        self.show_queue_drawer,
                                        pill_bg,
                                        th,
                                    )
                                    .occlude()
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_queue_drawer = !this.show_queue_drawer;
                                        cx.stop_propagation();
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    div()
                                        .id("pwin-pill")
                                        .h(px(34.0))
                                        .px_1p5()
                                        .rounded_full()
                                        .bg(pill_bg)
                                        .border_1()
                                        .border_color(pill_border)
                                        .shadow_sm()
                                        .flex()
                                        .items_center()
                                        .child(self.render_window_controls(
                                            "pwin",
                                            th.text_primary,
                                            th.win_hover,
                                            window,
                                            cx,
                                        )),
                                ),
                        ),
                )
            })
            // Subtitle pill above bottom bar
            .when_some(active_sub, |root, sub_text| {
                root.child(
                    div()
                        .absolute()
                        .bottom(px(120.0))
                        .left_0()
                        .right_0()
                        .flex()
                        .justify_center()
                        .px_8()
                        .child(
                            div()
                                .px_4()
                                .py_1p5()
                                .rounded_lg()
                                .bg(rgba(0x141210CC))
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(0xffffff))
                                .child(sub_text),
                        ),
                )
            })
            // Floating Up Next Drawer (Right side, Image 1)
            .when(self.show_queue_drawer, |root| {
                let drawer_items = self.up_next_items();
                root.child(
                    div()
                        .id("up-next-drawer")
                        .occlude()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .absolute()
                        .top(px(62.0))
                        .right(px(18.0))
                        .bottom(px(124.0))
                        .w(px(292.0))
                        .rounded_2xl()
                        .bg(th.overlay_glass)
                        .border_1()
                        .border_color(th.border)
                        .shadow_lg()
                        .p_3p5()
                        .flex()
                        .flex_col()
                        .gap_2p5()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .px_1()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(th.text_primary)
                                        .child("Up Next"),
                                )
                                .child(
                                    div()
                                        .id("close-up-next")
                                        .cursor_pointer()
                                        .size(px(26.0))
                                        .rounded_full()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .hover(|h| h.bg(th.pill_bg))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.show_queue_drawer = false;
                                            cx.notify();
                                        }))
                                        .child(
                                            svg()
                                                .path("icons/close.svg")
                                                .size(px(13.0))
                                                .text_color(th.text_secondary),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .id("up-next-list")
                                .flex_1()
                                .overflow_y_scroll()
                                .flex()
                                .flex_col()
                                .gap_1p5()
                                .children(drawer_items.into_iter().enumerate().map(|(i, item)| {
                                    let is_cur = self.current_path.as_ref() == Some(&item.path);
                                    let p_play = item.path.clone();
                                    let p_rem = item.path.clone();
                                    let dur_label = if item.duration_secs > 0.0 {
                                        format_time(item.duration_secs)
                                    } else {
                                        format!("{:.1} MB", item.size_mb)
                                    };
                                    div()
                                        .id(SharedString::from(format!("up-next-{i}")))
                                        .cursor_pointer()
                                        .p_2()
                                        .rounded_xl()
                                        .bg(if is_cur { th.accent_soft } else { th.bg_card })
                                        .border_1()
                                        .border_color(if is_cur {
                                            th.accent_soft_border
                                        } else {
                                            th.border
                                        })
                                        .flex()
                                        .items_center()
                                        .gap_2p5()
                                        .hover(|h| h.bg(if is_cur { th.accent_soft } else { th.pill_bg }))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.open_media(p_play.clone(), true);
                                            cx.notify();
                                        }))
                                        .child(
                                            div()
                                                .w(px(52.0))
                                                .h(px(34.0))
                                                .rounded_lg()
                                                .overflow_hidden()
                                                .bg(th.pill_bg)
                                                .flex_shrink_0()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .children(if let Some(ref thumb) = item.thumb_path {
                                                    vec![img(thumb.clone())
                                                        .size_full()
                                                        .object_fit(ObjectFit::Cover)
                                                        .into_any_element()]
                                                } else {
                                                    vec![svg()
                                                        .path(if item.is_audio {
                                                            "icons/music.svg"
                                                        } else {
                                                            "icons/video.svg"
                                                        })
                                                        .size(px(14.0))
                                                        .text_color(th.accent)
                                                        .into_any_element()]
                                                }),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .flex()
                                                .flex_col()
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(th.text_primary)
                                                        .child(truncate_name(&item.name, 22)),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(10.5))
                                                        .text_color(th.text_secondary)
                                                        .child(dur_label),
                                                ),
                                        )
                                        .when(!is_cur, |row| {
                                            row.child(
                                                div()
                                                    .id(SharedString::from(format!("up-next-rm-{i}")))
                                                    .cursor_pointer()
                                                    .size(px(22.0))
                                                    .rounded_full()
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .hover(|h| h.bg(th.pill_bg))
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.queue.retain(|q| q.path != p_rem);
                                                        cx.notify();
                                                    }))
                                                    .child(
                                                        svg()
                                                            .path("icons/close.svg")
                                                            .size(px(11.0))
                                                            .text_color(th.text_muted),
                                                    ),
                                            )
                                        })
                                })),
                        ),
                )
            })
            // Audio & CC Popover
            .when(self.show_audio_cc_popover, |root| {
                root.child(
                    div()
                        .id("audio-cc-popover")
                        .occlude()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .absolute()
                        .top(px(62.0))
                        .right(px(220.0))
                        .w(px(240.0))
                        .rounded_2xl()
                        .bg(th.overlay_glass)
                        .border_1()
                        .border_color(th.border)
                        .shadow_lg()
                        .p_3p5()
                        .flex()
                        .flex_col()
                        .gap_2p5()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(th.text_primary)
                                .child("Audio & Subtítulos"),
                        )
                        .child(
                            div()
                                .id("toggle-subs-btn")
                                .cursor_pointer()
                                .p_2p5()
                                .rounded_xl()
                                .bg(if self.subtitles_enabled { th.accent_soft } else { th.bg_card })
                                .border_1()
                                .border_color(th.border)
                                .flex()
                                .items_center()
                                .justify_between()
                                .text_xs()
                                .text_color(th.text_primary)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.subtitles_enabled = !this.subtitles_enabled;
                                    cx.notify();
                                }))
                                .child(if self.subtitles.is_empty() {
                                    "Sin archivo .srt adjunto"
                                } else if self.subtitles_enabled {
                                    "Subtítulos: Activos"
                                } else {
                                    "Subtítulos: Desactivados"
                                })
                                .child(
                                    svg()
                                        .path("icons/check.svg")
                                        .size(px(12.0))
                                        .text_color(if self.subtitles_enabled { th.accent } else { th.text_muted }),
                                ),
                        )
                        .child(
                            div()
                                .id("cycle-speed-btn")
                                .cursor_pointer()
                                .p_2p5()
                                .rounded_xl()
                                .bg(th.bg_card)
                                .border_1()
                                .border_color(th.border)
                                .flex()
                                .items_center()
                                .justify_between()
                                .text_xs()
                                .text_color(th.text_primary)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.cycle_speed();
                                    cx.notify();
                                }))
                                .child("Velocidad")
                                .child(format!("{:.2}x", self.speed)),
                        ),
                )
            })
            // Cast / Monitors Info Popover
            .when(self.show_properties, |root| {
                root.child(
                    div()
                        .id("properties-popover")
                        .occlude()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .absolute()
                        .top(px(62.0))
                        .right(px(140.0))
                        .w(px(260.0))
                        .rounded_2xl()
                        .bg(th.overlay_glass)
                        .border_1()
                        .border_color(th.border)
                        .shadow_lg()
                        .p_3p5()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(th.text_primary)
                                .child(if is_audio { "Salida de Audio" } else { "Información de Reproducción" }),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(th.text_secondary)
                                .child(format!("Códec: {} · {:.1} MB", self.info.codec, self.info.size_mb)),
                        )
                        .when(self.info.width > 0, |d| {
                            d.child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(th.text_secondary)
                                    .child(format!("Resolución: {}x{} @ {:.0} fps", self.info.width, self.info.height, self.info.fps)),
                            )
                        })
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(th.text_secondary)
                                .child(format!("Duración: {}", format_time(self.info.duration))),
                        ),
                )
            })
            // Bottom Floating Player Bar (Image 1 & Image 2)
            .when(show_overlays, |root| {
                root.child(
                    div()
                        .absolute()
                        .bottom(px(16.0))
                        .left_0()
                        .right_0()
                        .flex()
                        .justify_center()
                        .px_6()
                        .child(self.render_floating_player_bar(is_audio, th, window, cx)),
                )
            })
    }

    fn player_top_pill(
        &self,
        id: &'static str,
        icon: &'static str,
        label: &'static str,
        active: bool,
        pill_bg: gpui::Rgba,
        th: crate::theme::ThemeColors,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .cursor_pointer()
            .h(px(34.0))
            .px_3p5()
            .rounded_full()
            .bg(if active { th.accent_soft } else { pill_bg })
            .border_1()
            .border_color(if active { th.accent_soft_border } else { th.border })
            .shadow_sm()
            .flex()
            .items_center()
            .gap_1p5()
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(if active { th.accent } else { th.text_primary })
            .hover(|h| h.bg(if active { th.accent_soft } else { th.bg_card }))
            .child(
                svg()
                    .path(icon)
                    .size(px(14.0))
                    .text_color(if active { th.accent } else { th.blue_ok }),
            )
            .child(label)
    }

    fn render_floating_player_bar(
        &self,
        is_audio: bool,
        th: crate::theme::ThemeColors,
        _window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let cur_secs = if self.is_scrubbing {
            self.scrub_secs
        } else {
            self.current_secs()
        };
        let dur_secs = self.info.duration.max(0.01);
        let pct = (cur_secs / dur_secs).clamp(0.0, 1.0) as f32;
        let vol_pct = if self.muted { 0.0 } else { self.volume };

        let cur_path_str = self
            .current_path
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let is_fav = self.config.favorites.contains(&cur_path_str);
        let is_bookmarked = self.config.bookmarks.contains(&cur_path_str);

        div()
            .id("floating-player-bar")
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(|_, _, cx| cx.stop_propagation())
            .w_full()
            .max_w(px(900.0))
            .px_5()
            .py_3p5()
            .rounded_2xl()
            .bg(th.overlay_glass)
            .border_1()
            .border_color(th.border)
            .shadow_lg()
            .flex()
            .flex_col()
            .gap_2p5()
            // Row 1: Timestamps + Seek bar
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .w(px(58.0))
                            .text_size(px(11.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(th.text_secondary)
                            .child(format_time(cur_secs)),
                    )
                    .child(
                        div()
                            .id("seek-bar-track")
                            .flex_1()
                            .h(px(18.0))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                                    cx.stop_propagation();
                                    let win_w: f32 = window.viewport_size().width.into();
                                    let bar_container_w = (win_w - 48.0).min(900.0);
                                    let track_w = (bar_container_w - 40.0 - 140.0).max(100.0);
                                    let left_x = ((win_w - bar_container_w) / 2.0) + 20.0 + 70.0;
                                    let rel_x: f32 = ev.position.x.into();
                                    let ratio = ((rel_x - left_x) / track_w).clamp(0.0, 0.995);
                                    let target = (ratio as f64) * this.info.duration.max(0.0);
                                    this.is_scrubbing = true;
                                    this.scrub_secs = target;
                                    cx.notify();
                                }),
                            )
                            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, window, cx| {
                                if this.is_scrubbing && ev.pressed_button == Some(MouseButton::Left) {
                                    cx.stop_propagation();
                                    let win_w: f32 = window.viewport_size().width.into();
                                    let bar_container_w = (win_w - 48.0).min(900.0);
                                    let track_w = (bar_container_w - 40.0 - 140.0).max(100.0);
                                    let left_x = ((win_w - bar_container_w) / 2.0) + 20.0 + 70.0;
                                    let rel_x: f32 = ev.position.x.into();
                                    let ratio = ((rel_x - left_x) / track_w).clamp(0.0, 0.995);
                                    let target = (ratio as f64) * this.info.duration.max(0.0);
                                    if (target - this.scrub_secs).abs() >= 0.2 {
                                        this.scrub_secs = target;
                                        cx.notify();
                                    }
                                }
                            }))
                            .on_mouse_up(
                                MouseButton::Left,
                                cx.listener(|this, _: &MouseUpEvent, _, cx| {
                                    if this.is_scrubbing {
                                        this.is_scrubbing = false;
                                        let target = this.scrub_secs;
                                        this.seek_to(target);
                                        cx.stop_propagation();
                                        cx.notify();
                                    }
                                }),
                            )
                            .on_mouse_up_out(
                                MouseButton::Left,
                                cx.listener(|this, _: &MouseUpEvent, _, cx| {
                                    if this.is_scrubbing {
                                        this.is_scrubbing = false;
                                        let target = this.scrub_secs;
                                        this.seek_to(target);
                                        cx.notify();
                                    }
                                }),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .h(px(4.0))
                                    .rounded_full()
                                    .bg(th.border)
                                    .relative()
                                    .flex()
                                    .items_center()
                                    .child(
                                        div()
                                            .h_full()
                                            .w(gpui::relative(pct))
                                            .rounded_full()
                                            .bg(th.accent),
                                    )
                                    .child(
                                        div()
                                            .size(px(12.0))
                                            .rounded_full()
                                            .bg(th.accent)
                                            .border_2()
                                            .border_color(rgb(0xffffff))
                                            .shadow_sm()
                                            .ml(px(-6.0)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .w(px(58.0))
                            .text_right()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(th.text_secondary)
                            .child(format_time(self.info.duration)),
                    ),
            )
            // Row 2: Volume | Transport Controls | Actions
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        // Left: Volume
                        div()
                            .w(px(180.0))
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("bar-mute-btn")
                                    .cursor_pointer()
                                    .size(px(28.0))
                                    .rounded_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .hover(|h| h.bg(th.pill_bg))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.toggle_mute();
                                        cx.notify();
                                    }))
                                    .child(
                                        svg()
                                            .path(if self.muted || self.volume <= 0.01 {
                                                "icons/mute.svg"
                                            } else {
                                                "icons/volume.svg"
                                            })
                                            .size(px(15.0))
                                            .text_color(th.text_secondary),
                                    ),
                            )
                            .child(
                                div()
                                    .id("bar-vol-slider")
                                    .w(px(90.0))
                                    .h(px(16.0))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .on_mouse_down(
                                        gpui::MouseButton::Left,
                                        cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                                            cx.stop_propagation();
                                            let win_w: f32 = window.viewport_size().width.into();
                                            let bar_left = ((win_w - (win_w - 48.0).min(900.0)) / 2.0) + 56.0;
                                            let rel_x: f32 = ev.position.x.into();
                                            let v = ((rel_x - bar_left) / 90.0).clamp(0.0, 1.0);
                                            if (v - this.volume).abs() > 0.015 {
                                                this.set_volume(v);
                                                cx.notify();
                                            }
                                        }),
                                    )
                                    .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, window, cx| {
                                        if ev.pressed_button == Some(MouseButton::Left) {
                                            cx.stop_propagation();
                                            let win_w: f32 = window.viewport_size().width.into();
                                            let bar_left = ((win_w - (win_w - 48.0).min(900.0)) / 2.0) + 56.0;
                                            let rel_x: f32 = ev.position.x.into();
                                            let v = ((rel_x - bar_left) / 90.0).clamp(0.0, 1.0);
                                            if (v - this.volume).abs() > 0.02 {
                                                this.set_volume(v);
                                                cx.notify();
                                            }
                                        }
                                    }))
                                    .child(
                                        div()
                                            .w_full()
                                            .h(px(4.0))
                                            .rounded_full()
                                            .bg(th.border)
                                            .flex()
                                            .items_center()
                                            .child(
                                                div()
                                                    .h_full()
                                                    .w(gpui::relative(vol_pct))
                                                    .rounded_full()
                                                    .bg(th.accent),
                                            )
                                            .child(
                                                div()
                                                    .size(px(10.0))
                                                    .rounded_full()
                                                    .bg(th.accent)
                                                    .ml(px(-5.0)),
                                            ),
                                    ),
                            ),
                    )
                    // Center: Transport
                    .child(if is_audio {
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                self.bar_icon_btn("bar-shuffle", "icons/shuffle.svg", self.shuffle_mode, th)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.shuffle_mode = !this.shuffle_mode;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                self.bar_icon_btn("bar-prev", "icons/prev.svg", false, th)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.play_prev();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .id("bar-play-pause")
                                    .cursor_pointer()
                                    .size(px(40.0))
                                    .rounded_full()
                                    .bg(th.accent)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .hover(|h| h.bg(th.accent_hover))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.toggle_pause();
                                        cx.notify();
                                    }))
                                    .child(
                                        svg()
                                            .path(if self.paused { "icons/play.svg" } else { "icons/pause.svg" })
                                            .size(px(16.0))
                                            .text_color(rgb(0xffffff)),
                                    ),
                            )
                            .child(
                                self.bar_icon_btn("bar-next", "icons/next.svg", false, th)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.play_next();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                self.bar_icon_btn("bar-repeat", "icons/repeat.svg", self.loop_video, th)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.loop_video = !this.loop_video;
                                        cx.notify();
                                    })),
                            )
                            .into_any_element()
                    } else {
                        div()
                            .flex()
                            .items_center()
                            .gap_3p5()
                            .child(
                                self.bar_icon_btn("bar-rw10", "icons/rewind10.svg", false, th)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let p = (this.current_secs() - 10.0).max(0.0);
                                        this.seek_to(p);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .id("bar-play-pause-v")
                                    .cursor_pointer()
                                    .size(px(40.0))
                                    .rounded_full()
                                    .bg(th.accent)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .hover(|h| h.bg(th.accent_hover))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.toggle_pause();
                                        cx.notify();
                                    }))
                                    .child(
                                        svg()
                                            .path(if self.paused { "icons/play.svg" } else { "icons/pause.svg" })
                                            .size(px(16.0))
                                            .text_color(rgb(0xffffff)),
                                    ),
                            )
                            .child(
                                self.bar_icon_btn("bar-fw10", "icons/forward10.svg", false, th)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let p = this.current_secs() + 10.0;
                                        this.seek_to(p);
                                        cx.notify();
                                    })),
                            )
                            .into_any_element()
                    })
                    // Right: Heart, Bookmark, Share, Fullscreen
                    .child(
                        div()
                            .w(px(180.0))
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_1p5()
                            .child(
                                self.bar_icon_btn(
                                    "bar-fav",
                                    if is_fav { "icons/heart-filled.svg" } else { "icons/heart.svg" },
                                    is_fav,
                                    th,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_current_favorite();
                                    cx.notify();
                                })),
                            )
                            .child(
                                self.bar_icon_btn("bar-bookmark", "icons/bookmark.svg", is_bookmarked, th)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.toggle_current_bookmark();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                self.bar_icon_btn("bar-share", "icons/share.svg", false, th)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.take_snapshot();
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
    }

    fn bar_icon_btn(
        &self,
        id: &'static str,
        icon: &'static str,
        active: bool,
        th: crate::theme::ThemeColors,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .cursor_pointer()
            .size(px(32.0))
            .rounded_full()
            .bg(if active { th.accent_soft } else { rgba(0x00000000) })
            .flex()
            .items_center()
            .justify_center()
            .hover(|h| h.bg(if active { th.accent_soft } else { th.pill_bg }))
            .child(
                svg()
                    .path(icon)
                    .size(px(15.0))
                    .text_color(if active { th.accent } else { th.text_primary }),
            )
    }
}
