use gpui::{rgb, rgba, Rgba};

#[derive(Clone, Copy)]
pub struct ThemeColors {
    pub is_dark: bool,
    pub bg_app: Rgba,
    pub bg_sidebar: Rgba,
    pub bg_card: Rgba,
    pub bg_card_subtle: Rgba,
    pub border: Rgba,
    pub accent: Rgba,
    pub accent_hover: Rgba,
    pub accent_soft: Rgba,
    pub accent_soft_border: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_muted: Rgba,
    pub blue_ok: Rgba,
    pub pill_bg: Rgba,
    pub overlay_glass: Rgba,
    pub music_bg: Rgba,
    pub win_hover: Rgba,
}

fn darken_hex(hex: u32, amount: u8) -> Rgba {
    let r = ((hex >> 16) & 0xff) as u8;
    let g = ((hex >> 8) & 0xff) as u8;
    let b = (hex & 0xff) as u8;
    let nr = r.saturating_sub(amount) as u32;
    let ng = g.saturating_sub(amount) as u32;
    let nb = b.saturating_sub(amount) as u32;
    rgb((nr << 16) | (ng << 8) | nb)
}

fn shift_hex(hex: u32, delta: i16) -> u32 {
    let r = (((hex >> 16) & 0xff) as i16 + delta).clamp(0, 255) as u32;
    let g = (((hex >> 8) & 0xff) as i16 + delta).clamp(0, 255) as u32;
    let b = ((hex & 0xff) as i16 + delta).clamp(0, 255) as u32;
    (r << 16) | (g << 8) | b
}

fn with_alpha(hex: u32, alpha: u8) -> Rgba {
    rgba(((hex & 0xffffff) << 8) | (alpha as u32))
}

pub fn resolve_theme_custom(
    mode: &str,
    accent_hex: u32,
    bg_hex: u32,
    bg_style: &str,
    glass_opacity: u8,
) -> ThemeColors {
    let is_dark = match mode {
        "dark" => true,
        "system" => detect_system_dark(),
        _ => false,
    };
    let acc = if accent_hex == 0 {
        0x8B2B0E
    } else {
        accent_hex & 0xffffff
    };

    let (app_alpha, card_alpha, subtle_alpha): (u8, u8, u8) = match bg_style {
        "transparent" => {
            let a = ((glass_opacity as u32 * 150) / 100 + 85).clamp(110, 230) as u8;
            let c = ((glass_opacity as u32 * 140) / 100 + 110).clamp(135, 245) as u8;
            (a, c, a.saturating_add(16))
        }
        "blurred" => {
            let a = ((glass_opacity as u32 * 110) / 100 + 135).clamp(155, 245) as u8;
            let c = ((glass_opacity as u32 * 95) / 100 + 155).clamp(175, 250) as u8;
            (a, c, a.saturating_add(14))
        }
        _ => (0xff, 0xff, 0xff),
    };

    if is_dark {
        let base = if bg_hex == 0 { 0x141210 } else { bg_hex & 0xffffff };
        let sidebar = shift_hex(base, 6);
        let card = shift_hex(base, 14);
        let subtle = shift_hex(base, 22);
        ThemeColors {
            is_dark: true,
            bg_app: with_alpha(base, app_alpha),
            bg_sidebar: with_alpha(sidebar, app_alpha.saturating_add(12)),
            bg_card: with_alpha(card, card_alpha),
            bg_card_subtle: with_alpha(subtle, subtle_alpha),
            border: rgba(0xffffff1a),
            accent: rgb(acc),
            accent_hover: darken_hex(acc, 20),
            accent_soft: with_alpha(acc, 0x32),
            accent_soft_border: with_alpha(acc, 0x80),
            text_primary: rgb(0xFAF8F5),
            text_secondary: rgb(0xD6CFC7),
            text_muted: rgb(0xA69D93),
            blue_ok: rgb(0x60A5FA),
            pill_bg: with_alpha(subtle, card_alpha),
            overlay_glass: with_alpha(card, card_alpha.max(220)),
            music_bg: with_alpha(base, app_alpha),
            win_hover: rgba(0xffffff1a),
        }
    } else {
        let base = if bg_hex == 0 { 0xFBF8F3 } else { bg_hex & 0xffffff };
        let sidebar = shift_hex(base, -7);
        let card = if bg_hex == 0 { 0xFFFFFF } else { shift_hex(base, 6) };
        let subtle = shift_hex(base, -6);
        ThemeColors {
            is_dark: false,
            bg_app: with_alpha(base, app_alpha),
            bg_sidebar: with_alpha(sidebar, app_alpha.saturating_add(10)),
            bg_card: with_alpha(card, card_alpha),
            bg_card_subtle: with_alpha(subtle, subtle_alpha),
            border: rgba(0x1C191718),
            accent: rgb(acc),
            accent_hover: darken_hex(acc, 24),
            accent_soft: with_alpha(acc, 0x20),
            accent_soft_border: with_alpha(acc, 0x58),
            text_primary: rgb(0x141210),
            text_secondary: rgb(0x4A4038),
            text_muted: rgb(0x786C62),
            blue_ok: rgb(0x2563EB),
            pill_bg: with_alpha(subtle, card_alpha),
            overlay_glass: with_alpha(card, card_alpha.max(228)),
            music_bg: with_alpha(base, app_alpha),
            win_hover: rgba(0x1C191712),
        }
    }
}

fn detect_system_dark() -> bool {
    use std::sync::OnceLock;
    static CACHED_DARK: OnceLock<bool> = OnceLock::new();
    *CACHED_DARK.get_or_init(|| {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            use std::process::{Command, Stdio};
            let mut cmd = Command::new("reg");
            cmd.args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "/v",
                "AppsUseLightTheme",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(0x08000000);
            if let Ok(out) = cmd.output() {
                let s = String::from_utf8_lossy(&out.stdout);
                if s.contains("0x0") {
                    return true;
                }
                if s.contains("0x1") {
                    return false;
                }
            }
        }
        false
    })
}

pub fn tr<'a>(lang: &str, es: &'a str, en: &'a str, fr: &'a str, pt: &'a str) -> &'a str {
    let lower = lang.trim().to_ascii_lowercase();
    let base = lower.split(['-', '_']).next().unwrap_or("es");
    match base {
        "en" => en,
        "fr" => fr,
        "pt" => pt,
        _ => es,
    }
}
