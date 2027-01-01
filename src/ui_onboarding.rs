use gpui::{
    div, prelude::*, px, rgb, rgba, svg, Context, FontWeight, SharedString, WindowControlArea,
};

use crate::theme::tr;
use crate::{bg_appearance_from_style, KinoPlayApp, NavSection, ViewMode};

impl KinoPlayApp {
    pub(crate) fn render_onboarding_mode(
        &self,
        window: &gpui::Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let th = self.app_theme();
        let lang = self.config.language.as_str();
        let step = self.onboarding_step;

        div()
            .id("onboarding-root")
            .size_full()
            .bg(th.bg_app)
            .text_color(th.text_primary)
            .flex()
            .flex_col()
            .child(
                // Top Header with Stepper & Window Controls
                div()
                    .h(px(62.0))
                    .w_full()
                    .px_8()
                    .border_b_1()
                    .border_color(th.border)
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
                            .gap_3()
                            .child(
                                div()
                                    .size(px(36.0))
                                    .rounded_xl()
                                    .bg(th.accent)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        svg()
                                            .path("icons/film.svg")
                                            .size(px(18.0))
                                            .text_color(rgb(0xffffff)),
                                    ),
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
                                            .child("KinoPlay"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(th.text_secondary)
                                            .child(tr(
                                                lang,
                                                "Configuración inicial y verificación",
                                                "Initial setup & verification",
                                                "Configuration initiale et vérification",
                                                "Configuração inicial e verificação",
                                            )),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2p5()
                            .child(
                                self.step_pill(
                                    "onb-step-1",
                                    "1",
                                    tr(lang, "Idioma y tema", "Language & theme", "Langue et thème", "Idioma e tema"),
                                    step == 1,
                                    step > 1,
                                    th,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.onboarding_step = 1;
                                    cx.notify();
                                })),
                            )
                            .child(div().w(px(14.0)).h(px(1.0)).bg(th.border))
                            .child(
                                self.step_pill(
                                    "onb-step-2",
                                    "2",
                                    tr(lang, "Verificación", "Verification", "Vérification", "Verificação"),
                                    step == 2,
                                    step > 2,
                                    th,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.onboarding_step = 2;
                                    this.verification = crate::player::compute_verification_report(&this.library, &this.config);
                                    cx.notify();
                                })),
                            )
                            .child(div().w(px(14.0)).h(px(1.0)).bg(th.border))
                            .child(
                                self.step_pill(
                                    "onb-step-3",
                                    "3",
                                    tr(lang, "Listo", "Ready", "Prêt", "Pronto"),
                                    step == 3,
                                    false,
                                    th,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.onboarding_step = 3;
                                    cx.notify();
                                })),
                            )
                            .child(div().w(px(10.0)))
                            .child(self.render_window_controls("onb", th.text_secondary, th.win_hover, window, cx)),
                    ),
            )
            .child(
                div()
                    .id("onboarding-scroll")
                    .flex_1()
                    .overflow_y_scroll()
                    .px_8()
                    .py_5()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(match step {
                        1 => self.render_onboarding_step1(th, lang, cx).into_any_element(),
                        2 => self.render_onboarding_step2(th, lang, cx).into_any_element(),
                        _ => self.render_onboarding_step3(th, lang, cx).into_any_element(),
                    }),
            )
    }

    fn render_onboarding_step1(
        &self,
        th: crate::theme::ThemeColors,
        lang: &str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_size(px(24.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(th.text_primary)
                                    .child(tr(
                                        lang,
                                        "Paso 1: Elige tu idioma y apariencia",
                                        "Step 1: Choose your language & appearance",
                                        "Étape 1 : Choisissez votre langue et apparence",
                                        "Passo 1: Escolha seu idioma e aparência",
                                    )),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(th.text_secondary)
                                    .child(tr(
                                        lang,
                                        "Personaliza el idioma de la interfaz, tema visual, superficie y color de acento.",
                                        "Customize interface language, visual theme, surface style and accent color.",
                                        "Personnalisez la langue, le thème visuel, la surface et la couleur d'accent.",
                                        "Personalize o idioma, tema visual, superfície e cor de destaque.",
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .px_3p5()
                            .py_1p5()
                            .rounded_full()
                            .bg(th.pill_bg)
                            .border_1()
                            .border_color(th.border)
                            .text_size(px(11.5))
                            .text_color(th.text_secondary)
                            .child("1 / 3"),
                    ),
            )
            .child(
                div()
                    .grid()
                    .grid_cols(2)
                    .gap_5()
                    // Left: Language + Accent Color
                    .child(
                        div()
                            .p_5()
                            .rounded_2xl()
                            .bg(th.bg_card_subtle)
                            .border_1()
                            .border_color(th.border)
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(svg().path("icons/globe.svg").size(px(16.0)).text_color(th.accent))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(th.text_primary)
                                                    .child(tr(lang, "Idioma de la interfaz", "Interface language", "Langue de l'interface", "Idioma da interface")),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .grid()
                                            .grid_cols(2)
                                            .gap_2p5()
                                            .child(self.lang_btn("en", "English", cx))
                                            .child(self.lang_btn("es", "Español", cx))
                                            .child(self.lang_btn("fr", "Français", cx))
                                            .child(self.lang_btn("pt-BR", "Português (Brasil)", cx)),
                                    ),
                            )
                            .child(div().h(px(1.0)).w_full().bg(th.border))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(th.text_primary)
                                            .child(tr(lang, "Color de acento", "Accent color", "Couleur d'accent", "Cor de destaque")),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(self.onb_accent_dot(0x8B2B0E, th, cx))
                                            .child(self.onb_accent_dot(0x2563EB, th, cx))
                                            .child(self.onb_accent_dot(0x166534, th, cx))
                                            .child(self.onb_accent_dot(0x6B21A8, th, cx))
                                            .child(self.onb_accent_dot(0x0F766E, th, cx))
                                            .child(self.onb_accent_dot(0x27272A, th, cx)),
                                    ),
                            )
                            .child(div().h(px(1.0)).w_full().bg(th.border))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(th.text_primary)
                                            .child(tr(lang, "Estilo de superficie", "Surface style", "Style de surface", "Estilo de superfície")),
                                    )
                                    .child(
                                        div()
                                            .grid()
                                            .grid_cols(3)
                                            .gap_2()
                                            .child(self.onb_surface_btn("blurred", tr(lang, "Blur", "Blur", "Flou", "Desfoque"), th, cx))
                                            .child(self.onb_surface_btn("transparent", tr(lang, "Transparente", "Transparent", "Transparent", "Transparente"), th, cx))
                                            .child(self.onb_surface_btn("opaque", tr(lang, "Sólido", "Solid", "Solide", "Sólido"), th, cx)),
                                    ),
                            ),
                    )
                    // Right: Visual Theme
                    .child(
                        div()
                            .p_5()
                            .rounded_2xl()
                            .bg(th.bg_card_subtle)
                            .border_1()
                            .border_color(th.border)
                            .flex()
                            .flex_col()
                            .justify_between()
                            .gap_4()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2p5()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(svg().path("icons/palette.svg").size(px(16.0)).text_color(th.accent))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(th.text_primary)
                                                    .child(tr(lang, "Tema visual", "Visual theme", "Thème visuel", "Tema visual")),
                                            ),
                                    )
                                    .child(self.theme_card(
                                        "light",
                                        tr(lang, "Editorial Ivory (Claro)", "Editorial Ivory (Light)", "Editorial Ivory (Clair)", "Editorial Ivory (Claro)"),
                                        tr(lang, "Papel cálido con alta legibilidad", "Warm paper with high readability", "Papier chaud haute lisibilité", "Papel quente com alta legibilidade"),
                                        rgb(0xFAF7F2),
                                        cx,
                                    ))
                                    .child(self.theme_card(
                                        "dark",
                                        tr(lang, "Sala Oscura (Nocturno)", "Dark Theater (Night)", "Salle Sombre (Nuit)", "Sala Escura (Noturno)"),
                                        tr(lang, "Contraste suave para sesiones nocturnas", "Low contrast for night sessions", "Contraste doux pour la nuit", "Contraste suave para a noite"),
                                        rgb(0x292524),
                                        cx,
                                    ))
                                    .child(self.theme_card(
                                        "system",
                                        tr(lang, "Automático (Sistema)", "Automatic (System)", "Automatique (Système)", "Automático (Sistema)"),
                                        tr(lang, "Sigue el tema actual de Windows", "Follows current Windows theme", "Suit le thème Windows actuel", "Segue o tema atual do Windows"),
                                        rgb(0x2563EB),
                                        cx,
                                    )),
                            )
                            .child(
                                div()
                                    .pt_2()
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .child(
                                        div()
                                            .id("onb-next-1")
                                            .cursor_pointer()
                                            .px_5()
                                            .py_2p5()
                                            .rounded_full()
                                            .bg(th.accent)
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(0xffffff))
                                            .hover(|h| h.bg(th.accent_hover))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.onboarding_step = 2;
                                                this.verification = crate::player::compute_verification_report(&this.library, &this.config);
                                                cx.notify();
                                            }))
                                            .child(tr(lang, "Siguiente: Verificación", "Next: Verification", "Suivant : Vérification", "Próximo: Verificação"))
                                            .child(svg().path("icons/arrow-right.svg").size(px(14.0)).text_color(rgb(0xffffff))),
                                    ),
                            ),
                    ),
            )
    }

    fn render_onboarding_step2(
        &self,
        th: crate::theme::ThemeColors,
        lang: &str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let report = &self.verification;
        let issues_count = usize::from(report.missing_subtitles_count > 0)
            + usize::from(report.missing_covers_count > 0)
            + usize::from(!report.downloads_linked);

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_size(px(24.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(th.text_primary)
                                    .child(tr(
                                        lang,
                                        "Paso 2: Verificación de librerías y códecs",
                                        "Step 2: Library & codec verification",
                                        "Étape 2 : Vérification des bibliothèques",
                                        "Passo 2: Verificação de bibliotecas e codecs",
                                    )),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(th.text_secondary)
                                    .child(tr(
                                        lang,
                                        "Revisa tus carpetas locales, extrae carátulas faltantes y confirma los códecs activos.",
                                        "Review your local folders, extract missing covers, and confirm active codecs.",
                                        "Vérifiez vos dossiers locaux, extrayez les pochettes et confirmez les codecs.",
                                        "Revise suas pastas locais, extraia capas faltantes e confirme os codecs.",
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .px_3p5()
                            .py_1p5()
                            .rounded_full()
                            .bg(th.pill_bg)
                            .border_1()
                            .border_color(th.border)
                            .text_size(px(11.5))
                            .text_color(th.text_secondary)
                            .child(format!(
                                "{} {} · 2 / 3",
                                self.library.len(),
                                tr(lang, "archivos", "files", "fichiers", "arquivos")
                            )),
                    ),
            )
            .child(
                div()
                    .p_5()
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
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(th.accent)
                                    .child(tr(lang, "DETECTADO Y LISTO", "DETECTED & READY", "DÉTECTÉ ET PRÊT", "DETECTADO E PRONTO")),
                            )
                            .child(
                                div()
                                    .px_3()
                                    .py_1()
                                    .rounded_full()
                                    .bg(if issues_count > 0 { th.accent_soft } else { rgba(0x2563EB18) })
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(if issues_count > 0 { th.accent } else { th.blue_ok })
                                    .child(if issues_count > 0 {
                                        format!("{issues_count} {}", tr(lang, "por revisar", "to review", "à vérifier", "para revisar"))
                                    } else {
                                        tr(lang, "Todo listo", "All ready", "Tout est prêt", "Tudo pronto").to_string()
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .grid()
                            .grid_cols(2)
                            .gap_2p5()
                            .children(report.folder_stats.iter().take(3).map(|(name, path, count)| {
                                self.check_ok_row(
                                    &format!("{name} · {path}"),
                                    &format!("{count} {}", tr(lang, "archivos detectados", "media files detected", "fichiers détectés", "arquivos detectados")),
                                    tr(lang, "Completo", "Complete", "Complet", "Completo"),
                                    th,
                                )
                            }))
                            .child(self.check_ok_row(
                                tr(lang, "Códecs de reproducción y audio", "Video & audio codecs", "Codecs vidéo et audio", "Codecs de vídeo e áudio"),
                                if report.ffmpeg_ok && report.ffprobe_ok {
                                    "HEVC, H.264, AV1 & FLAC 24-bit"
                                } else {
                                    "FFmpeg / FFprobe missing in PATH"
                                },
                                if report.ffmpeg_ok {
                                    tr(lang, "Listo", "Ready", "Prêt", "Pronto")
                                } else {
                                    tr(lang, "Revisar", "Check", "Vérifier", "Verificar")
                                },
                                th,
                            )),
                    )
                    .child(
                        div()
                            .pt_1()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(th.accent)
                            .child(tr(lang, "ACCIONES RECOMENDADAS", "RECOMMENDED ACTIONS", "ACTIONS RECOMMANDÉES", "AÇÕES RECOMENDADAS")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                self.check_action_row(
                                    "onb-sub-btn",
                                    &format!(
                                        "{} {}",
                                        report.missing_subtitles_count,
                                        tr(lang, "videos sin subtítulos (.srt / .ass)", "videos missing subtitles (.srt / .ass)", "vidéos sans sous-titres", "vídeos sem legendas")
                                    ),
                                    tr(lang, "Puedes vincular otra carpeta donde guardas subtítulos", "Link another folder where you keep subtitles", "Lier un dossier de sous-titres", "Vincular outra pasta com legendas"),
                                    tr(lang, "Vincular carpeta", "Link folder", "Lier un dossier", "Vincular pasta"),
                                    false,
                                    th,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.add_folder_dialog();
                                    this.verification = crate::player::compute_verification_report(&this.library, &this.config);
                                    cx.notify();
                                })),
                            )
                            .child(
                                self.check_action_row(
                                    "onb-cov-btn",
                                    &format!(
                                        "{} {}",
                                        report.missing_covers_count,
                                        tr(lang, "carátulas y miniaturas faltantes", "missing covers & thumbnails", "pochettes manquantes", "capas e miniaturas faltando")
                                    ),
                                    tr(lang, "Extraer miniaturas de video y carátulas embebidas ahora", "Extract video thumbnails & embedded covers now", "Extraire les miniatures et pochettes maintenant", "Extrair miniaturas e capas agora"),
                                    tr(lang, "Extraer ahora", "Extract now", "Extraire", "Extrair agora"),
                                    true,
                                    th,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let (tx, rx) = std::sync::mpsc::channel();
                                    Self::spawn_thumb_loader(&this.library, tx);
                                    this.thumb_rx = rx;
                                    cx.notify();
                                })),
                            ),
                    )
                    .child(div().h(px(1.0)).w_full().bg(th.border))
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
                                    .child(
                                        div()
                                            .id("onb-back-2")
                                            .cursor_pointer()
                                            .px_4()
                                            .py_2()
                                            .rounded_full()
                                            .bg(th.bg_card)
                                            .border_1()
                                            .border_color(th.border)
                                            .text_xs()
                                            .text_color(th.text_primary)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.onboarding_step = 1;
                                                cx.notify();
                                            }))
                                            .child(tr(lang, "← Atrás", "← Back", "← Retour", "← Voltar")),
                                    )
                                    .child(
                                        div()
                                            .id("onb-recheck")
                                            .cursor_pointer()
                                            .px_4()
                                            .py_2()
                                            .rounded_full()
                                            .bg(th.bg_card)
                                            .border_1()
                                            .border_color(th.border)
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .text_xs()
                                            .text_color(th.text_primary)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.rescan_library();
                                                this.verification = crate::player::compute_verification_report(&this.library, &this.config);
                                                cx.notify();
                                            }))
                                            .child(svg().path("icons/refresh.svg").size(px(13.0)).text_color(th.text_primary))
                                            .child(tr(lang, "Volver a verificar", "Re-verify", "Revérifier", "Verificar novamente")),
                                    ),
                            )
                            .child(
                                div()
                                    .id("onb-next-2")
                                    .cursor_pointer()
                                    .px_5()
                                    .py_2p5()
                                    .rounded_full()
                                    .bg(th.accent)
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xffffff))
                                    .hover(|h| h.bg(th.accent_hover))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.onboarding_step = 3;
                                        cx.notify();
                                    }))
                                    .child(tr(lang, "Siguiente: Listo", "Next: Ready", "Suivant : Prêt", "Próximo: Pronto"))
                                    .child(svg().path("icons/arrow-right.svg").size(px(14.0)).text_color(rgb(0xffffff))),
                            ),
                    ),
            )
    }

    fn render_onboarding_step3(
        &self,
        th: crate::theme::ThemeColors,
        lang: &str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let report = &self.verification;
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_size(px(24.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(th.text_primary)
                                    .child(tr(
                                        lang,
                                        "Paso 3: ¡Tu sala personal está lista!",
                                        "Step 3: Your personal theater is ready!",
                                        "Étape 3 : Votre salle est prête !",
                                        "Passo 3: Sua sala pessoal está pronta!",
                                    )),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(th.text_secondary)
                                    .child(tr(
                                        lang,
                                        "Resumen de tu configuración inicial antes de entrar a KinoPlay.",
                                        "Summary of your initial configuration before entering KinoPlay.",
                                        "Résumé de votre configuration avant d'entrer dans KinoPlay.",
                                        "Resumo da sua configuração inicial antes de entrar no KinoPlay.",
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .px_3p5()
                            .py_1p5()
                            .rounded_full()
                            .bg(th.accent_soft)
                            .text_size(px(11.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(th.accent)
                            .child("3 / 3"),
                    ),
            )
            .child(
                div()
                    .p_5()
                    .rounded_2xl()
                    .bg(th.bg_card_subtle)
                    .border_1()
                    .border_color(th.border)
                    .flex()
                    .flex_col()
                    .gap_3p5()
                    .child(
                        div()
                            .grid()
                            .grid_cols(2)
                            .gap_3()
                            .child(self.check_ok_row(
                                tr(lang, "Idioma y tema", "Language & theme", "Langue et thème", "Idioma e tema"),
                                &format!(
                                    "{} · {} · {} {}%",
                                    lang.to_ascii_uppercase(),
                                    self.config.theme_mode,
                                    self.config.bg_style,
                                    self.config.glass_opacity
                                ),
                                tr(lang, "Configurado", "Configured", "Configuré", "Configurado"),
                                th,
                            ))
                            .child(self.check_ok_row(
                                tr(lang, "Biblioteca local", "Local library", "Bibliothèque locale", "Biblioteca local"),
                                &format!(
                                    "{} {} · {} {}",
                                    self.library.len(),
                                    tr(lang, "archivos", "files", "fichiers", "arquivos"),
                                    report.folder_stats.len(),
                                    tr(lang, "carpetas", "folders", "dossiers", "pastas")
                                ),
                                tr(lang, "Indexado", "Indexed", "Indexé", "Indexado"),
                                th,
                            ))
                            .child(self.check_ok_row(
                                tr(lang, "Motor multimedia", "Media engine", "Moteur multimédia", "Motor multimídia"),
                                "FFmpeg + FFprobe + Rodio Hi-Fi",
                                tr(lang, "Activo", "Active", "Actif", "Ativo"),
                                th,
                            ))
                            .child(self.check_ok_row(
                                tr(lang, "Asociación en Windows", "Windows integration", "Intégration Windows", "Integração Windows"),
                                tr(lang, "Disponible en \"Abrir con\" para video y audio", "Available in \"Open with\" for video & audio", "Disponible dans \"Ouvrir avec\"", "Disponível em \"Abrir com\""),
                                tr(lang, "Listo", "Ready", "Prêt", "Pronto"),
                                th,
                            )),
                    )
                    .child(div().h(px(1.0)).w_full().bg(th.border))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .id("onb-back-3")
                                    .cursor_pointer()
                                    .px_4()
                                    .py_2()
                                    .rounded_full()
                                    .bg(th.bg_card)
                                    .border_1()
                                    .border_color(th.border)
                                    .text_xs()
                                    .text_color(th.text_primary)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.onboarding_step = 2;
                                        cx.notify();
                                    }))
                                    .child(tr(lang, "← Atrás", "← Back", "← Retour", "← Voltar")),
                            )
                            .child(
                                div()
                                    .id("onb-finish")
                                    .cursor_pointer()
                                    .px_6()
                                    .py_2p5()
                                    .rounded_full()
                                    .bg(th.accent)
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xffffff))
                                    .hover(|h| h.bg(th.accent_hover))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.config.onboarding_completed = true;
                                        let _ = this.config.save();
                                        this.mode = ViewMode::Library;
                                        this.section = NavSection::Home;
                                        cx.notify();
                                    }))
                                    .child(tr(lang, "Entrar a KinoPlay", "Enter KinoPlay", "Entrer dans KinoPlay", "Entrar no KinoPlay"))
                                    .child(svg().path("icons/arrow-right.svg").size(px(14.0)).text_color(rgb(0xffffff))),
                            ),
                    ),
            )
    }

    fn onb_surface_btn(
        &self,
        style: &'static str,
        label: &str,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.config.bg_style == style;
        div()
            .id(SharedString::from(format!("onb-sf-{style}")))
            .cursor_pointer()
            .h(px(32.0))
            .px_2p5()
            .rounded_xl()
            .bg(if active { th.accent_soft } else { th.bg_card })
            .border_1()
            .border_color(if active { th.accent } else { th.border })
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(11.0))
            .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
            .text_color(if active { th.accent } else { th.text_primary })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.config.bg_style = style.to_string();
                window.set_background_appearance(bg_appearance_from_style(style));
                let _ = this.config.save();
                cx.notify();
            }))
            .child(label.to_string())
    }

    fn onb_accent_dot(
        &self,
        hex: u32,
        th: crate::theme::ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = (self.config.accent_color & 0xffffff) == (hex & 0xffffff);
        div()
            .id(SharedString::from(format!("onb-acc-{hex:x}")))
            .cursor_pointer()
            .size(px(26.0))
            .rounded_full()
            .bg(rgb(hex))
            .border_2()
            .border_color(if active { th.text_primary } else { th.border })
            .flex()
            .items_center()
            .justify_center()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.config.accent_color = hex;
                let _ = this.config.save();
                cx.notify();
            }))
            .when(active, |d| {
                d.child(svg().path("icons/check.svg").size(px(12.0)).text_color(rgb(0xffffff)))
            })
    }

    fn step_pill(
        &self,
        id: &'static str,
        num: &'static str,
        label: &str,
        active: bool,
        done: bool,
        th: crate::theme::ThemeColors,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .cursor_pointer()
            .px_3()
            .py_1()
            .rounded_full()
            .bg(if active { th.accent_soft } else { th.pill_bg })
            .border_1()
            .border_color(if active { th.accent_soft_border } else { th.border })
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .size(px(18.0))
                    .rounded_full()
                    .bg(if active {
                        th.accent
                    } else if done {
                        th.blue_ok
                    } else {
                        th.text_muted
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(10.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .child(num),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
                    .text_color(if active { th.accent } else { th.text_secondary })
                    .child(label.to_string()),
            )
    }

    fn lang_btn(&self, code: &'static str, label: &'static str, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.app_theme();
        let active = self.config.language.eq_ignore_ascii_case(code)
            || (code == "pt-BR" && self.config.language.eq_ignore_ascii_case("pt"));
        div()
            .id(SharedString::from(format!("lang-{code}")))
            .cursor_pointer()
            .h(px(34.0))
            .px_3()
            .rounded_xl()
            .bg(if active { th.accent_soft } else { th.bg_card })
            .border_1()
            .border_color(if active { th.accent } else { th.border })
            .flex()
            .items_center()
            .justify_between()
            .text_xs()
            .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
            .text_color(if active { th.accent } else { th.text_primary })
            .hover(|h| h.bg(if active { th.accent_soft } else { th.pill_bg }))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.config.language = code.to_string();
                this.config.default_sub_lang = code.to_string();
                let _ = this.config.save();
                cx.notify();
            }))
            .child(label)
            .when(active, |d| {
                d.child(svg().path("icons/check.svg").size(px(13.0)).text_color(th.accent))
            })
    }

    pub(crate) fn theme_card(
        &self,
        mode: &'static str,
        title: &str,
        desc: &str,
        swatch: gpui::Rgba,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let th = self.app_theme();
        let active = self.config.theme_mode == mode;
        div()
            .id(SharedString::from(format!("theme-{mode}")))
            .cursor_pointer()
            .p_2p5()
            .rounded_xl()
            .bg(if active { th.accent_soft } else { th.bg_card })
            .border_1()
            .border_color(if active { th.accent } else { th.border })
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .hover(|h| h.bg(if active { th.accent_soft } else { th.pill_bg }))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.config.theme_mode = mode.to_string();
                let _ = this.config.save();
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .child(
                        div()
                            .size(px(20.0))
                            .rounded_full()
                            .bg(swatch)
                            .border_1()
                            .border_color(th.border),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(th.text_primary)
                                    .child(title.to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(th.text_secondary)
                                    .child(desc.to_string()),
                            ),
                    ),
            )
            .when(active, |d| {
                d.child(svg().path("icons/check.svg").size(px(14.0)).text_color(th.accent))
            })
    }

    fn check_ok_row(
        &self,
        title: &str,
        sub: &str,
        badge: &str,
        th: crate::theme::ThemeColors,
    ) -> impl IntoElement {
        div()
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
                    .gap_3()
                    .min_w_0()
                    .child(
                        div()
                            .size(px(22.0))
                            .rounded_full()
                            .bg(rgba(0x2563EB18))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(svg().path("icons/check.svg").size(px(12.0)).text_color(th.blue_ok)),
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
                                    .child(title.to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(th.text_secondary)
                                    .child(sub.to_string()),
                            ),
                    ),
            )
            .child(
                div()
                    .text_size(px(11.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(th.blue_ok)
                    .child(badge.to_string()),
            )
    }

    fn check_action_row(
        &self,
        id: &'static str,
        title: &str,
        sub: &str,
        btn_label: &str,
        highlight_btn: bool,
        th: crate::theme::ThemeColors,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .cursor_pointer()
            .p_2p5()
            .rounded_xl()
            .bg(th.bg_card)
            .border_1()
            .border_color(th.border)
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .hover(|h| h.bg(th.pill_bg))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .min_w_0()
                    .child(
                        div()
                            .size(px(22.0))
                            .rounded_full()
                            .bg(th.accent_soft)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(svg().path("icons/info.svg").size(px(12.0)).text_color(th.accent)),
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
                                    .child(title.to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(th.text_secondary)
                                    .child(sub.to_string()),
                            ),
                    ),
            )
            .child(
                div()
                    .px_3()
                    .py_1()
                    .rounded_full()
                    .bg(if highlight_btn { th.accent_soft } else { th.pill_bg })
                    .text_size(px(11.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if highlight_btn { th.accent } else { th.text_primary })
                    .child(btn_label.to_string()),
            )
    }
}
