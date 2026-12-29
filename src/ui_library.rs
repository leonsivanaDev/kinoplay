use gpui::{
    div, img, prelude::*, px, rgb, rgba, svg, Context, FontWeight, ImageSource, MouseButton,
    ObjectFit, SharedString, Window, WindowControlArea,
};

use crate::player::sort_media_entries;
use crate::theme::tr;
use crate::{format_time, truncate_name, MediaEntry, NavSection, KinoPlayApp, ViewMode};

impl KinoPlayApp {
    pub(crate) fn render_library_mode(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let th = self.app_theme();
        let lang = self.config.language.as_str();
        let expanded = self.config.sidebar_expanded;

        div()
            .id("library-root")
            .size_full()
            .relative()
            .bg(th.bg_app)
            .text_color(th.text_primary)
            .flex()
            .child(
                // Left Sidebar (Image 4)
                div()
                    .w(px(if expanded { 220.0 } else { 68.0 }))
                    .h_full()
                    .flex_shrink_0()
                    .bg(th.bg_sidebar)
                    .border_r_1()
                    .border_color(th.border)
                    .p_3()
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(
                                // Brand header
                                div()
                                    .w_full()
                                    .px_1()
                                    .flex()
                                    .when(expanded, |d| {
                                        d.h(px(36.0)).items_center().justify_between()
                                    })
                                    .when(!expanded, |d| {
                                        d.flex_col().items_center().gap_2()
                                    })
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(
                                                div()
                                                    .size(px(28.0))
                                                    .rounded_lg()
                                                    .bg(th.accent)
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(
                                                        svg()
                                                            .path("icons/film.svg")
                                                            .size(px(14.0))
                                                            .text_color(rgb(0xffffff)),
                                                    ),
                                            )
                                            .when(expanded, |d| {
                                                d.child(
                                                    div()
                                                        .text_sm()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(th.text_primary)
                                                        .child("KinoPlay"),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .id("sidebar-toggle")
                                            .cursor_pointer()
                                            .size(px(24.0))
                                            .rounded_full()
                                            .bg(th.bg_card)
                                            .border_1()
                                            .border_color(th.border)
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .hover(|h| h.bg(th.pill_bg))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.config.sidebar_expanded = !this.config.sidebar_expanded;
                                                let _ = this.config.save();
                                                cx.notify();
                                            }))
                                            .child(
                                                svg()
                                                    .path(if expanded {
                                                        "icons/chevron-left.svg"
                                                    } else {
                                                        "icons/arrow-right.svg"
                                                    })
                                                    .size(px(12.0))
                                                    .text_color(th.text_secondary),
                                            ),
                                    ),
                            )
                            .child(
                                // Nav items
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(self.sidebar_nav_item(
                                        "nav-home",
                                        tr(lang, "Inicio", "Home", "Accueil", "Início"),
                                        "icons/home.svg",
                                        NavSection::Home,
                                        expanded,
                                        th,
                                        cx,
                                    ))
                                    .child(self.sidebar_nav_item(
                                        "nav-videos",
                                        tr(lang, "Videos", "Videos", "Vidéos", "Vídeos"),
                                        "icons/video.svg",
                                        NavSection::Videos,
                                        expanded,
                                        th,
                                        cx,
                                    ))
                                    .child(self.sidebar_nav_item(
                                        "nav-music",
                                        tr(lang, "Música", "Music", "Musique", "Música"),
                                        "icons/music.svg",
                                        NavSection::Music,
                                        expanded,
                                        th,
                                        cx,
                                    ))
                                    .child(self.sidebar_nav_item(
                                        "nav-folders",
                                        tr(lang, "Carpetas", "Folders", "Dossiers", "Pastas"),
                                        "icons/folder.svg",
                                        NavSection::Folders,
                                        expanded,
                                        th,
                                        cx,
                                    ))
                                    .child(self.sidebar_nav_item(
                                        "nav-playlists",
                                        "Playlists",
                                        "icons/playlist.svg",
                                        NavSection::Playlists,
                                        expanded,
                                        th,
                                        cx,
                                    ))
                                    .child(self.sidebar_nav_item(
                                        "nav-favorites",
                                        tr(lang, "Favoritos", "Favorites", "Favoris", "Favoritos"),
                                        "icons/heart.svg",
                                        NavSection::Favorites,
                                        expanded,
                                        th,
                                        cx,
                                    )),
                            ),
                    )
                    .child(
                        // Sidebar bottom: library stats + Ajustes
                        div()
                            .pt_3()
                            .border_t_1()
                            .border_color(th.border)
                            .flex()
                            .flex_col()
                            .gap_2()
                            .when(expanded, |d| {
                                d.child(
                                    div()
                                        .px_2()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            div()
                                                .text_size(px(11.0))
                                                .text_color(th.text_muted)
                                                .child("Biblioteca local"),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(th.text_secondary)
                                                .child(format!("{} archivos", self.library.len())),
                                        ),
                                )
                            })
                            .child(
                                div()
                                    .id("nav-support")
                                    .cursor_pointer()
                                    .h(px(36.0))
                                    .px_3()
                                    .rounded_lg()
                                    .bg(if self.show_support_dialog {
                                        th.accent_soft
                                    } else {
                                        rgba(0x00000000)
                                    })
                                    .hover(|h| h.bg(th.pill_bg))
                                    .flex()
                                    .items_center()
                                    .when(!expanded, |d| d.justify_center())
                                    .gap_3()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_support_dialog = true;
                                        this.support_copied = false;
                                        cx.notify();
                                    }))
                                    .child(
                                        svg()
                                            .path("icons/support.svg")
                                            .size(px(16.0))
                                            .text_color(if self.show_support_dialog {
                                                th.accent
                                            } else {
                                                th.text_secondary
                                            }),
                                    )
                                    .when(expanded, |d| {
                                        d.child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(if self.show_support_dialog {
                                                    th.accent
                                                } else {
                                                    th.text_secondary
                                                })
                                                .child(tr(
                                                    lang,
                                                    "Apoyar",
                                                    "Support",
                                                    "Soutenir",
                                                    "Apoiar",
                                                )),
                                        )
                                    }),
                            )
                            .child(self.sidebar_nav_item(
                                "nav-settings",
                                tr(lang, "Ajustes", "Settings", "Paramètres", "Ajustes"),
                                "icons/settings.svg",
                                NavSection::Settings,
                                expanded,
                                th,
                                cx,
                            )),
                    ),
            )
            .child(
                // Main Content Area
                div()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        // Top Search & Action Bar + Drag + Window Controls
                        div()
                            .h(px(62.0))
                            .w_full()
                            .px_6()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                // Search pill
                                div()
                                    .id("search-box")
                                    .cursor_text()
                                    .flex_1()
                                    .max_w(px(520.0))
                                    .h(px(36.0))
                                    .px_3p5()
                                    .rounded_full()
                                    .bg(th.bg_card)
                                    .border_1()
                                    .border_color(if self.search_focused { th.accent } else { th.border })
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.search_focused = true;
                                        this.playlist_input_focused = false;
                                        cx.notify();
                                    }))
                                    .child(svg().path("icons/search.svg").size(px(14.0)).text_color(th.text_muted))
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_xs()
                                            .text_color(if self.search_query.is_empty() {
                                                th.text_muted
                                            } else {
                                                th.text_primary
                                            })
                                            .child(if self.search_query.is_empty() {
                                                "Buscar videos, música, carpetas o playlists...".to_string()
                                            } else {
                                                self.search_query.clone()
                                            }),
                                    )
                                    .when(!self.search_query.is_empty(), |d| {
                                        d.child(
                                            div()
                                                .id("clear-search")
                                                .cursor_pointer()
                                                .size(px(20.0))
                                                .rounded_full()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .hover(|h| h.bg(th.pill_bg))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.search_query.clear();
                                                    cx.notify();
                                                }))
                                                .child(svg().path("icons/close.svg").size(px(11.0)).text_color(th.text_muted)),
                                        )
                                    }),
                            )
                            .child(
                                // Draggable spacer
                                div()
                                    .flex_1()
                                    .h_full()
                                    .window_control_area(WindowControlArea::Drag),
                            )
                            .child(
                                // Action pills + Window controls
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2p5()
                                    .child(
                                        div()
                                            .id("btn-add-folder")
                                            .cursor_pointer()
                                            .h(px(34.0))
                                            .px_3p5()
                                            .rounded_full()
                                            .bg(th.bg_card)
                                            .border_1()
                                            .border_color(th.border)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(th.text_primary)
                                            .hover(|h| h.bg(th.pill_bg))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.add_folder_dialog();
                                                cx.notify();
                                            }))
                                            .child(svg().path("icons/folder.svg").size(px(13.0)).text_color(th.text_secondary))
                                            .child("Agregar carpeta"),
                                    )
                                    .child(
                                        div()
                                            .id("btn-play-main")
                                            .cursor_pointer()
                                            .h(px(34.0))
                                            .px_4()
                                            .rounded_full()
                                            .bg(th.accent)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(0xffffff))
                                            .hover(|h| h.bg(th.accent_hover))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                if let Some(cur) = this.current_path.clone() {
                                                    this.open_media(cur, true);
                                                } else if let Some(first) = this.library.first().map(|m| m.path.clone()) {
                                                    this.open_media(first, true);
                                                } else {
                                                    this.open_file_dialog();
                                                }
                                                cx.notify();
                                            }))
                                            .child(svg().path("icons/play.svg").size(px(11.0)).text_color(rgb(0xffffff)))
                                            .child("Reproducir"),
                                    )
                                    .child(self.render_window_controls("lib", th.text_secondary, th.win_hover, window, cx)),
                            ),
                    )
                    .child(
                        // Scrollable Body
                        div()
                            .id("library-body-scroll")
                            .flex_1()
                            .overflow_y_scroll()
                            .px_6()
                            .pb_8()
                            .flex()
                            .flex_col()
                            .gap_6()
                            .child(match self.section {
                                NavSection::Home => self.render_home_section(th, cx).into_any_element(),
                                NavSection::Videos => self.render_videos_section(th, cx).into_any_element(),
                                NavSection::Music => self.render_music_section(th, cx).into_any_element(),
                                NavSection::Folders => self.render_folders_section(th, cx).into_any_element(),
                                NavSection::Playlists => self.render_playlists_section(th, cx).into_any_element(),
                                NavSection::Favorites => self.render_favorites_section(th, cx).into_any_element(),
                                NavSection::Settings => self.render_settings_section(th, cx).into_any_element(),
                            }),
                    ),
            )
            .when_some(self.current_path.clone(), |root, cur| {
                let is_audio = self.info.width == 0 || crate::player::is_audio_path(&cur);
                let frame = if !is_audio {
                    self.engine.shared.frame.lock().ok().and_then(|g| g.clone())
                } else {
                    None
                };
                let cover = self.current_cover_path.clone();
                let title = if !self.info.title.is_empty() {
                    self.info.title.clone()
                } else {
                    cur.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("Reproduciendo")
                        .to_string()
                };
                let time_str = format!(
                    "{} / {}",
                    format_time(self.current_secs()),
                    format_time(self.info.duration)
                );

                root.child(
                    div()
                        .id("floating-mini-player")
                        .occlude()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .absolute()
                        .bottom(px(16.0))
                        .right(px(20.0))
                        .w(px(348.0))
                        .p_2p5()
                        .rounded_2xl()
                        .bg(th.overlay_glass)
                        .border_1()
                        .border_color(th.border)
                        .shadow_lg()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .id("mini-expand-area")
                                .cursor_pointer()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap_2p5()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.mode = ViewMode::Player;
                                    this.controls_visible = true;
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .w(px(56.0))
                                        .h(px(40.0))
                                        .rounded_xl()
                                        .overflow_hidden()
                                        .bg(th.pill_bg)
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .children(if let Some(f) = frame {
                                            vec![img(ImageSource::Render(f))
                                                .size_full()
                                                .object_fit(ObjectFit::Cover)
                                                .into_any_element()]
                                        } else if let Some(c) = cover {
                                            vec![img(c)
                                                .size_full()
                                                .object_fit(ObjectFit::Cover)
                                                .into_any_element()]
                                        } else {
                                            vec![svg()
                                                .path(if is_audio { "icons/music.svg" } else { "icons/video.svg" })
                                                .size(px(18.0))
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
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(th.text_primary)
                                                .child(truncate_name(&title, 22)),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(10.5))
                                                .text_color(th.text_secondary)
                                                .child(time_str),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(
                                    div()
                                        .id("mini-play-pause")
                                        .cursor_pointer()
                                        .size(px(30.0))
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
                                                .size(px(12.0))
                                                .text_color(rgb(0xffffff)),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("mini-next")
                                        .cursor_pointer()
                                        .size(px(26.0))
                                        .rounded_full()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .hover(|h| h.bg(th.pill_bg))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.play_next();
                                            cx.notify();
                                        }))
                                        .child(svg().path("icons/next.svg").size(px(12.0)).text_color(th.text_primary)),
                                )
                                .child(
                                    div()
                                        .id("mini-stop")
                                        .cursor_pointer()
                                        .size(px(26.0))
                                        .rounded_full()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .hover(|h| h.bg(th.pill_bg))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.engine.stop();
                                            this.current_path = None;
                                            this.current_cover_path = None;
                                            this.paused = true;
                                            cx.notify();
                                        }))
                                        .child(svg().path("icons/close.svg").size(px(11.0)).text_color(th.text_muted)),
                                ),
                        ),
                )
            })
            .when(self.show_support_dialog, |root| {
                root.child(self.render_support_dialog(th, cx))
            })
    }

    fn render_support_dialog(
        &self,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = &self.config.language;
        let copied = self.support_copied;
        let kofi_url = "https://ko-fi.com/leonsivana";

        div()
            .id("support-modal-backdrop")
            .occlude()
            .absolute()
            .inset_0()
            .bg(rgba(0x00000077))
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, _, cx| {
                this.show_support_dialog = false;
                this.support_copied = false;
                cx.notify();
            }))
            .child(
                div()
                    .id("support-modal-card")
                    .w(px(440.0))
                    .p_6()
                    .rounded_2xl()
                    .bg(th.overlay_glass)
                    .border_1()
                    .border_color(th.border)
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .child(
                                        div()
                                            .size(px(38.0))
                                            .rounded_full()
                                            .bg(th.accent_soft)
                                            .border_1()
                                            .border_color(th.accent_soft_border)
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .child(
                                                svg()
                                                    .path("icons/support.svg")
                                                    .size(px(18.0))
                                                    .text_color(th.accent),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_base()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(th.text_primary)
                                            .child(tr(
                                                lang,
                                                "Apoya a KinoPlay",
                                                "Support KinoPlay",
                                                "Soutenir KinoPlay",
                                                "Apoie o KinoPlay",
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .id("support-modal-close-x")
                                    .cursor_pointer()
                                    .size(px(28.0))
                                    .rounded_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .hover(|h| h.bg(th.pill_bg))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_support_dialog = false;
                                        this.support_copied = false;
                                        cx.notify();
                                    }))
                                    .child(
                                        svg()
                                            .path("icons/close.svg")
                                            .size(px(12.0))
                                            .text_color(th.text_muted),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(th.text_secondary)
                            .child(tr(
                                lang,
                                "Si deseas apoyarme para seguir desarrollando y mejorando KinoPlay, puedes hacerlo por Ko-fi con todo lo que puedas. Cada aporte ayuda muchísimo.",
                                "If you would like to support me in continuing to build and improve KinoPlay, you can donate via Ko-fi with whatever you can. Every contribution helps a lot.",
                                "Si vous souhaitez me soutenir pour continuer à développer KinoPlay, vous pouvez faire un don via Ko-fi selon vos moyens. Chaque soutien compte beaucoup.",
                                "Se desejar me apoiar para continuar desenvolvendo o KinoPlay, você pode contribuir pelo Ko-fi com o que puder. Cada apoio ajuda muito.",
                            )),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_2p5()
                            .rounded_xl()
                            .bg(th.bg_card_subtle)
                            .border_1()
                            .border_color(th.border)
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(th.accent)
                                    .child(kofi_url),
                            )
                            .child(
                                div()
                                    .id("support-copy-link")
                                    .cursor_pointer()
                                    .px_2p5()
                                    .py_1()
                                    .rounded_full()
                                    .bg(if copied { th.accent_soft } else { th.pill_bg })
                                    .border_1()
                                    .border_color(if copied { th.accent } else { th.border })
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(if copied { th.accent } else { th.text_primary })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                            kofi_url.to_string(),
                                        ));
                                        this.support_copied = true;
                                        cx.notify();
                                    }))
                                    .child(if copied {
                                        tr(lang, "Copiado", "Copied", "Copié", "Copiado")
                                    } else {
                                        tr(lang, "Copiar", "Copy", "Copier", "Copiar")
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .pt_1()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .child(
                                div()
                                    .id("support-modal-cancel")
                                    .cursor_pointer()
                                    .px_4()
                                    .py_2()
                                    .rounded_full()
                                    .bg(th.pill_bg)
                                    .border_1()
                                    .border_color(th.border)
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(th.text_secondary)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_support_dialog = false;
                                        this.support_copied = false;
                                        cx.notify();
                                    }))
                                    .child(tr(lang, "Cerrar", "Close", "Fermer", "Fechar")),
                            )
                            .child(
                                div()
                                    .id("support-open-kofi")
                                    .cursor_pointer()
                                    .px_4()
                                    .py_2()
                                    .rounded_full()
                                    .bg(th.accent)
                                    .hover(|h| h.bg(th.accent_hover))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xffffff))
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .on_click(cx.listener(move |_, _, _, _| {
                                        #[cfg(windows)]
                                        {
                                            use std::os::windows::process::CommandExt;
                                            let _ = std::process::Command::new("cmd")
                                                .args(["/C", "start", "", kofi_url])
                                                .creation_flags(0x08000000)
                                                .spawn();
                                        }
                                    }))
                                    .child(
                                        svg()
                                            .path("icons/support.svg")
                                            .size(px(13.0))
                                            .text_color(rgb(0xffffff)),
                                    )
                                    .child(tr(
                                        lang,
                                        "Apoyar en Ko-fi",
                                        "Support on Ko-fi",
                                        "Soutenir sur Ko-fi",
                                        "Apoiar no Ko-fi",
                                    )),
                            ),
                    ),
            )
    }

    fn sidebar_nav_item(
        &self,
        id: &'static str,
        label: &str,
        icon: &'static str,
        target: NavSection,
        expanded: bool,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.section == target;
        div()
            .id(id)
            .cursor_pointer()
            .h(px(36.0))
            .px(px(if expanded { 12.0 } else { 0.0 }))
            .rounded_full()
            .bg(if active { th.accent_soft } else { rgba(0x00000000) })
            .flex()
            .items_center()
            .when(!expanded, |d| d.justify_center())
            .gap_3()
            .text_xs()
            .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
            .text_color(if active { th.accent } else { th.text_secondary })
            .hover(|h| h.bg(if active { th.accent_soft } else { th.pill_bg }))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.section = target;
                this.search_focused = false;
                this.playlist_input_focused = false;
                cx.notify();
            }))
            .child(
                svg()
                    .path(icon)
                    .size(px(15.0))
                    .text_color(if active { th.accent } else { th.text_secondary }),
            )
            .when(expanded, |d| d.child(label.to_string()))
    }

    fn filtered_library(&self) -> Vec<MediaEntry> {
        let q = self.search_query.trim().to_ascii_lowercase();
        self.library
            .iter()
            .filter(|m| {
                q.is_empty()
                    || m.name.to_ascii_lowercase().contains(&q)
                    || m.artist.to_ascii_lowercase().contains(&q)
                    || m.path.to_string_lossy().to_ascii_lowercase().contains(&q)
            })
            .cloned()
            .collect()
    }

    fn render_home_section(
        &self,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let items = self.filtered_library();
        let videos: Vec<MediaEntry> = items.iter().filter(|m| !m.is_audio).cloned().collect();
        let audios: Vec<MediaEntry> = items.iter().filter(|m| m.is_audio).cloned().collect();

        // Continuar reproduciendo: pick recent progress or top video + top audio
        let mut continue_items: Vec<(MediaEntry, f64)> = Vec::new();
        for rp in self.config.recent_progress.iter().take(2) {
            if let Some(m) = items.iter().find(|x| x.path.to_string_lossy() == rp.path) {
                continue_items.push((m.clone(), rp.position_secs));
            }
        }
        if continue_items.is_empty() {
            if let Some(v) = videos.first() {
                continue_items.push((v.clone(), 0.0));
            }
            if let Some(a) = audios.first() {
                continue_items.push((a.clone(), 0.0));
            }
        }

        let folder_cards = self.collect_folder_cards();

        div()
            .flex()
            .flex_col()
            .gap_6()
            // 1. Continuar reproduciendo
            .when(!continue_items.is_empty(), |root| {
                root.child(
                    div()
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
                                        .text_lg()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(th.text_primary)
                                        .child("Continuar reproduciendo"),
                                )
                                .child(
                                    div()
                                        .px_2p5()
                                        .py_1()
                                        .rounded_full()
                                        .bg(th.pill_bg)
                                        .text_size(px(11.0))
                                        .text_color(th.text_secondary)
                                        .child("Todo"),
                                ),
                        )
                        .child(
                            div()
                                .grid()
                                .grid_cols(2)
                                .gap_4()
                                .children(continue_items.into_iter().enumerate().map(|(i, (m, pos))| {
                                    let p = m.path.clone();
                                    let badge = if m.is_audio {
                                        format!("Música · {}", m.resolution)
                                    } else {
                                        format!("Video · {}", m.resolution)
                                    };
                                    let sub = if pos > 0.0 {
                                        format!("{} · {:.1} MB", format_time(pos), m.size_mb)
                                    } else if !m.artist.is_empty() {
                                        m.artist.clone()
                                    } else {
                                        format!("{:.1} MB", m.size_mb)
                                    };
                                    div()
                                        .id(SharedString::from(format!("cont-card-{i}")))
                                        .cursor_pointer()
                                        .p_3()
                                        .rounded_2xl()
                                        .bg(th.bg_card)
                                        .border_1()
                                        .border_color(th.border)
                                        .flex()
                                        .items_center()
                                        .gap_3p5()
                                        .hover(|h| h.border_color(th.accent_soft_border))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.open_media(p.clone(), true);
                                            cx.notify();
                                        }))
                                        .child(
                                            div()
                                                .w(px(if m.is_audio { 68.0 } else { 104.0 }))
                                                .h(px(64.0))
                                                .rounded_xl()
                                                .overflow_hidden()
                                                .bg(th.pill_bg)
                                                .flex_shrink_0()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .children(if let Some(ref thumb) = m.thumb_path {
                                                    vec![img(thumb.clone())
                                                        .size_full()
                                                        .object_fit(ObjectFit::Cover)
                                                        .into_any_element()]
                                                } else {
                                                    vec![svg()
                                                        .path(if m.is_audio { "icons/music.svg" } else { "icons/video.svg" })
                                                        .size(px(22.0))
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
                                                .gap_0p5()
                                                .child(
                                                    div()
                                                        .text_size(px(10.5))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(if m.is_audio { th.blue_ok } else { th.accent })
                                                        .child(badge),
                                                )
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(th.text_primary)
                                                        .child(truncate_name(&m.name, 28)),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(11.0))
                                                        .text_color(th.text_secondary)
                                                        .child(sub),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .size(px(34.0))
                                                .rounded_full()
                                                .bg(th.accent)
                                                .flex_shrink_0()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child(
                                                    svg()
                                                        .path("icons/play.svg")
                                                        .size(px(12.0))
                                                        .text_color(rgb(0xffffff)),
                                                ),
                                        )
                                })),
                        ),
                )
            })
            // 2. Videos recientes (3-col)
            .child(
                div()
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
                                    .text_base()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(th.text_primary)
                                    .child("Videos recientes"),
                            )
                            .child(
                                div()
                                    .id("see-all-videos")
                                    .cursor_pointer()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(th.accent)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.section = NavSection::Videos;
                                        cx.notify();
                                    }))
                                    .child("Ver todos"),
                            ),
                    )
                    .child(
                        div()
                            .grid()
                            .grid_cols(3)
                            .gap_4()
                            .children(videos.iter().take(3).enumerate().map(|(i, m)| {
                                self.render_video_card(format!("home-vid-{i}"), m, th, cx)
                            })),
                    ),
            )
            // 3. Música y playlists (4-col)
            .child(
                div()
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
                                    .text_base()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(th.text_primary)
                                    .child("Música y playlists"),
                            )
                            .child(
                                div()
                                    .id("see-all-music")
                                    .cursor_pointer()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(th.accent)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.section = NavSection::Music;
                                        cx.notify();
                                    }))
                                    .child("Ver todo"),
                            ),
                    )
                    .child(
                        div()
                            .grid()
                            .grid_cols(4)
                            .gap_4()
                            .children(audios.iter().take(3).enumerate().map(|(i, m)| {
                                self.render_music_card(format!("home-aud-{i}"), m, th, cx)
                            }))
                            .child(self.render_home_playlist_tile(th, cx)),
                    ),
            )
            // 4. Carpetas locales (3-col)
            .when(!folder_cards.is_empty(), |root| {
                root.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_base()
                                .font_weight(FontWeight::BOLD)
                                .text_color(th.text_primary)
                                .child("Carpetas locales"),
                        )
                        .child(
                            div()
                                .grid()
                                .grid_cols(3)
                                .gap_4()
                                .children(folder_cards.into_iter().take(3).enumerate().map(|(i, (name, path, count))| {
                                    div()
                                        .id(SharedString::from(format!("home-folder-{i}")))
                                        .cursor_pointer()
                                        .p_3p5()
                                        .rounded_2xl()
                                        .bg(th.bg_card)
                                        .border_1()
                                        .border_color(th.border)
                                        .flex()
                                        .items_center()
                                        .gap_3()
                                        .hover(|h| h.border_color(th.accent_soft_border))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.section = NavSection::Folders;
                                            cx.notify();
                                        }))
                                        .child(
                                            div()
                                                .size(px(36.0))
                                                .rounded_xl()
                                                .bg(if i % 2 == 0 { th.accent_soft } else { rgba(0x2563EB18) })
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child(
                                                    svg()
                                                        .path("icons/folder.svg")
                                                        .size(px(16.0))
                                                        .text_color(if i % 2 == 0 { th.accent } else { th.blue_ok }),
                                                ),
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
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(th.text_primary)
                                                        .child(truncate_name(&name, 22)),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(10.5))
                                                        .text_color(th.text_secondary)
                                                        .child(format!("{count} archivos · {}", truncate_name(&path, 22))),
                                                ),
                                        )
                                })),
                        ),
                )
            })
    }

    fn render_video_card(
        &self,
        id: String,
        m: &MediaEntry,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = m.path.clone();
        let meta_line = if m.duration_secs > 0.0 {
            format!("{} · {}", format_time(m.duration_secs), m.resolution)
        } else {
            format!("{:.1} MB · {}", m.size_mb, m.resolution)
        };
        div()
            .id(SharedString::from(id))
            .cursor_pointer()
            .h(px(188.0))
            .flex_shrink_0()
            .rounded_2xl()
            .overflow_hidden()
            .bg(th.bg_card)
            .border_1()
            .border_color(th.border)
            .flex()
            .flex_col()
            .hover(|h| h.border_color(th.accent_soft_border))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_media(p.clone(), true);
                cx.notify();
            }))
            .child(
                div()
                    .w_full()
                    .h(px(124.0))
                    .flex_shrink_0()
                    .overflow_hidden()
                    .bg(th.pill_bg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .children(if let Some(ref thumb) = m.thumb_path {
                        vec![img(thumb.clone())
                            .size_full()
                            .rounded_t_2xl()
                            .object_fit(ObjectFit::Cover)
                            .into_any_element()]
                    } else {
                        vec![svg()
                            .path("icons/video.svg")
                            .size(px(26.0))
                            .text_color(th.text_muted)
                            .into_any_element()]
                    }),
            )
            .child(
                div()
                    .p_3()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(th.text_primary)
                                    .child(truncate_name(&m.name, 22)),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(th.text_secondary)
                                    .child(meta_line),
                            ),
                    )
                    .child(
                        div()
                            .size(px(30.0))
                            .rounded_full()
                            .bg(th.accent)
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(svg().path("icons/play.svg").size(px(10.0)).text_color(rgb(0xffffff))),
                    ),
            )
    }

    fn render_music_card(
        &self,
        id: String,
        m: &MediaEntry,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = m.path.clone();
        let sub = if !m.artist.is_empty() {
            m.artist.clone()
        } else {
            format!("{:.1} MB · Audio", m.size_mb)
        };
        div()
            .id(SharedString::from(id))
            .cursor_pointer()
            .p_2p5()
            .rounded_2xl()
            .bg(th.bg_card)
            .border_1()
            .border_color(th.border)
            .flex()
            .flex_col()
            .gap_2p5()
            .hover(|h| h.border_color(th.accent_soft_border))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_media(p.clone(), true);
                cx.notify();
            }))
            .child(
                div()
                    .w_full()
                    .h(px(164.0))
                    .rounded_xl()
                    .overflow_hidden()
                    .bg(th.pill_bg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .children(if let Some(ref thumb) = m.thumb_path {
                        vec![img(thumb.clone())
                            .size_full()
                            .rounded_t_2xl()
                            .object_fit(ObjectFit::Cover)
                            .into_any_element()]
                    } else {
                        vec![svg()
                            .path("icons/music.svg")
                            .size(px(36.0))
                            .text_color(th.accent)
                            .into_any_element()]
                    }),
            )
            .child(
                div()
                    .px_1()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(th.text_primary)
                            .child(truncate_name(&m.name, 22)),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(th.text_secondary)
                            .child(truncate_name(&sub, 24)),
                    ),
            )
    }

    fn render_home_playlist_tile(
        &self,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let first_pl = self.playlists.first().cloned();
        let (title, sub) = if let Some(ref pl) = first_pl {
            (pl.name.clone(), format!("Playlist · {} elementos", pl.items.len()))
        } else {
            ("Mis Playlists".to_string(), "Crear o abrir listas".to_string())
        };
        div()
            .id("home-playlist-tile")
            .cursor_pointer()
            .p_2p5()
            .rounded_2xl()
            .bg(th.bg_card)
            .border_1()
            .border_color(th.border)
            .flex()
            .flex_col()
            .gap_2p5()
            .hover(|h| h.border_color(th.accent_soft_border))
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(ref pl) = first_pl {
                    if !pl.items.is_empty() {
                        this.play_playlist(pl);
                        cx.notify();
                        return;
                    }
                }
                this.section = NavSection::Playlists;
                cx.notify();
            }))
            .child(
                div()
                    .w_full()
                    .h(px(164.0))
                    .rounded_xl()
                    .bg(th.accent_soft)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(svg().path("icons/playlist.svg").size(px(36.0)).text_color(th.accent)),
            )
            .child(
                div()
                    .px_1()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(th.text_primary)
                            .child(truncate_name(&title, 22)),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(th.text_secondary)
                            .child(sub),
                    ),
            )
    }

    fn render_videos_section(
        &self,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let now_secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let now_days = now_secs / 86_400;

        let videos: Vec<MediaEntry> = self
            .filtered_library()
            .into_iter()
            .filter(|m| !m.is_audio)
            .filter(|m| match self.video_res_filter.as_str() {
                "4k" => m.resolution.contains("4K"),
                "1080p" => m.resolution.contains("1080"),
                "unwatched" => !self
                    .config
                    .recent_progress
                    .iter()
                    .any(|r| r.path == m.path.to_string_lossy()),
                _ => true,
            })
            .filter(|m| {
                let mod_days = m.modified_secs / 86_400;
                let diff = now_days.saturating_sub(mod_days);
                match self.video_period_filter.as_str() {
                    "today" => diff == 0,
                    "week" => diff <= 7,
                    "month" => diff <= 30,
                    _ => true,
                }
            })
            .collect();

        let mut groups: Vec<(&'static str, gpui::Rgba, Vec<MediaEntry>)> = Vec::new();
        if self.video_group_by_date {
            let mut hoy = Vec::new();
            let mut semana = Vec::new();
            let mut mes = Vec::new();
            for v in videos.iter().cloned() {
                let diff = now_days.saturating_sub(v.modified_secs / 86_400);
                if diff == 0 {
                    hoy.push(v);
                } else if diff <= 7 {
                    semana.push(v);
                } else {
                    mes.push(v);
                }
            }
            if !hoy.is_empty() {
                groups.push(("Hoy", th.accent, hoy));
            }
            if !semana.is_empty() {
                groups.push(("Esta semana", th.blue_ok, semana));
            }
            if !mes.is_empty() {
                groups.push(("Mes anterior", th.text_muted, mes));
            }
        } else if !videos.is_empty() {
            groups.push(("Todos los videos", th.accent, videos.clone()));
        }

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(th.text_primary)
                                    .child("Videos"),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(th.text_secondary)
                                    .child(format!(
                                        "{} archivos locales · Agrupados por fecha de incorporación",
                                        videos.len()
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(self.filter_pill("vid-res-all", "Todos", self.video_res_filter == "all", th).on_click(cx.listener(|this, _, _, cx| {
                                this.video_res_filter = "all".into();
                                cx.notify();
                            })))
                            .child(self.filter_pill("vid-res-4k", "4K HDR", self.video_res_filter == "4k", th).on_click(cx.listener(|this, _, _, cx| {
                                this.video_res_filter = "4k".into();
                                cx.notify();
                            })))
                            .child(self.filter_pill("vid-res-1080", "1080p", self.video_res_filter == "1080p", th).on_click(cx.listener(|this, _, _, cx| {
                                this.video_res_filter = "1080p".into();
                                cx.notify();
                            })))
                            .child(self.filter_pill("vid-res-unw", "Sin ver", self.video_res_filter == "unwatched", th).on_click(cx.listener(|this, _, _, cx| {
                                this.video_res_filter = "unwatched".into();
                                cx.notify();
                            }))),
                    ),
            )
            .child(
                // Period & sort toolbar (Image 1)
                div()
                    .p_2p5()
                    .rounded_2xl()
                    .bg(th.bg_card_subtle)
                    .border_1()
                    .border_color(th.border)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(th.text_secondary)
                                    .pr_1()
                                    .child("Período:"),
                            )
                            .child(self.filter_pill("vid-per-all", "Todos", self.video_period_filter == "all", th).on_click(cx.listener(|this, _, _, cx| {
                                this.video_period_filter = "all".into();
                                cx.notify();
                            })))
                            .child(self.filter_pill("vid-per-today", "Hoy", self.video_period_filter == "today", th).on_click(cx.listener(|this, _, _, cx| {
                                this.video_period_filter = "today".into();
                                cx.notify();
                            })))
                            .child(self.filter_pill("vid-per-week", "Esta semana", self.video_period_filter == "week", th).on_click(cx.listener(|this, _, _, cx| {
                                this.video_period_filter = "week".into();
                                cx.notify();
                            })))
                            .child(self.filter_pill("vid-per-month", "Mes anterior", self.video_period_filter == "month", th).on_click(cx.listener(|this, _, _, cx| {
                                this.video_period_filter = "month".into();
                                cx.notify();
                            }))),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("vid-sort-toggle")
                                    .cursor_pointer()
                                    .px_3()
                                    .py_1()
                                    .rounded_full()
                                    .bg(th.bg_card)
                                    .border_1()
                                    .border_color(th.border)
                                    .text_size(px(11.0))
                                    .text_color(th.text_primary)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.config.sort_mode = if this.config.sort_mode == "date_desc" {
                                            "name_asc".into()
                                        } else {
                                            "date_desc".into()
                                        };
                                        sort_media_entries(&mut this.library, &this.config.sort_mode);
                                        let _ = this.config.save();
                                        cx.notify();
                                    }))
                                    .child(if self.config.sort_mode == "date_desc" {
                                        "Fecha: más recientes"
                                    } else {
                                        "Orden: A-Z"
                                    }),
                            )
                            .child(
                                div()
                                    .id("vid-group-toggle")
                                    .cursor_pointer()
                                    .px_3()
                                    .py_1()
                                    .rounded_full()
                                    .bg(if self.video_group_by_date { th.accent_soft } else { th.bg_card })
                                    .border_1()
                                    .border_color(th.border)
                                    .text_size(px(11.0))
                                    .text_color(if self.video_group_by_date { th.accent } else { th.text_primary })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.video_group_by_date = !this.video_group_by_date;
                                        cx.notify();
                                    }))
                                    .child("Separar por fecha"),
                            ),
                    ),
            )
            .children(groups.into_iter().enumerate().map(|(gi, (label, dot_color, items))| {
                let count = items.len();
                div()
                    .flex()
                    .flex_col()
                    .gap_2p5()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(div().size(px(7.0)).rounded_full().bg(dot_color))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(th.text_primary)
                                            .child(label),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(th.text_muted)
                                    .child(format!("{count} videos")),
                            ),
                    )
                    .child(
                        div()
                            .grid()
                            .grid_cols(4)
                            .gap_3p5()
                            .children(items.iter().enumerate().map(|(i, m)| {
                                self.render_video_card(format!("vid-g-{gi}-{i}"), m, th, cx)
                            })),
                    )
            }))
    }

    fn render_music_section(
        &self,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let audios: Vec<MediaEntry> = self
            .filtered_library()
            .into_iter()
            .filter(|m| m.is_audio)
            .filter(|m| match self.music_filter.as_str() {
                "hifi" => m.resolution.contains("FLAC") || m.resolution.contains("WAV"),
                _ => true,
            })
            .collect();

        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(th.text_primary)
                                    .child("Música"),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(th.text_secondary)
                                    .child(format!("{} pistas · FLAC, MP3 y AAC", audios.len())),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(self.filter_pill("mus-f-alb", "Álbumes", self.music_filter == "albums", th).on_click(cx.listener(|this, _, _, cx| {
                                this.music_filter = "albums".into();
                                cx.notify();
                            })))
                            .child(self.filter_pill("mus-f-hifi", "Hi-Fi FLAC", self.music_filter == "hifi", th).on_click(cx.listener(|this, _, _, cx| {
                                this.music_filter = "hifi".into();
                                cx.notify();
                            })))
                            .child(self.filter_pill("mus-f-art", "Artistas", self.music_filter == "artists", th).on_click(cx.listener(|this, _, _, cx| {
                                this.music_filter = "artists".into();
                                cx.notify();
                            }))),
                    ),
            )
            .child(
                div()
                    .grid()
                    .grid_cols(3)
                    .gap_4()
                    .children(audios.iter().take(6).enumerate().map(|(i, m)| {
                        self.render_music_card(format!("mus-top-{i}"), m, th, cx)
                    })),
            )
            .when(!audios.is_empty(), |root| {
                root.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2p5()
                        .child(
                            div()
                                .text_base()
                                .font_weight(FontWeight::BOLD)
                                .text_color(th.text_primary)
                                .child("Pistas recientes"),
                        )
                        .child(
                            div()
                                .p_2()
                                .rounded_2xl()
                                .bg(th.bg_card)
                                .border_1()
                                .border_color(th.border)
                                .flex()
                                .flex_col()
                                .children(audios.iter().take(12).enumerate().map(|(i, m)| {
                                    let p = m.path.clone();
                                    let sub = if !m.artist.is_empty() {
                                        format!("{} · {}", m.artist, m.resolution)
                                    } else {
                                        format!("{} · {:.1} MB", m.resolution, m.size_mb)
                                    };
                                    let dur = if m.duration_secs > 0.0 {
                                        format_time(m.duration_secs)
                                    } else {
                                        format!("{:.1} MB", m.size_mb)
                                    };
                                    div()
                                        .id(SharedString::from(format!("mus-row-{i}")))
                                        .cursor_pointer()
                                        .px_3()
                                        .py_2p5()
                                        .rounded_xl()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_3()
                                        .hover(|h| h.bg(th.pill_bg))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.open_media(p.clone(), true);
                                            cx.notify();
                                        }))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_3()
                                                .min_w_0()
                                                .child(
                                                    div()
                                                        .w(px(22.0))
                                                        .text_size(px(11.0))
                                                        .text_color(th.text_muted)
                                                        .child(format!("{:02}", i + 1)),
                                                )
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_col()
                                                        .min_w_0()
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(th.text_primary)
                                                                .child(truncate_name(&m.name, 42)),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_size(px(10.5))
                                                                .text_color(th.text_secondary)
                                                                .child(sub),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(11.0))
                                                .text_color(th.text_secondary)
                                                .child(dur),
                                        )
                                })),
                        ),
                )
            })
    }

    pub(crate) fn filter_pill(
        &self,
        id: &'static str,
        label: &'static str,
        active: bool,
        th: crate::theme::ThemeColors,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .cursor_pointer()
            .px_3()
            .py_1()
            .rounded_full()
            .bg(if active { th.accent_soft } else { th.bg_card })
            .border_1()
            .border_color(if active { th.accent_soft_border } else { th.border })
            .text_size(px(11.0))
            .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
            .text_color(if active { th.accent } else { th.text_secondary })
            .hover(|h| h.bg(if active { th.accent_soft } else { th.pill_bg }))
            .child(label)
    }

    pub(crate) fn collect_folder_cards(&self) -> Vec<(String, String, usize)> {
        self.verification.folder_stats.clone()
    }

    fn render_favorites_section(
        &self,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let favs: Vec<MediaEntry> = self
            .library
            .iter()
            .filter(|m| {
                let s = m.path.to_string_lossy().to_string();
                self.config.favorites.contains(&s)
            })
            .filter(|m| match self.fav_filter.as_str() {
                "video" => !m.is_audio,
                "audio" => m.is_audio,
                _ => true,
            })
            .cloned()
            .collect();

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(th.text_primary)
                                    .child("Favoritos"),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(th.text_secondary)
                                    .child(format!("{} elementos marcados en tu biblioteca", favs.len())),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(self.filter_pill("fav-f-all", "Todo", self.fav_filter == "all", th).on_click(cx.listener(|this, _, _, cx| {
                                this.fav_filter = "all".into();
                                cx.notify();
                            })))
                            .child(self.filter_pill("fav-f-vid", "Videos", self.fav_filter == "video", th).on_click(cx.listener(|this, _, _, cx| {
                                this.fav_filter = "video".into();
                                cx.notify();
                            })))
                            .child(self.filter_pill("fav-f-aud", "Música", self.fav_filter == "audio", th).on_click(cx.listener(|this, _, _, cx| {
                                this.fav_filter = "audio".into();
                                cx.notify();
                            }))),
                    ),
            )
            .child(if favs.is_empty() {
                div()
                    .p_8()
                    .rounded_2xl()
                    .bg(th.bg_card)
                    .border_1()
                    .border_color(th.border)
                    .text_xs()
                    .text_color(th.text_secondary)
                    .child("Aún no tienes favoritos. Pulsa el corazón en el reproductor para guardar tus videos y canciones preferidas.")
                    .into_any_element()
            } else {
                div()
                    .grid()
                    .grid_cols(2)
                    .gap_4()
                    .children(favs.iter().enumerate().map(|(i, m)| {
                        let p = m.path.clone();
                        let p_str = p.to_string_lossy().to_string();
                        let badge = if m.is_audio {
                            format!("Música · {}", m.resolution)
                        } else {
                            format!("Video · {}", m.resolution)
                        };
                        let sub = if !m.artist.is_empty() {
                            m.artist.clone()
                        } else {
                            format!("{:.1} MB", m.size_mb)
                        };
                        div()
                            .id(SharedString::from(format!("fav-card-{i}")))
                            .cursor_pointer()
                            .p_3()
                            .rounded_2xl()
                            .bg(th.bg_card)
                            .border_1()
                            .border_color(th.border)
                            .flex()
                            .items_center()
                            .gap_3p5()
                            .hover(|h| h.border_color(th.accent_soft_border))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_media(p.clone(), true);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .w(px(if m.is_audio { 64.0 } else { 96.0 }))
                                    .h(px(64.0))
                                    .rounded_xl()
                                    .overflow_hidden()
                                    .bg(th.pill_bg)
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .children(if let Some(ref thumb) = m.thumb_path {
                                        vec![img(thumb.clone())
                                            .size_full()
                                            .object_fit(ObjectFit::Cover)
                                            .into_any_element()]
                                    } else {
                                        vec![svg()
                                            .path(if m.is_audio { "icons/music.svg" } else { "icons/video.svg" })
                                            .size(px(22.0))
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
                                            .text_size(px(10.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(if m.is_audio { th.blue_ok } else { th.accent })
                                            .child(badge),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(th.text_primary)
                                            .child(truncate_name(&m.name, 28)),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(th.text_secondary)
                                            .child(sub),
                                    ),
                            )
                            .child(
                                div()
                                    .id(SharedString::from(format!("fav-unfav-{i}")))
                                    .cursor_pointer()
                                    .size(px(28.0))
                                    .rounded_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.config.favorites.retain(|f| f != &p_str);
                                        let _ = this.config.save();
                                        cx.stop_propagation();
                                        cx.notify();
                                    }))
                                    .child(svg().path("icons/heart-filled.svg").size(px(14.0)).text_color(th.accent)),
                            )
                    }))
                    .into_any_element()
            })
    }

}
