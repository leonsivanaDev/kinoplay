use gpui::{
    div, prelude::*, px, rgb, rgba, svg, Context, FontWeight, MouseButton, MouseDownEvent,
    MouseMoveEvent, SharedString,
};

use crate::player::{
    clear_thumbnail_cache, compute_verification_report, register_windows_file_associations,
    PlayerConfig,
};
use crate::theme::tr;
use crate::{bg_appearance_from_style, KinoPlayApp, ViewMode};

impl KinoPlayApp {
    pub(crate) fn render_settings_section(
        &self,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.config.language.as_str();
        let mode_label = match self.config.bg_style.as_str() {
            "transparent" => tr(lang, "Transparente", "Transparent", "Transparent", "Transparente"),
            "blurred" => tr(lang, "Blur", "Blur", "Flou", "Desfoque"),
            _ => tr(lang, "Sólido", "Solid", "Solide", "Sólido"),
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
                                    .child(tr(lang, "Ajustes de la aplicación", "Application settings", "Paramètres de l'application", "Configurações do aplicativo")),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(th.text_secondary)
                                    .child(tr(lang, "Personaliza el tema, transparencia de ventana, colores de acento, idioma y preferencias de reproducción", "Customize theme, window transparency, accent colors, language and playback preferences", "Personnalisez le thème, la transparence, les couleurs d'accent, la langue et la lecture", "Personalize o tema, transparência da janela, cores de destaque, idioma e preferências de reprodução")),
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
                                    .child(format!("{}: {mode_label} · {acc_hex} · {lang_upper}", tr(lang, "Modo", "Mode", "Mode", "Modo"))),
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
                                    .child(tr(lang, "Restablecer", "Reset", "Réinitialiser", "Restaurar")),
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
                                        this.status_text = tr(
                                            &this.config.language,
                                            "Ajustes guardados",
                                            "Settings saved",
                                            "Paramètres enregistrés",
                                            "Configurações salvas",
                                        )
                                        .into();
                                        cx.notify();
                                    }))
                                    .child(svg().path("icons/check.svg").size(px(12.0)).text_color(rgb(0xffffff)))
                                    .child(tr(lang, "Guardar cambios", "Save changes", "Enregistrer", "Salvar alterações")),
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
                                            .child(tr(lang, "Apariencia y modo de ventana", "Appearance & window mode", "Apparence et mode de fenêtre", "Aparência e modo da janela")),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(th.text_secondary)
                                            .child(tr(lang, "Elige el tema base y el acabado de la superficie de KinoPlay (aplica en tiempo real)", "Choose the base theme and window surface finish (applies live)", "Choisissez le thème de base et la finition de surface (en temps réel)", "Escolha o tema base e o acabamento da janela do KinoPlay (em tempo real)")),
                                    ),
                            ),
                    )
                    // Tema base (3 cards)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .child(div().text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(th.text_secondary).child(tr(lang, "Tema base", "Base theme", "Thème de base", "Tema base")))
                            .child(
                                div()
                                    .grid()
                                    .grid_cols(3)
                                    .gap_3()
                                    .child(self.set_theme_pill("light", tr(lang, "Claro", "Light", "Clair", "Claro"), tr(lang, "Editorial Ivory", "Editorial Ivory", "Ivoire éditorial", "Marfim editorial"), th, cx))
                                    .child(self.set_theme_pill("dark", tr(lang, "Oscuro", "Dark", "Sombre", "Escuro"), tr(lang, "Cine nocturno", "Night cinema", "Cinéma nocturne", "Cinema noturno"), th, cx))
                                    .child(self.set_theme_pill("system", tr(lang, "Automático", "Automatic", "Automatique", "Automático"), tr(lang, "Según sistema", "Follow system", "Selon le système", "Seguir sistema"), th, cx)),
                            ),
                    )
                    // Estilo de superficie (3 cards)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .child(div().text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(th.text_secondary).child(tr(lang, "Estilo de superficie", "Surface style", "Style de surface", "Estilo de superfície")))
                            .child(
                                div()
                                    .grid()
                                    .grid_cols(3)
                                    .gap_3()
                                    .child(self.set_surface_pill("transparent", tr(lang, "Transparente", "Transparent", "Transparent", "Transparente"), tr(lang, "Deja ver el fondo detrás", "Shows the desktop behind", "Laisse voir l'arrière-plan", "Mostra o fundo atrás"), "45%", th, cx))
                                    .child(self.set_surface_pill("blurred", tr(lang, "Blur (Cristal)", "Blur (Glass)", "Flou (Verre)", "Desfoque (Vidro)"), tr(lang, "Desenfoque esmerilado", "Frosted blur effect", "Flou dépoli", "Efeito de vidro fosco"), "24px", th, cx))
                                    .child(self.set_surface_pill("opaque", tr(lang, "Sólido", "Solid", "Solide", "Sólido"), tr(lang, "Opacidad editorial total", "Full solid opacity", "Opacité totale", "Opacidade total"), "100%", th, cx)),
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
                                            .child(tr(lang, "Intensidad de desenfoque y opacidad", "Blur & opacity intensity", "Intensité du flou et de l'opacité", "Intensidade do desfoque e opacidade")),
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
                                    .child(div().text_sm().font_weight(FontWeight::BOLD).text_color(th.text_primary).child(tr(lang, "Colores de acento y fondo", "Accent & background colors", "Couleurs d'accent et de fond", "Cores de destaque e fundo")))
                                    .child(div().text_size(px(11.0)).text_color(th.text_secondary).child(tr(lang, "Personaliza botones activos, barras y color de fondo", "Customize active buttons, bars and background color", "Personnalisez les boutons actifs, barres et couleur de fond", "Personalize botões ativos, barras e cor de fundo"))),
                            )
                            .child(
                                div()
                                    .grid()
                                    .grid_cols(3)
                                    .gap_2()
                                    .child(self.set_accent_chip(tr(lang, "Siena", "Sienna", "Sienne", "Siena"), 0x8B2B0E, th, cx))
                                    .child(self.set_accent_chip(tr(lang, "Cobalto", "Cobalt", "Cobalt", "Cobalto"), 0x0051D5, th, cx))
                                    .child(self.set_accent_chip(tr(lang, "Esmeralda", "Emerald", "Émeraude", "Esmeralda"), 0x166534, th, cx))
                                    .child(self.set_accent_chip(tr(lang, "Ciruela", "Plum", "Prune", "Ameixa"), 0x6B21A8, th, cx))
                                    .child(self.set_accent_chip(tr(lang, "Grafito", "Graphite", "Graphite", "Grafite"), 0x27272A, th, cx))
                                    .child(self.set_accent_chip(tr(lang, "Índigo", "Indigo", "Indigo", "Índigo"), 0x2563EB, th, cx)),
                            )
                            .child(div().h(px(1.0)).w_full().bg(th.border))
                            .child(div().text_size(px(11.0)).font_weight(FontWeight::SEMIBOLD).text_color(th.text_secondary).child(tr(lang, "Color de fondo", "Background color", "Couleur de fond", "Cor de fundo")))
                            .child(
                                div()
                                    .grid()
                                    .grid_cols(3)
                                    .gap_2()
                                    .child(self.set_bg_chip("Auto", 0, th, cx))
                                    .child(self.set_bg_chip(tr(lang, "Ivory", "Ivory", "Ivoire", "Marfim"), 0xFBF8F3, th, cx))
                                    .child(self.set_bg_chip(tr(lang, "Arena", "Sand", "Sable", "Areia"), 0xEFE6D8, th, cx))
                                    .child(self.set_bg_chip(tr(lang, "Pizarra", "Slate", "Ardoise", "Ardósia"), 0x141210, th, cx))
                                    .child(self.set_bg_chip(tr(lang, "Noche", "Night", "Nuit", "Noite"), 0x0F172A, th, cx))
                                    .child(self.set_bg_chip(tr(lang, "Bosque", "Forest", "Forêt", "Floresta"), 0x0E1A14, th, cx)),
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
                                    .child(div().text_sm().font_weight(FontWeight::BOLD).text_color(th.text_primary).child(tr(lang, "Idioma y subtítulos", "Language & subtitles", "Langue et sous-titres", "Idioma e legendas")))
                                    .child(div().text_size(px(11.0)).text_color(th.text_secondary).child(tr(lang, "Configura el idioma de la app y las pistas predeterminadas", "Configure app language and default tracks", "Configurez la langue et les pistes par défaut", "Configure o idioma do aplicativo e as faixas padrão"))),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1p5()
                                    .child(div().text_size(px(11.0)).text_color(th.text_secondary).child(tr(lang, "Idioma de la interfaz", "Interface language", "Langue de l'interface", "Idioma da interface")))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_wrap()
                                            .gap_1p5()
                                            .child(self.set_lang_chip("es", "Español", th, cx))
                                            .child(self.set_lang_chip("en", "English", th, cx))
                                            .child(self.set_lang_chip("fr", "Français", th, cx))
                                            .child(self.set_lang_chip("pt-BR", "Português (Brasil)", th, cx)),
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
                                                this.config.default_sub_lang = match this.config.default_sub_lang.to_ascii_lowercase().as_str() {
                                                    "es" => "en".into(),
                                                    "en" => "pt-BR".into(),
                                                    _ => "es".into(),
                                                };
                                                let _ = this.config.save();
                                                cx.notify();
                                            }))
                                            .child(div().text_size(px(10.0)).text_color(th.text_muted).child(tr(lang, "Subtítulos por defecto", "Default subtitles", "Sous-titres par défaut", "Legendas padrão")))
                                            .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(th.text_primary).child(
                                                match self.config.default_sub_lang.to_ascii_lowercase().as_str() {
                                                    "es" => "Español (.srt / .ass)",
                                                    "pt" | "pt-br" => "Português (BR) (.srt / .ass)",
                                                    _ => "English (.srt / .ass)",
                                                }
                                            )),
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
                                            .child(div().text_size(px(10.0)).text_color(th.text_muted).child(tr(lang, "Audio predeterminado", "Default audio", "Audio par défaut", "Áudio padrão")))
                                            .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(th.text_primary).child(if self.config.default_audio_mode == "original" {
                                                tr(lang, "Pista original", "Original track", "Piste originale", "Faixa original")
                                            } else {
                                                tr(lang, "Estéreo 48 kHz", "Stereo 48 kHz", "Stéréo 48 kHz", "Estéreo 48 kHz")
                                            })),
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
                                    .child(div().text_sm().font_weight(FontWeight::BOLD).text_color(th.text_primary).child(tr(lang, "Biblioteca y reproducción", "Library & playback", "Bibliothèque et lecture", "Biblioteca e reprodução")))
                                    .child(div().text_size(px(11.0)).text_color(th.text_secondary).child(tr(lang, "Comportamiento del reproductor, decodificación y asociación de archivos", "Player behavior, decoding and file associations", "Comportement du lecteur, décodage et associations", "Comportamento do reprodutor, decodificação e associação de arquivos"))),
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
                                                    this.status_text = tr(
                                                        &this.config.language,
                                                        "KinoPlay registrado en Abrir con",
                                                        "KinoPlay registered in Open with",
                                                        "KinoPlay enregistré dans Ouvrir avec",
                                                        "KinoPlay registrado em Abrir com",
                                                    )
                                                    .into();
                                                }
                                                cx.notify();
                                            }))
                                            .child(tr(lang, "Registrar en \"Abrir con\"", "Register in \"Open with\"", "Enregistrer dans \"Ouvrir avec\"", "Registrar em \"Abrir com\"")),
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
                                            .child(tr(lang, "Verificar librerías", "Verify libraries", "Vérifier les bibliothèques", "Verificar bibliotecas")),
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
                                    tr(lang, "Escaneo automático al iniciar", "Auto-scan on startup", "Analyse auto au démarrage", "Varredura automática ao iniciar"),
                                    tr(lang, "Detecta nuevos archivos en carpetas vinculadas", "Detects new files in linked folders", "Détecte les nouveaux fichiers dans vos dossiers", "Detecta novos arquivos nas pastas vinculadas"),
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
                                    tr(lang, "Aceleración por hardware (GPU)", "Hardware acceleration (GPU)", "Accélération matérielle (GPU)", "Aceleração por hardware (GPU)"),
                                    tr(lang, "Decodificación fluida para video 4K HDR y HEVC", "Smooth decoding for 4K HDR and HEVC video", "Décodage fluide pour la vidéo 4K HDR et HEVC", "Decodificação fluida para vídeo 4K HDR e HEVC"),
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
                                    tr(lang, "Reproducción continua", "Continuous playback", "Lecture continue", "Reprodução contínua"),
                                    tr(lang, "Salta automáticamente al siguiente elemento de la cola", "Automatically advances to the next item in queue", "Passe automatiquement à l'élément suivant", "Avança automaticamente para o próximo item da fila"),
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
                                    tr(lang, "Ocultar controles flotantes", "Auto-hide floating controls", "Masquer les contrôles flottants", "Ocultar controles flutuantes"),
                                    tr(lang, "Esconde la barra flotante tras 3 s de inactividad", "Hides the floating bar after 3 s of inactivity", "Masque la barre flottante après 3 s d'inactivité", "Esconde a barra flutuante após 3 s de inatividade"),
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
                            .child(tr(lang, "Limpiar caché de carátulas y miniaturas", "Clear covers & thumbnails cache", "Vider le cache des vignettes", "Limpar cache de capas e miniaturas")),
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
        let active = self.config.language.eq_ignore_ascii_case(code)
            || (code == "pt-BR" && self.config.language.eq_ignore_ascii_case("pt"));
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
