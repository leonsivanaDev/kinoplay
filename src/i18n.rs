use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Language {
    // Preserve the existing Spanish/English interface as the fallback.
    Legacy,
    Korean,
}

static LANGUAGE: OnceLock<Language> = OnceLock::new();
static HOST_CONTROLLED: OnceLock<bool> = OnceLock::new();

fn resolve(preference: &str, korean_system: bool) -> Language {
    let normalized = preference.trim().to_ascii_lowercase().replace('_', "-");
    if normalized == "ko" || normalized.starts_with("ko-") {
        Language::Korean
    } else if normalized == "es" || normalized.starts_with("es-") {
        Language::Legacy
    } else if korean_system {
        Language::Korean
    } else {
        Language::Legacy
    }
}

fn resolve_launch(preference: &str, host_language: Option<&str>, korean_system: bool) -> Language {
    match host_language {
        Some(host)
            if !host.eq_ignore_ascii_case("system") && !host.eq_ignore_ascii_case("auto") =>
        {
            // An explicit non-Korean host locale must not revert to Korean just
            // because the OS is Korean. Unsupported languages keep the legacy UI.
            resolve(host, false)
        }
        Some(_) => resolve("system", korean_system),
        None => resolve(preference, korean_system),
    }
}

#[cfg(windows)]
fn korean_system() -> bool {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // The low ten bits of a Windows LANGID identify the primary language.
    // SAFETY: the function has no parameters and returns a LANGID.
    unsafe { GetUserDefaultUILanguage() & 0x03ff == 0x12 }
}

#[cfg(not(windows))]
fn korean_system() -> bool {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|locale| !locale.is_empty())
        .is_some_and(|locale| {
            locale
                .split(['_', '-', '.', '@'])
                .next()
                .is_some_and(|primary| primary.eq_ignore_ascii_case("ko"))
        })
}

/// Choose once before the app's UI and background initialization start.
pub fn initialize(preference: &str, host_language: Option<&str>) {
    let _ = HOST_CONTROLLED.set(host_language.is_some());
    let _ = LANGUAGE.set(resolve_launch(preference, host_language, korean_system()));
}

pub fn following_host() -> bool {
    HOST_CONTROLLED.get().copied().unwrap_or(false)
}

pub fn language() -> Language {
    LANGUAGE.get().copied().unwrap_or(Language::Legacy)
}

pub fn text(legacy: &'static str, korean: &'static str) -> &'static str {
    text_for(language(), legacy, korean)
}

fn text_for(language: Language, legacy: &'static str, korean: &'static str) -> &'static str {
    match language {
        Language::Legacy => legacy,
        Language::Korean => korean,
    }
}

/// Keep each branch a compile-time format string: interpolation is checked by Rust.
#[macro_export]
macro_rules! localized_format {
    ($legacy:literal, $korean:literal $(, $args:expr)* $(,)?) => {{
        $crate::localized_format!(@language $crate::i18n::language(), $legacy, $korean $(, $args)*)
    }};
    (@language $language:expr, $legacy:literal, $korean:literal $(, $args:expr)* $(,)?) => {{
        match $language {
            $crate::i18n::Language::Legacy => format!($legacy $(, $args)*),
            $crate::i18n::Language::Korean => format!($korean $(, $args)*),
        }
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_setting_overrides_system() {
        assert_eq!(resolve("ko", false), Language::Korean);
        assert_eq!(resolve("KO_kr", false), Language::Korean);
        assert_eq!(resolve("es", true), Language::Legacy);
    }

    #[test]
    fn explicit_host_language_wins_without_mutating_standalone_preference() {
        assert_eq!(
            resolve_launch("es", Some("ko-Hang-KR"), false),
            Language::Korean
        );
        assert_eq!(resolve_launch("ko", Some("en"), true), Language::Legacy);
        assert_eq!(
            resolve_launch("ko", Some("system"), false),
            Language::Legacy
        );
        assert_eq!(resolve_launch("es", Some("system"), true), Language::Korean);
        assert_eq!(resolve_launch("ko", None, false), Language::Korean);
    }

    #[test]
    fn follows_system_without_an_override() {
        assert_eq!(resolve("system", true), Language::Korean);
        assert_eq!(resolve("system", false), Language::Legacy);
        assert_eq!(resolve("unknown", false), Language::Legacy);
        assert_eq!(resolve("", false), Language::Legacy);
    }

    #[test]
    fn korean_text_and_interpolation() {
        assert_eq!(text_for(Language::Korean, "Inicio", "홈"), "홈");
        let path = "example.mp4";
        assert_eq!(
            localized_format!(@language Language::Korean, "No encontrado: {path}", "찾을 수 없음: {path}"),
            "찾을 수 없음: example.mp4"
        );
        assert_eq!(
            localized_format!(@language Language::Korean, "{} elementos", "{}개 항목", 2),
            "2개 항목"
        );
    }

    #[test]
    fn default_interface_is_unchanged_without_initialization() {
        assert_eq!(text("Inicio", "홈"), "Inicio");
        let path = "sample";
        assert_eq!(
            localized_format!("No encontrado: {path}", "찾을 수 없음: {path}"),
            "No encontrado: sample"
        );
        assert_eq!(
            localized_format!("{} elementos", "{}개 항목", 2),
            "2 elementos"
        );
    }
}
