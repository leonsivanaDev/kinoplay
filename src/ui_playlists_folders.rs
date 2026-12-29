use gpui::{
    div, img, prelude::*, px, rgb, svg, Context, FontWeight, ObjectFit, SharedString,
};
use std::path::PathBuf;

use crate::player::{import_m3u_playlist, save_playlists, Playlist};
use crate::{truncate_name, KinoPlayApp};

impl KinoPlayApp {
    pub(crate) fn render_folders_section(
        &self,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let folders = self.collect_folder_cards();
        let sel_idx = self.selected_folder_idx.min(folders.len().saturating_sub(1));
        let root_path = folders
            .get(sel_idx)
            .map(|(_, p, _)| PathBuf::from(p))
            .unwrap_or_default();

        let active_dir = self
            .current_folder_path
            .as_ref()
            .filter(|p| p.exists())
            .cloned()
            .unwrap_or_else(|| root_path.clone());

        let mut subfolders: Vec<(String, PathBuf, usize)> = Vec::new();
        let mut files_here: Vec<(String, PathBuf, f64, bool, bool)> = Vec::new();

        if active_dir.exists() {
            if let Ok(entries) = std::fs::read_dir(&active_dir) {
                for e in entries.flatten() {
                    let p = e.path();
                    let name = p
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("item")
                        .to_string();
                    if p.is_dir() {
                        let count = std::fs::read_dir(&p).map(|r| r.count()).unwrap_or(0);
                        subfolders.push((name, p, count));
                    } else if p.is_file() {
                        let ext = p
                            .extension()
                            .and_then(|s| s.to_str())
                            .map(|s| s.to_ascii_lowercase())
                            .unwrap_or_default();
                        let is_sub = matches!(ext.as_str(), "srt" | "ass" | "vtt");
                        let is_aud = crate::player::is_audio_path(&p);
                        let is_vid = matches!(
                            ext.as_str(),
                            "mp4"
                                | "mkv"
                                | "webm"
                                | "mov"
                                | "avi"
                                | "flv"
                                | "wmv"
                                | "ts"
                                | "m4v"
                                | "3gp"
                                | "mpg"
                                | "mpeg"
                                | "vob"
                                | "ogv"
                        );
                        if is_vid || is_aud || is_sub {
                            let size_mb = e
                                .metadata()
                                .map(|m| m.len() as f64 / (1024.0 * 1024.0))
                                .unwrap_or(0.0);
                            files_here.push((name, p, size_mb, is_aud, is_sub));
                        }
                    }
                }
            }
        }
        subfolders.sort_by(|a, b| a.0.to_ascii_lowercase().cmp(&b.0.to_ascii_lowercase()));
        files_here.sort_by(|a, b| a.0.to_ascii_lowercase().cmp(&b.0.to_ascii_lowercase()));

        let can_go_up = active_dir != root_path && active_dir.parent().is_some();
        let active_name = active_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Carpeta")
            .to_string();

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                // Top Header (Image 3)
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(th.text_primary)
                                    .child("Explorador de carpetas"),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(th.text_secondary)
                                    .child("Navega por tus rutas locales, subcarpetas y archivos multimedia"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .when(can_go_up, |d| {
                                let parent = active_dir.parent().map(|p| p.to_path_buf());
                                d.child(
                                    div()
                                        .id("folder-up-btn")
                                        .cursor_pointer()
                                        .px_3p5()
                                        .py_1p5()
                                        .rounded_full()
                                        .bg(th.bg_card)
                                        .border_1()
                                        .border_color(th.border)
                                        .text_xs()
                                        .text_color(th.text_primary)
                                        .hover(|h| h.bg(th.pill_bg))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.current_folder_path = parent.clone();
                                            cx.notify();
                                        }))
                                        .child("↑ Subir"),
                                )
                            })
                            .when(!files_here.is_empty(), |d| {
                                let dir_to_play = active_dir.clone();
                                d.child(
                                    div()
                                        .id("folder-play-all-btn")
                                        .cursor_pointer()
                                        .px_3p5()
                                        .py_1p5()
                                        .rounded_full()
                                        .bg(th.accent_soft)
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(th.accent)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.play_folder(&dir_to_play);
                                            cx.notify();
                                        }))
                                        .child(svg().path("icons/play.svg").size(px(10.0)).text_color(th.accent))
                                        .child("Reproducir carpeta"),
                                )
                            })
                            .child(
                                div()
                                    .id("folders-rescan-btn")
                                    .cursor_pointer()
                                    .px_3p5()
                                    .py_1p5()
                                    .rounded_full()
                                    .bg(th.bg_card)
                                    .border_1()
                                    .border_color(th.border)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .text_color(th.text_primary)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.rescan_library();
                                        cx.notify();
                                    }))
                                    .child(svg().path("icons/refresh.svg").size(px(12.0)).text_color(th.text_secondary))
                                    .child("Reescanear"),
                            )
                            .child(
                                div()
                                    .id("folders-add-btn")
                                    .cursor_pointer()
                                    .px_3p5()
                                    .py_1p5()
                                    .rounded_full()
                                    .bg(th.accent)
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xffffff))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.add_folder_dialog();
                                        cx.notify();
                                    }))
                                    .child("+ Agregar carpeta"),
                            ),
                    ),
            )
            .child(
                // Two-column explorer (Image 3)
                div()
                    .flex()
                    .items_start()
                    .gap_5()
                    // Left: Rutas principales
                    .child(
                        div()
                            .w(px(250.0))
                            .flex_shrink_0()
                            .p_3()
                            .rounded_2xl()
                            .bg(th.bg_card_subtle)
                            .border_1()
                            .border_color(th.border)
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .px_1()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(th.text_secondary)
                                    .child("Rutas principales"),
                            )
                            .children(folders.iter().enumerate().map(|(i, (name, path, count))| {
                                let active = i == sel_idx;
                                let pb = PathBuf::from(path);
                                div()
                                    .id(SharedString::from(format!("folder-root-{i}")))
                                    .cursor_pointer()
                                    .p_2p5()
                                    .rounded_xl()
                                    .bg(if active { th.accent_soft } else { th.bg_card })
                                    .border_1()
                                    .border_color(if active { th.accent_soft_border } else { th.border })
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.selected_folder_idx = i;
                                        this.current_folder_path = Some(pb.clone());
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .min_w_0()
                                            .child(
                                                svg()
                                                    .path("icons/folder.svg")
                                                    .size(px(15.0))
                                                    .text_color(if active { th.accent } else { th.blue_ok }),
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
                                                            .child(truncate_name(name, 18)),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(10.0))
                                                            .text_color(th.text_secondary)
                                                            .child(truncate_name(path, 22)),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(if active { th.accent } else { th.text_muted })
                                            .child(format!("{count}")),
                                    )
                            })),
                    )
                    // Right: Active folder subfolders + files
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_3p5()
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
                                            .child(active_name),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(th.text_secondary)
                                            .child(format!(
                                                "{} subcarpetas · {} archivos",
                                                subfolders.len(),
                                                files_here.len()
                                            )),
                                    ),
                            )
                            // Subfolders 2-col
                            .when(!subfolders.is_empty(), |d| {
                                d.child(
                                    div()
                                        .grid()
                                        .grid_cols(2)
                                        .gap_2p5()
                                        .children(subfolders.into_iter().take(8).enumerate().map(
                                            |(si, (sname, spath, scount))| {
                                                div()
                                                    .id(SharedString::from(format!("subf-{si}")))
                                                    .cursor_pointer()
                                                    .p_3()
                                                    .rounded_xl()
                                                    .bg(th.bg_card)
                                                    .border_1()
                                                    .border_color(th.border)
                                                    .flex()
                                                    .items_center()
                                                    .justify_between()
                                                    .hover(|h| h.border_color(th.accent_soft_border))
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.current_folder_path = Some(spath.clone());
                                                        cx.notify();
                                                    }))
                                                    .child(
                                                        div()
                                                            .flex()
                                                            .items_center()
                                                            .gap_2()
                                                            .child(
                                                                svg()
                                                                    .path("icons/folder.svg")
                                                                    .size(px(15.0))
                                                                    .text_color(if si % 2 == 0 {
                                                                        th.blue_ok
                                                                    } else {
                                                                        th.accent
                                                                    }),
                                                            )
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .font_weight(FontWeight::SEMIBOLD)
                                                                    .text_color(th.text_primary)
                                                                    .child(truncate_name(&sname, 20)),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(10.5))
                                                            .text_color(th.text_secondary)
                                                            .child(format!("{scount} elem.")),
                                                    )
                                            },
                                        )),
                                )
                            })
                            // Files list
                            .child(
                                div()
                                    .p_2()
                                    .rounded_2xl()
                                    .bg(th.bg_card)
                                    .border_1()
                                    .border_color(th.border)
                                    .flex()
                                    .flex_col()
                                    .children(if files_here.is_empty() {
                                        vec![div()
                                            .p_4()
                                            .text_xs()
                                            .text_color(th.text_secondary)
                                            .child("No hay archivos multimedia directos en esta carpeta.")
                                            .into_any_element()]
                                    } else {
                                        files_here
                                            .into_iter()
                                            .enumerate()
                                            .map(|(fi, (fname, fpath, size_mb, is_aud, is_sub))| {
                                                let pb_play = fpath.clone();
                                                div()
                                                    .id(SharedString::from(format!("fexp-file-{fi}")))
                                                    .cursor_pointer()
                                                    .px_3()
                                                    .py_2p5()
                                                    .rounded_xl()
                                                    .flex()
                                                    .items_center()
                                                    .justify_between()
                                                    .gap_3()
                                                    .hover(|h| h.bg(th.pill_bg))
                                                    .when(!is_sub, |row| {
                                                        row.on_click(cx.listener(move |this, _, _, cx| {
                                                            this.queue_from_playlist = false;
                                                            this.open_media(pb_play.clone(), true);
                                                            cx.notify();
                                                        }))
                                                    })
                                                    .child(
                                                        div()
                                                            .flex()
                                                            .items_center()
                                                            .gap_2p5()
                                                            .min_w_0()
                                                            .child(
                                                                svg()
                                                                    .path(if is_sub {
                                                                        "icons/subtitles.svg"
                                                                    } else if is_aud {
                                                                        "icons/music.svg"
                                                                    } else {
                                                                        "icons/video.svg"
                                                                    })
                                                                    .size(px(15.0))
                                                                    .text_color(if is_sub {
                                                                        th.blue_ok
                                                                    } else {
                                                                        th.accent
                                                                    }),
                                                            )
                                                            .child(
                                                                div()
                                                                    .flex()
                                                                    .flex_col()
                                                                    .min_w_0()
                                                                    .child(
                                                                        div()
                                                                            .text_xs()
                                                                            .font_weight(FontWeight::SEMIBOLD)
                                                                            .text_color(th.text_primary)
                                                                            .child(truncate_name(&fname, 44)),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .text_size(px(10.5))
                                                                            .text_color(th.text_secondary)
                                                                            .child(format!("{:.1} MB", size_mb)),
                                                                    ),
                                                            ),
                                                    )
                                                    .child(if is_sub {
                                                        div()
                                                            .text_size(px(11.0))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(th.blue_ok)
                                                            .child("Subtítulo")
                                                            .into_any_element()
                                                    } else {
                                                        div()
                                                            .size(px(28.0))
                                                            .rounded_full()
                                                            .bg(if fi == 0 { th.accent } else { th.pill_bg })
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .child(
                                                                svg()
                                                                    .path("icons/play.svg")
                                                                    .size(px(10.0))
                                                                    .text_color(if fi == 0 {
                                                                        rgb(0xffffff)
                                                                    } else {
                                                                        th.text_primary
                                                                    }),
                                                            )
                                                            .into_any_element()
                                                    })
                                                    .into_any_element()
                                            })
                                            .collect()
                                    }),
                            ),
                    ),
            )
    }

    pub(crate) fn render_playlists_section(
        &self,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if self.playlist_editor_open {
            return self.render_playlist_editor(th, cx).into_any_element();
        }

        let selected_idx = self
            .selected_playlist_idx
            .min(self.playlists.len().saturating_sub(1));
        let selected_pl = self.playlists.get(selected_idx).cloned();

        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(th.text_primary)
                                    .child("Playlists"),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(th.text_secondary)
                                    .child(format!(
                                        "{} listas guardadas · Mixtas de video y música",
                                        self.playlists.len()
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("pl-import-m3u")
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
                                    .text_color(th.text_primary)
                                    .hover(|h| h.bg(th.pill_bg))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if let Some(file) = rfd::FileDialog::new()
                                            .add_filter("Playlist M3U", &["m3u", "m3u8"])
                                            .pick_file()
                                        {
                                            if let Some(pl) = import_m3u_playlist(&file) {
                                                this.playlists.push(pl);
                                                this.selected_playlist_idx = this.playlists.len() - 1;
                                                let _ = save_playlists(&this.playlists);
                                            }
                                        }
                                        cx.notify();
                                    }))
                                    .child(svg().path("icons/folder.svg").size(px(12.0)).text_color(th.text_secondary))
                                    .child("Importar M3U"),
                            )
                            .child(
                                div()
                                    .id("pl-open-create")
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
                                        this.editing_playlist_idx = None;
                                        this.pl_draft_name = format!("Playlist {}", this.playlists.len() + 1);
                                        this.pl_draft_desc.clear();
                                        this.pl_draft_kind = "mixed".into();
                                        this.pl_draft_items.clear();
                                        this.pl_focus_field = 1;
                                        this.playlist_editor_open = true;
                                        cx.notify();
                                    }))
                                    .child(svg().path("icons/plus.svg").size(px(12.0)).text_color(rgb(0xffffff)))
                                    .child("Nueva playlist"),
                            ),
                    ),
            )
            .child(
                div()
                    .grid()
                    .grid_cols(3)
                    .gap_4()
                    .children(self.playlists.iter().enumerate().map(|(i, pl)| {
                        let active = i == selected_idx;
                        let pl_play = pl.clone();
                        div()
                            .id(SharedString::from(format!("pl-item-{i}")))
                            .cursor_pointer()
                            .p_2p5()
                            .rounded_2xl()
                            .bg(th.bg_card)
                            .border_1()
                            .border_color(if active { th.accent } else { th.border })
                            .flex()
                            .flex_col()
                            .gap_2p5()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.selected_playlist_idx = i;
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .w_full()
                                    .h(px(110.0))
                                    .rounded_xl()
                                    .bg(if active { th.accent_soft } else { th.pill_bg })
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        svg()
                                            .path("icons/playlist.svg")
                                            .size(px(28.0))
                                            .text_color(if active { th.accent } else { th.blue_ok }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .px_1()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(th.text_primary)
                                                    .child(truncate_name(&pl.name, 22)),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(10.5))
                                                    .text_color(th.text_secondary)
                                                    .child(format!("{} elementos", pl.items.len())),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("pl-card-play-{i}")))
                                            .cursor_pointer()
                                            .size(px(28.0))
                                            .rounded_full()
                                            .bg(if active { th.accent } else { th.pill_bg })
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.play_playlist(&pl_play);
                                                cx.stop_propagation();
                                                cx.notify();
                                            }))
                                            .child(
                                                svg()
                                                    .path("icons/play.svg")
                                                    .size(px(10.0))
                                                    .text_color(if active { rgb(0xffffff) } else { th.text_primary }),
                                            ),
                                    ),
                            )
                    })),
            )
            .when_some(selected_pl, |root, pl| {
                let pl_for_edit = pl.clone();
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
                                        .text_base()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(th.text_primary)
                                        .child(format!("Cola de {}", pl.name)),
                                )
                                .child(
                                    div()
                                        .id("pl-edit-selected")
                                        .cursor_pointer()
                                        .px_3p5()
                                        .py_1()
                                        .rounded_full()
                                        .bg(th.accent_soft)
                                        .text_size(px(11.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(th.accent)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.editing_playlist_idx = Some(selected_idx);
                                            this.pl_draft_name = pl_for_edit.name.clone();
                                            this.pl_draft_desc = pl_for_edit.description.clone();
                                            this.pl_draft_kind = if pl_for_edit.kind.is_empty() {
                                                "mixed".into()
                                            } else {
                                                pl_for_edit.kind.clone()
                                            };
                                            this.pl_draft_items = pl_for_edit.items.clone();
                                            this.playlist_editor_open = true;
                                            cx.notify();
                                        }))
                                        .child("Editar playlist"),
                                ),
                        )
                        .child(
                            div()
                                .p_2p5()
                                .rounded_2xl()
                                .bg(th.bg_card)
                                .border_1()
                                .border_color(th.border)
                                .flex()
                                .flex_col()
                                .gap_1p5()
                                .children(pl.items.iter().enumerate().map(|(item_idx, p_str)| {
                                    let pb = PathBuf::from(p_str);
                                    let name = pb
                                        .file_name()
                                        .and_then(|n| n.to_str())
                                        .unwrap_or("Archivo")
                                        .to_string();
                                    let pb_play = pb.clone();
                                    div()
                                        .id(SharedString::from(format!("pl-row-{item_idx}")))
                                        .cursor_pointer()
                                        .p_2()
                                        .rounded_xl()
                                        .bg(th.bg_card_subtle)
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .hover(|h| h.bg(th.pill_bg))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.open_media(pb_play.clone(), true);
                                            cx.notify();
                                        }))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(th.text_primary)
                                                .child(truncate_name(&name, 52)),
                                        )
                                })),
                        ),
                )
            })
            .into_any_element()
    }

    fn render_playlist_editor(
        &self,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let q = self.pl_lib_search.trim().to_ascii_lowercase();
        let lib_items: Vec<_> = self
            .library
            .iter()
            .filter(|m| match self.pl_lib_filter.as_str() {
                "video" => !m.is_audio,
                "audio" => m.is_audio,
                _ => true,
            })
            .filter(|m| q.is_empty() || m.name.to_ascii_lowercase().contains(&q))
            .take(18)
            .cloned()
            .collect();

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                // Top Header (Image 2: Crear y editar playlist)
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .id("pl-ed-back")
                                    .cursor_pointer()
                                    .size(px(32.0))
                                    .rounded_full()
                                    .bg(th.bg_card)
                                    .border_1()
                                    .border_color(th.border)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.playlist_editor_open = false;
                                        this.pl_focus_field = 0;
                                        cx.notify();
                                    }))
                                    .child(svg().path("icons/chevron-left.svg").size(px(14.0)).text_color(th.text_primary)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_lg()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(th.text_primary)
                                            .child("Crear y editar playlist"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(th.text_secondary)
                                            .child("Configura el nombre, agrega videos o pistas y ordena la reproducción"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .when_some(self.editing_playlist_idx, |d, idx| {
                                d.child(
                                    div()
                                        .id("pl-ed-delete")
                                        .cursor_pointer()
                                        .px_3p5()
                                        .py_1p5()
                                        .rounded_full()
                                        .bg(th.bg_card)
                                        .border_1()
                                        .border_color(th.border)
                                        .text_xs()
                                        .text_color(th.text_primary)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if idx < this.playlists.len() {
                                                this.playlists.remove(idx);
                                                let _ = save_playlists(&this.playlists);
                                            }
                                            this.playlist_editor_open = false;
                                            this.pl_focus_field = 0;
                                            cx.notify();
                                        }))
                                        .child("Eliminar"),
                                )
                            })
                            .child(
                                div()
                                    .id("pl-ed-save")
                                    .cursor_pointer()
                                    .px_4()
                                    .py_1p5()
                                    .rounded_full()
                                    .bg(th.accent)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xffffff))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let name = if this.pl_draft_name.trim().is_empty() {
                                            "Nueva Playlist".to_string()
                                        } else {
                                            this.pl_draft_name.trim().to_string()
                                        };
                                        let pl = Playlist {
                                            name,
                                            description: this.pl_draft_desc.trim().to_string(),
                                            kind: this.pl_draft_kind.clone(),
                                            items: this.pl_draft_items.clone(),
                                        };
                                        if let Some(idx) = this.editing_playlist_idx {
                                            if idx < this.playlists.len() {
                                                this.playlists[idx] = pl;
                                                this.selected_playlist_idx = idx;
                                            }
                                        } else {
                                            this.playlists.push(pl);
                                            this.selected_playlist_idx = this.playlists.len() - 1;
                                        }
                                        let _ = save_playlists(&this.playlists);
                                        this.playlist_editor_open = false;
                                        this.pl_focus_field = 0;
                                        cx.notify();
                                    }))
                                    .child(svg().path("icons/check.svg").size(px(12.0)).text_color(rgb(0xffffff)))
                                    .child("Guardar playlist"),
                            ),
                    ),
            )
            .child(
                // Two-column editor (Image 2)
                div()
                    .flex()
                    .items_start()
                    .gap_5()
                    // Left: Detalles de la lista
                    .child(
                        div()
                            .w(px(340.0))
                            .flex_shrink_0()
                            .p_4()
                            .rounded_2xl()
                            .bg(th.bg_card_subtle)
                            .border_1()
                            .border_color(th.border)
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
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(th.text_primary)
                                            .child("Detalles de la lista"),
                                    )
                                    .child(
                                        div()
                                            .px_2p5()
                                            .py_0p5()
                                            .rounded_full()
                                            .bg(th.pill_bg)
                                            .text_size(px(10.5))
                                            .text_color(th.text_secondary)
                                            .child(format!("{} elementos", self.pl_draft_items.len())),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(div().text_size(px(11.0)).text_color(th.text_secondary).child("Nombre de la playlist"))
                                    .child(
                                        div()
                                            .id("pl-ed-name")
                                            .cursor_text()
                                            .h(px(34.0))
                                            .px_3()
                                            .rounded_xl()
                                            .bg(th.bg_card)
                                            .border_1()
                                            .border_color(if self.pl_focus_field == 1 { th.accent } else { th.border })
                                            .flex()
                                            .items_center()
                                            .text_xs()
                                            .text_color(th.text_primary)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.pl_focus_field = 1;
                                                this.search_focused = false;
                                                cx.notify();
                                            }))
                                            .child(if self.pl_draft_name.is_empty() {
                                                "Ej. Evening Screening".to_string()
                                            } else {
                                                self.pl_draft_name.clone()
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(div().text_size(px(11.0)).text_color(th.text_secondary).child("Descripción"))
                                    .child(
                                        div()
                                            .id("pl-ed-desc")
                                            .cursor_text()
                                            .h(px(34.0))
                                            .px_3()
                                            .rounded_xl()
                                            .bg(th.bg_card)
                                            .border_1()
                                            .border_color(if self.pl_focus_field == 2 { th.accent } else { th.border })
                                            .flex()
                                            .items_center()
                                            .text_xs()
                                            .text_color(if self.pl_draft_desc.is_empty() {
                                                th.text_muted
                                            } else {
                                                th.text_primary
                                            })
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.pl_focus_field = 2;
                                                this.search_focused = false;
                                                cx.notify();
                                            }))
                                            .child(if self.pl_draft_desc.is_empty() {
                                                "Descripción breve...".to_string()
                                            } else {
                                                self.pl_draft_desc.clone()
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1p5()
                                    .child(div().text_size(px(11.0)).text_color(th.text_secondary).child("Tipo de lista"))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_wrap()
                                            .gap_1p5()
                                            .child(self.filter_pill("pl-k-mix", "Mixta (Video + Música)", self.pl_draft_kind == "mixed", th).on_click(cx.listener(|this, _, _, cx| {
                                                this.pl_draft_kind = "mixed".into();
                                                cx.notify();
                                            })))
                                            .child(self.filter_pill("pl-k-vid", "Solo Video", self.pl_draft_kind == "video", th).on_click(cx.listener(|this, _, _, cx| {
                                                this.pl_draft_kind = "video".into();
                                                cx.notify();
                                            })))
                                            .child(self.filter_pill("pl-k-aud", "Solo Música", self.pl_draft_kind == "audio", th).on_click(cx.listener(|this, _, _, cx| {
                                                this.pl_draft_kind = "audio".into();
                                                cx.notify();
                                            }))),
                                    ),
                            )
                            .child(div().h(px(1.0)).w_full().bg(th.border))
                            .child(div().text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(th.text_secondary).child("Orden en la playlist"))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1p5()
                                    .children(self.pl_draft_items.iter().enumerate().map(|(di, p_str)| {
                                        let pb = PathBuf::from(p_str);
                                        let name = pb.file_name().and_then(|n| n.to_str()).unwrap_or("Archivo").to_string();
                                        div()
                                            .id(SharedString::from(format!("pl-ed-item-{di}")))
                                            .p_2()
                                            .rounded_xl()
                                            .bg(th.bg_card)
                                            .border_1()
                                            .border_color(th.border)
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(th.text_primary)
                                                    .child(truncate_name(&name, 28)),
                                            )
                                            .child(
                                                div()
                                                    .id(SharedString::from(format!("pl-ed-rm-{di}")))
                                                    .cursor_pointer()
                                                    .size(px(22.0))
                                                    .rounded_full()
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        if di < this.pl_draft_items.len() {
                                                            this.pl_draft_items.remove(di);
                                                            cx.notify();
                                                        }
                                                    }))
                                                    .child(svg().path("icons/close.svg").size(px(11.0)).text_color(th.text_muted)),
                                            )
                                    })),
                            ),
                    )
                    // Right: Agregar desde biblioteca
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .p_4()
                            .rounded_2xl()
                            .bg(th.bg_card_subtle)
                            .border_1()
                            .border_color(th.border)
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(th.text_primary)
                                    .child("Agregar desde biblioteca"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .child(self.filter_pill("pl-lib-all", "Todo", self.pl_lib_filter == "all", th).on_click(cx.listener(|this, _, _, cx| {
                                        this.pl_lib_filter = "all".into();
                                        cx.notify();
                                    })))
                                    .child(self.filter_pill("pl-lib-vid", "Videos", self.pl_lib_filter == "video", th).on_click(cx.listener(|this, _, _, cx| {
                                        this.pl_lib_filter = "video".into();
                                        cx.notify();
                                    })))
                                    .child(self.filter_pill("pl-lib-aud", "Música", self.pl_lib_filter == "audio", th).on_click(cx.listener(|this, _, _, cx| {
                                        this.pl_lib_filter = "audio".into();
                                        cx.notify();
                                    }))),
                            )
                            .child(
                                div()
                                    .id("pl-lib-search")
                                    .cursor_text()
                                    .h(px(34.0))
                                    .px_3()
                                    .rounded_full()
                                    .bg(th.bg_card)
                                    .border_1()
                                    .border_color(if self.pl_focus_field == 3 { th.accent } else { th.border })
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.pl_focus_field = 3;
                                        this.search_focused = false;
                                        cx.notify();
                                    }))
                                    .child(svg().path("icons/search.svg").size(px(13.0)).text_color(th.text_muted))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(if self.pl_lib_search.is_empty() {
                                                th.text_muted
                                            } else {
                                                th.text_primary
                                            })
                                            .child(if self.pl_lib_search.is_empty() {
                                                "Buscar películas, pistas FLAC o carpetas...".to_string()
                                            } else {
                                                self.pl_lib_search.clone()
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .children(lib_items.into_iter().enumerate().map(|(li, m)| {
                                        let p_str = m.path.to_string_lossy().to_string();
                                        let added = self.pl_draft_items.contains(&p_str);
                                        div()
                                            .id(SharedString::from(format!("pl-ed-lib-{li}")))
                                            .p_2p5()
                                            .rounded_xl()
                                            .bg(th.bg_card)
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
                                                    .gap_2p5()
                                                    .min_w_0()
                                                    .child(
                                                        div()
                                                            .w(px(46.0))
                                                            .h(px(34.0))
                                                            .rounded_lg()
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
                                                                    .size(px(14.0))
                                                                    .text_color(th.accent)
                                                                    .into_any_element()]
                                                            }),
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
                                                                    .child(truncate_name(&m.name, 30)),
                                                            )
                                                            .child(
                                                                div()
                                                                    .text_size(px(10.5))
                                                                    .text_color(th.text_secondary)
                                                                    .child(format!("{} · {:.1} MB", m.resolution, m.size_mb)),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .id(SharedString::from(format!("pl-ed-add-{li}")))
                                                    .cursor_pointer()
                                                    .px_3()
                                                    .py_1()
                                                    .rounded_full()
                                                    .bg(if added { th.pill_bg } else { th.accent })
                                                    .text_size(px(11.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(if added { th.text_secondary } else { rgb(0xffffff) })
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        if !added {
                                                            this.pl_draft_items.push(p_str.clone());
                                                            cx.notify();
                                                        }
                                                    }))
                                                    .child(if added { "Agregado" } else { "+ Agregar" }),
                                            )
                                    })),
                            ),
                    ),
            )
            .into_any_element()
    }
}
