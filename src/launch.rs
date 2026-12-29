use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct LaunchArgs {
    pub initial_file: Option<PathBuf>,
    pub language: Option<String>,
    pub uninstall: bool,
}

impl LaunchArgs {
    /// RustyFiles supplies --theme and --lang before any file path. A direct
    /// launch has no flags, or a positional media path.
    pub fn parse(args: impl IntoIterator<Item = OsString>) -> Self {
        let mut result = Self::default();
        let mut args = args.into_iter().peekable();
        let mut positional_only = false;
        while let Some(arg) = args.next() {
            if positional_only {
                if result.initial_file.is_none() {
                    result.initial_file = Some(PathBuf::from(arg));
                }
                continue;
            }
            let flag = arg.to_str().unwrap_or_default();
            match flag {
                "--" => positional_only = true,
                "--uninstall" => result.uninstall = true,
                "--lang" | "--theme" => {
                    let value = args
                        .peek()
                        .and_then(|next| next.to_str())
                        .filter(|next| !next.starts_with("--"))
                        .map(str::to_owned);
                    if let Some(value) = value {
                        args.next();
                        if flag == "--lang" {
                            result.language = valid_language(&value);
                        }
                    }
                }
                _ if flag.starts_with("--lang=") => {
                    result.language = valid_language(&flag["--lang=".len()..]);
                }
                _ if flag.starts_with('-') => {} // Ignore unknown options.
                _ if result.initial_file.is_none() => {
                    result.initial_file = Some(PathBuf::from(arg));
                }
                _ => {}
            }
        }
        result
    }
}

fn valid_language(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()
        && value.len() <= 32
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')))
    .then(|| value.to_owned())
}

/// The host's look file contains the resolved language; the CLI may only
/// contain "system". Read only the host-provided file, and bound its size.
fn look_language(path: &Path) -> Option<String> {
    const MAX: u64 = 64 * 1024;
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(MAX + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() as u64 > MAX {
        return None;
    }
    let look: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    if look["version"].as_u64()? != 1 {
        return None;
    }
    valid_language(look["language"].as_str()?)
}

pub fn host_language(look: Option<&Path>, cli: Option<&str>) -> Option<String> {
    look.and_then(look_language)
        .or_else(|| cli.and_then(valid_language))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(values: &[&str]) -> LaunchArgs {
        LaunchArgs::parse(values.iter().map(|value| OsString::from(*value)))
    }

    #[test]
    fn store_launch_options_are_not_media_paths() {
        assert_eq!(
            parse(&["--theme", "dark", "--lang", "ko-KR"]),
            LaunchArgs {
                language: Some("ko-KR".into()),
                ..LaunchArgs::default()
            }
        );
        assert_eq!(
            parse(&["--theme", "system", "--lang=ko", "C:/sample/movie.mp4"]),
            LaunchArgs {
                language: Some("ko".into()),
                initial_file: Some(PathBuf::from("C:/sample/movie.mp4")),
                uninstall: false,
            }
        );
    }

    #[test]
    fn standalone_file_and_uninstall_are_preserved() {
        assert_eq!(
            parse(&["sample.mp4"]).initial_file,
            Some(PathBuf::from("sample.mp4"))
        );
        assert!(parse(&["--uninstall"]).uninstall);
        assert_eq!(
            parse(&["--", "--uninstall"]).initial_file,
            Some(PathBuf::from("--uninstall"))
        );
        assert!(!parse(&["--", "--uninstall"]).uninstall);
        assert_eq!(
            parse(&["--unknown", "sample.mp4"]).initial_file,
            Some(PathBuf::from("sample.mp4"))
        );
        assert_eq!(parse(&["--lang", "--theme", "dark"]).initial_file, None);
    }

    #[test]
    fn host_look_resolved_language_overrides_cli_and_invalid_look_falls_back() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let file = std::env::temp_dir().join(format!(
            "kinoplay-look-test-{}-{nonce}.json",
            std::process::id()
        ));
        let mut created = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&file)
            .unwrap();
        use std::io::Write;
        created
            .write_all(br#"{"version":1,"language":"ko-KR","theme":"dark"}"#)
            .unwrap();
        drop(created);
        assert_eq!(
            host_language(Some(&file), Some("system")),
            Some("ko-KR".into())
        );
        std::fs::write(&file, r#"{"version":2,"language":"ko"}"#).unwrap();
        assert_eq!(host_language(Some(&file), Some("es")), Some("es".into()));
        std::fs::write(&file, "{").unwrap();
        assert_eq!(host_language(Some(&file), Some("ko")), Some("ko".into()));
        assert_eq!(host_language(Some(&file), None), None);
        std::fs::write(&file, vec![b'x'; 65537]).unwrap();
        assert_eq!(host_language(Some(&file), Some("ko")), Some("ko".into()));
        std::fs::remove_file(file).unwrap();
    }
}
