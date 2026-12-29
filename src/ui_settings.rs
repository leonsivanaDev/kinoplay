use gpui::{
    div, prelude::*, px, rgb, rgba, svg, Context, FontWeight, MouseButton, MouseDownEvent,
    MouseMoveEvent, SharedString,
};

use crate::player::{
    clear_thumbnail_cache, compute_verification_report, register_windows_file_associations,
    PlayerConfig,
};
use crate::{bg_appearance_from_style, KinoPlayApp, ViewMode};

impl KinoPlayApp {
    pub(crate) fn render_settings_section(
        &self,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mode_label = match self.config.bg_style.as_str() {
            "transparent" => "Transparente",
            "blurred" => "Blur",
            _ => "Sólido",
        };
        let acc_hex = format!("#{:06X}", self.config.accent_color & 0xffffff);
        let lang_upper = self.config.language.to_ascii_uppercase();

        div()
            .flex()
            .flex_col()
            .gap_4()
            // Header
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
                                    .child("Ajustes de la aplicación"),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(th.text_secondary)
                                    .child("Personaliza el tema, transparencia de ventana, colores de acento, idioma y preferencias de reproducción"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .px_3()
                                    .py_1()
                                    .rounded_full()
                                    .bg(th.pill_bg)
                                    .border_1()
                                    .border_color(th.border)
                                    .text_size(px(10.5))
                                    .text_color(th.text_secondary)
                                    .child(format!("Modo: {mode_label} · {acc_hex} · {lang_upper}")),
                            )
                            .child(
                                div()
                                    .id("set-reset-btn")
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
                                    .hover(|h| h.bg(th.pill_bg))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let keep_folders = this.config.folders.clone();
                                        let keep_favs = this.config.favorites.clone();
                                        let keep_rec = this.config.recent_progress.clone();
                                        let keep_onb = this.config.onboarding_completed;
                                        this.config = PlayerConfig {
                                            folders: keep_folders,
                                            favorites: keep_favs,
                                            recent_progress: keep_rec,
                                            onboarding_completed: keep_onb,
                                            ..Default::default()
                                        };
                                        window.set_background_appearance(bg_appearance_from_style(
                                            &this.config.bg_style,
                                        ));
                                        let _ = this.config.save();
                                        cx.notify();
                                    }))
                                    .child(svg().path("icons/refresh.svg").size(px(12.0)).text_color(th.text_secondary))
                                    .child("Restablecer"),
                            )
                            .child(
                                div()
                                    .id("set-save-btn")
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
                                    .hover(|h| h.bg(th.accent_hover))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let _ = this.config.save();
                                        this.status_text = "Ajustes guardados".into();
                                        cx.notify();
                                    }))
                                    .child(svg().path("icons/check.svg").size(px(12.0)).text_color(rgb(0xffffff)))
                                    .child("Guardar cambios"),
                            ),
                    ),
            )
            // Card 1: Apariencia y modo de ventana (WITHOUT Vista previa en vivo)
            .child(
                div()
                    .p_4()
                    .rounded_2xl()
                    .bg(th.bg_card_subtle)
                    .border_1()
                    .border_color(th.border)
                    .flex()
                    .flex_col()
                    .gap_3p5()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2p5()
                            .child(
                                div()
                                    .size(px(30.0))
                                    .rounded_full()
                                    .bg(th.accent_soft)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(svg().path("icons/palette.svg").size(px(15.0)).text_color(th.accent)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(th.text_primary)
                                            .child("Apariencia y modo de ventana"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(th.text_secondary)
                                            .child("Elige el tema base y el acabado de la superficie de KinoPlay (aplica en tiempo real)"),
                                    ),
                            ),
                    )
                    // Tema base (3 cards)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .child(div().text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(th.text_secondary).child("Tema base"))
                            .child(
                                div()
                                    .grid()
                                    .grid_cols(3)
                                    .gap_3()
                                    .child(self.set_theme_pill("light", "Claro", "Editorial Ivory", th, cx))
                                    .child(self.set_theme_pill("dark", "Oscuro", "Cine nocturno", th, cx))
                                    .child(self.set_theme_pill("system", "Automático", "Según sistema", th, cx)),
                            ),
                    )
                    // Estilo de superficie (3 cards)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .child(div().text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(th.text_secondary).child("Estilo de superficie"))
                            .child(
                                div()
                                    .grid()
                                    .grid_cols(3)
                                    .gap_3()
                                    .child(self.set_surface_pill("transparent", "Transparente", "Deja ver el fondo detrás", "45%", th, cx))
                                    .child(self.set_surface_pill("blurred", "Blur (Cristal)", "Desenfoque esmerilado", "24px", th, cx))
                                    .child(self.set_surface_pill("opaque", "Sólido", "Opacidad editorial total", "100%", th, cx)),
                            ),
                    )
                    // Intensidad de desenfoque y opacidad slider
                    .child(
                        div()
                            .p_3()
                            .rounded_xl()
                            .bg(th.bg_card)
                            .border_1()
                            .border_color(th.border)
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
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(th.text_primary)
                                            .child("Intensidad de desenfoque y opacidad"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(th.accent)
                                            .child(format!("{}%", self.config.glass_opacity)),
                                    ),
                            )
                            .child({
                                let pct = (self.config.glass_opacity as f32 / 100.0).clamp(0.15, 1.0);
                                div()
                                    .id("set-opacity-slider")
                                    .w_full()
                                    .h(px(18.0))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                                            let win_w: f32 = window.viewport_size().width.into();
                                            let left_x = if this.config.sidebar_expanded { 264.0 } else { 116.0 };
                                            let track_w = (win_w - left_x - 64.0).max(120.0);
                                            let rel_x: f32 = ev.position.x.into();
                                            let ratio = ((rel_x - left_x) / track_w).clamp(0.25, 1.0);
                                            this.config.glass_opacity = (ratio * 100.0).round() as u8;
                                            let _ = this.config.save();
                                            cx.notify();
                                        }),
                                    )
                                    .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, window, cx| {
                                        if ev.pressed_button == Some(MouseButton::Left) {
                                            let win_w: f32 = window.viewport_size().width.into();
                                            let left_x = if this.config.sidebar_expanded { 264.0 } else { 116.0 };
                                            let track_w = (win_w - left_x - 64.0).max(120.0);
                                            let rel_x: f32 = ev.position.x.into();
                                            let ratio = ((rel_x - left_x) / track_w).clamp(0.25, 1.0);
                                            let v = (ratio * 100.0).round() as u8;
                                            if v != this.config.glass_opacity {
                                                this.config.glass_opacity = v;
                                                let _ = this.config.save();
                                                cx.notify();
                                            }
                                        }
                                    }))
                                    .child(
                                        div()
                                            .w_full()
                                            .h(px(5.0))
                                            .rounded_full()
                                            .bg(th.border)
                                            .flex()
                                            .items_center()
                                            .child(div().h_full().w(gpui::relative(pct)).rounded_full().bg(th.accent))
                                            .child(div().size(px(12.0)).rounded_full().bg(th.accent).border_2().border_color(rgb(0xffffff)).ml(px(-6.0))),
                                    )
                            }),
                    ),
            )
            // Row 2: Colores de acento (Left) & Idioma y subtítulos (Right)
            .child(
                div()
                    .grid()
                    .grid_cols(2)
                    .gap_4()
                    .child(
                        // Colores de acento y fondo
                        div()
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
                                    .flex_col()
                                    .child(div().text_sm().font_weight(FontWeight::BOLD).text_color(th.text_primary).child("Colores de acento y fondo"))
                                    .child(div().text_size(px(11.0)).text_color(th.text_secondary).child("Personaliza botones activos, barras y color de fondo")),
                            )
                            .child(
                                div()
                                    .grid()
                                    .grid_cols(3)
                                    .gap_2()
                                    .child(self.set_accent_chip("Siena", 0x8B2B0E, th, cx))
                                    .child(self.set_accent_chip("Cobalto", 0x0051D5, th, cx))
                                    .child(self.set_accent_chip("Esmeralda", 0x166534, th, cx))
                                    .child(self.set_accent_chip("Ciruela", 0x6B21A8, th, cx))
                                    .child(self.set_accent_chip("Grafito", 0x27272A, th, cx))
                                    .child(self.set_accent_chip("Índigo", 0x2563EB, th, cx)),
                            )
                            .child(div().h(px(1.0)).w_full().bg(th.border))
                            .child(div().text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(th.text_secondary).child("Color de fondo"))
                            .child(
                                div()
                                    .grid()
                                    .grid_cols(3)
                                    .gap_2()
                                    .child(self.set_bg_chip("Auto", 0, th, cx))
                                    .child(self.set_bg_chip("Ivory", 0xFBF8F3, th, cx))
                                    .child(self.set_bg_chip("Arena", 0xEFE6D8, th, cx))
                                    .child(self.set_bg_chip("Pizarra", 0x141210, th, cx))
                                    .child(self.set_bg_chip("Noche", 0x0F172A, th, cx))
                                    .child(self.set_bg_chip("Bosque", 0x0E1A14, th, cx)),
                            ),
                    )
                    .child(
                        // Idioma y subtítulos
                        div()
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
                                    .flex_col()
                                    .child(div().text_sm().font_weight(FontWeight::BOLD).text_color(th.text_primary).child("Idioma y subtítulos"))
                                    .child(div().text_size(px(11.0)).text_color(th.text_secondary).child("Configura el idioma de la app y las pistas predeterminadas")),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1p5()
                                    .child(div().text_size(px(11.0)).text_color(th.text_secondary).child("Idioma de la interfaz"))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_wrap()
                                            .gap_1p5()
                                            .child(self.set_lang_chip("es", "Español", th, cx))
                                            .child(self.set_lang_chip("en", "English", th, cx))
                                            .child(self.set_lang_chip("fr", "Français", th, cx))
                                            .child(self.set_lang_chip("pt", "Português", th, cx)),
                                    ),
                            )
                            .child(
                                div()
                                    .grid()
                                    .grid_cols(2)
                                    .gap_2()
                                    .child(
                                        div()
                                            .id("set-sub-lang")
                                            .cursor_pointer()
                                            .p_2()
                                            .rounded_xl()
                                            .bg(th.bg_card)
                                            .border_1()
                                            .border_color(th.border)
                                            .flex()
                                            .flex_col()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.config.default_sub_lang = if this.config.default_sub_lang == "es" {
                                                    "en".into()
                                                } else {
                                                    "es".into()
                                                };
                                                let _ = this.config.save();
                                                cx.notify();
                                            }))
                                            .child(div().text_size(px(10.0)).text_color(th.text_muted).child("Subtítulos por defecto"))
                                            .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(th.text_primary).child(if self.config.default_sub_lang == "es" { "Español (.srt / .ass)" } else { "English (.srt / .ass)" })),
                                    )
                                    .child(
                                        div()
                                            .id("set-aud-mode")
                                            .cursor_pointer()
                                            .p_2()
                                            .rounded_xl()
                                            .bg(th.bg_card)
                                            .border_1()
                                            .border_color(th.border)
                                            .flex()
                                            .flex_col()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.config.default_audio_mode = if this.config.default_audio_mode == "original" {
                                                    "stereo".into()
                                                } else {
                                                    "original".into()
                                                };
                                                let _ = this.config.save();
                                                cx.notify();
                                            }))
                                            .child(div().text_size(px(10.0)).text_color(th.text_muted).child("Audio predeterminado"))
                                            .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(th.text_primary).child(if self.config.default_audio_mode == "original" { "Pista original" } else { "Estéreo 48 kHz" })),
                                    ),
                            ),
                    ),
            )
            // Card 3: Biblioteca y reproducción + Registrar en "Abrir con"
            .child(
                div()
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
                                    .flex()
                                    .flex_col()
                                    .child(div().text_sm().font_weight(FontWeight::BOLD).text_color(th.text_primary).child("Biblioteca y reproducción"))
                                    .child(div().text_size(px(11.0)).text_color(th.text_secondary).child("Comportamiento del reproductor, decodificación y asociación de archivos")),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .id("reg-default-app-btn")
                                            .cursor_pointer()
                                            .px_3()
                                            .py_1p5()
                                            .rounded_full()
                                            .bg(th.accent_soft)
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(th.accent)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                if register_windows_file_associations().is_ok() {
                                                    this.config.associations_registered = true;
                                                    let _ = this.config.save();
                                                    this.status_text = "KinoPlay registrado en Abrir con".into();
                                                }
                                                cx.notify();
                                            }))
                                            .child("Registrar en \"Abrir con\""),
                                    )
                                    .child(
                                        div()
                                            .id("reopen-onboarding-btn")
                                            .cursor_pointer()
                                            .px_3()
                                            .py_1p5()
                                            .rounded_full()
                                            .bg(th.bg_card)
                                            .border_1()
                                            .border_color(th.border)
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(th.text_primary)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.verification = compute_verification_report(&this.library, &this.config);
                                                this.mode = ViewMode::Onboarding;
                                                cx.notify();
                                            }))
                                            .child("Verificar librerías"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .grid()
                            .grid_cols(2)
                            .gap_2p5()
                            .child(
                                self.set_toggle_card(
                                    "set-tog-scan",
                                    "Escaneo automático al iniciar",
                                    "Detecta nuevos archivos en carpetas vinculadas",
                                    self.config.auto_scan_on_start,
                                    th,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.config.auto_scan_on_start = !this.config.auto_scan_on_start;
                                    let _ = this.config.save();
                                    cx.notify();
                                })),
                            )
                            .child(
                                self.set_toggle_card(
                                    "set-tog-hw",
                                    "Aceleración por hardware (GPU)",
                                    "Decodificación fluida para video 4K HDR y HEVC",
                                    self.config.hw_accel,
                                    th,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.config.hw_accel = !this.config.hw_accel;
                                    let _ = this.config.save();
                                    cx.notify();
                                })),
                            )
                            .child(
                                self.set_toggle_card(
                                    "set-tog-cont",
                                    "Reproducción continua",
                                    "Salta automáticamente al siguiente elemento de la cola",
                                    self.config.continuous_play,
                                    th,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.config.continuous_play = !this.config.continuous_play;
                                    let _ = this.config.save();
                                    cx.notify();
                                })),
                            )
                            .child(
                                self.set_toggle_card(
                                    "set-tog-hide",
                                    "Ocultar controles flotantes",
                                    "Esconde la barra flotante tras 3 s de inactividad",
                                    self.config.auto_hide_controls,
                                    th,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.config.auto_hide_controls = !this.config.auto_hide_controls;
                                    let _ = this.config.save();
                                    cx.notify();
                                })),
                            ),
                    )
                    .child(
                        div()
                            .id("clear-cache-btn")
                            .cursor_pointer()
                            .px_3p5()
                            .py_1p5()
                            .rounded_full()
                            .bg(th.pill_bg)
                            .text_xs()
                            .text_color(th.text_secondary)
                            .flex()
                            .items_center()
                            .justify_center()
                            .on_click(cx.listener(|this, _, _, cx| {
                                let _ = clear_thumbnail_cache();
                                this.rescan_library();
                                cx.notify();
                            }))
                            .child("Limpiar caché de carátulas y miniaturas"),
                    ),
            )
    }

    fn set_theme_pill(
        &self,
        mode: &'static str,
        title: &'static str,
        sub: &'static str,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.config.theme_mode == mode;
        div()
            .id(SharedString::from(format!("set-th-{mode}")))
            .cursor_pointer()
            .p_3()
            .rounded_xl()
            .bg(if active { th.accent_soft } else { th.bg_card })
            .border_1()
            .border_color(if active { th.accent } else { th.border })
            .flex()
            .flex_col()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.config.theme_mode = mode.to_string();
                this.config.follow_host_look = mode == "system";
                let _ = this.config.save();
                cx.notify();
            }))
            .child(div().text_xs().font_weight(FontWeight::BOLD).text_color(if active { th.accent } else { th.text_primary }).child(title))
            .child(div().text_size(px(10.5)).text_color(th.text_secondary).child(sub))
    }

    fn set_surface_pill(
        &self,
        style: &'static str,
        title: &'static str,
        sub: &'static str,
        badge: &'static str,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.config.bg_style == style;
        div()
            .id(SharedString::from(format!("set-sf-{style}")))
            .cursor_pointer()
            .p_3()
            .rounded_xl()
            .bg(if active { th.accent_soft } else { th.bg_card })
            .border_1()
            .border_color(if active { th.accent } else { th.border })
            .flex()
            .flex_col()
            .gap_0p5()
            .on_click(cx.listener(move |this, _, window, cx| {
                this.config.bg_style = style.to_string();
                this.config.follow_host_look = false;
                window.set_background_appearance(bg_appearance_from_style(style));
                let _ = this.config.save();
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_xs().font_weight(FontWeight::BOLD).text_color(if active { th.accent } else { th.text_primary }).child(title))
                    .child(div().text_size(px(10.0)).text_color(th.text_muted).child(badge)),
            )
            .child(div().text_size(px(10.5)).text_color(th.text_secondary).child(sub))
    }

    fn set_accent_chip(
        &self,
        name: &'static str,
        hex: u32,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = (self.config.accent_color & 0xffffff) == (hex & 0xffffff);
        div()
            .id(SharedString::from(format!("set-acc-{hex:x}")))
            .cursor_pointer()
            .p_2()
            .rounded_xl()
            .bg(if active { th.accent_soft } else { th.bg_card })
            .border_1()
            .border_color(if active { th.accent } else { th.border })
            .flex()
            .items_center()
            .gap_2()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.config.accent_color = hex;
                this.config.follow_host_look = false;
                let _ = this.config.save();
                cx.notify();
            }))
            .child(div().size(px(16.0)).rounded_full().bg(rgb(hex)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(div().text_size(px(11.0)).font_weight(FontWeight::BOLD).text_color(th.text_primary).child(name))
                    .child(div().text_size(px(9.5)).text_color(th.text_muted).child(format!("#{hex:06X}"))),
            )
    }

    fn set_bg_chip(
        &self,
        name: &'static str,
        hex: u32,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = (self.config.bg_color & 0xffffff) == (hex & 0xffffff);
        let swatch = if hex == 0 {
            rgb(0x9C8F84)
        } else {
            rgb(hex)
        };
        div()
            .id(SharedString::from(format!("set-bg-{hex:x}")))
            .cursor_pointer()
            .p_2()
            .rounded_xl()
            .bg(if active { th.accent_soft } else { th.bg_card })
            .border_1()
            .border_color(if active { th.accent } else { th.border })
            .flex()
            .items_center()
            .gap_2()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.config.bg_color = hex;
                this.config.follow_host_look = false;
                if hex != 0 {
                    let r = (hex >> 16) & 0xff;
                    let g = (hex >> 8) & 0xff;
                    let b = hex & 0xff;
                    let luma = (r * 299 + g * 587 + b * 114) / 1000;
                    this.config.theme_mode = if luma < 128 { "dark" } else { "light" }.to_string();
                }
                let _ = this.config.save();
                cx.notify();
            }))
            .child(div().size(px(16.0)).rounded_full().bg(swatch).border_1().border_color(th.border))
            .child(div().text_size(px(11.0)).font_weight(FontWeight::BOLD).text_color(th.text_primary).child(name))
    }

    fn set_lang_chip(
        &self,
        code: &'static str,
        label: &'static str,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.config.language == code;
        div()
            .id(SharedString::from(format!("set-lang-{code}")))
            .cursor_pointer()
            .px_3()
            .py_1()
            .rounded_full()
            .bg(if active { th.accent_soft } else { th.bg_card })
            .border_1()
            .border_color(if active { th.accent } else { th.border })
            .text_xs()
            .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
            .text_color(if active { th.accent } else { th.text_primary })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.config.language = code.to_string();
                this.config.follow_host_look = false;
                let _ = this.config.save();
                cx.notify();
            }))
            .child(label)
    }

    fn set_toggle_card(
        &self,
        id: &'static str,
        title: &'static str,
        sub: &'static str,
        on: bool,
        th: crate::theme::ThemeColors,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .cursor_pointer()
            .p_3()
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
                    .flex_col()
                    .child(div().text_xs().font_weight(FontWeight::BOLD).text_color(th.text_primary).child(title))
                    .child(div().text_size(px(10.5)).text_color(th.text_secondary).child(sub)),
            )
            .child(
                div()
                    .w(px(36.0))
                    .h(px(20.0))
                    .rounded_full()
                    .bg(if on { th.accent } else { th.border })
                    .p_0p5()
                    .flex()
                    .items_center()
                    .justify_end()
                    .when(!on, |d| d.justify_start())
                    .child(div().size(px(16.0)).rounded_full().bg(rgb(0xffffff))),
            )
    }
}
