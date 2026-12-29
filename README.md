# KinoPlay

Native, ultra-fast media player for Windows built with **Rust** and **GPUI**, featuring a completely redesigned editorial & glass UI (`Blur`, `Transparent`, `Solid`), multiple visual themes (`Editorial Ivory`, `Dark Room`, `Automatic` + custom accent/background colors), instant cached library loading, 4-column responsive media grid, navigable folder explorer, mixed playlists with an Up Next drawer, circular disc music player, and a Ko-fi support dialog.

![KinoPlay Home](docs/screenshots/demo_02_home.png)
![KinoPlay Video Player](docs/screenshots/demo_09_video_player.png)

## Requirements

- **FFmpeg (`ffmpeg` and `ffprobe`)**: KinoPlay spawns `ffmpeg` and `ffprobe` from your system `PATH` for media probing, decoding, audio extraction, and thumbnail generation. Make sure both binaries are installed and available in `PATH` (for example via `winget install Gyan.FFmpeg`).

## Features

- **Instant Startup**: Preloads cached media metadata (`%LOCALAPPDATA%\KinoPlay\library_cache.json`) on the first frame while rescanning your library folders in the background.
- **Translucent UI**: `Blurred` (default), `Transparent`, `Mica`, and customizable `Solid` color themes (with 7 presets + custom `#RRGGBB` hex input and adjustable glass opacity).
- **Responsive Media Grid**: Automatically adapts columns and uniform card sizes (`S`, `M`, `L`) to the window width with zero dead space.
- **Smart Grouping & Sorting**:
  - **Date (`Fecha ↓` / `Fecha ↑`)**: `Hoy`, `Ayer`, `Esta semana`, `Este mes`, `YYYY-MM`.
  - **Name (`Nombre`)**: `0 - 9`, `A - F`, `G - M`, `N - S`, `T - Z`, `Otros`.
  - **Size (`Tamaño`)**: `> 100 MB`, `20 - 100 MB`, `5 - 20 MB`, `< 5 MB`.
- **Full-Canvas Player & Docked Mini-Player**:
  - Auto-hiding floating top/bottom controls (`2.5s` idle timeout).
  - Docked Mini-Player in Library mode when collapsing with `v` (resizes cleanly without overlapping the grid or sidebar).
  - Interactive Queue (`Cola`) and media properties (`i`).
- **RustyFiles & Windows Integration**:
  - Follows RustyFiles live `look.json` (`RUSTYFILES_LOOK`) as well as `--theme` and `--lang` launch flags by default (overridable in Settings).
  - Registers `kinoplay.exe` in `HKCU\Software\Classes` (`KinoPlay.Media`, `Applications\kinoplay.exe`, `OpenWithList`, `OpenWithProgids`, `RegisteredApplications`) for **Open With** support.
  - Cleanly removes all registry entries when invoked with `kinoplay.exe --uninstall`.
- **Privacy & Storage**:
  - Settings, library cache, and thumbnail cache are stored locally in `%APPDATA%\KinoPlay` and `%LOCALAPPDATA%\KinoPlay`. No telemetry, no network calls, and no background tracking.

## Supported Formats

- **Video**: `mp4`, `mkv`, `webm`, `mov`, `avi`, `flv`, `wmv`, `ts`, `m4v`, `3gp`, `mpg`, `mpeg`, `vob`, `ogv`
- **Audio**: `mp3`, `wav`, `m4a`, `ogg`, `flac`, `aac`, `opus`, `wma`, `aiff`, `alac`

## Download & Installation

1. Ensure `ffmpeg` and `ffprobe` are installed in your `PATH`.
2. Download `kinoplay-0.3.0-x64.zip` from [GitHub Releases](https://github.com/leonsivanaDev/kinoplay/releases) (built automatically via GitHub Actions).
3. Extract and launch `kinoplay.exe` (no console window is opened in release builds).
4. See [GUIDE.md](GUIDE.md) for usage, shortcuts, and RustyFiles integration.

## Uninstall

To remove Windows "Open With" registry entries added by KinoPlay:

```powershell
kinoplay.exe --uninstall
```

## Build from Source

```powershell
cargo build --release
```

## Support

If you enjoy KinoPlay, you can support development at [ko-fi.com/leonsivana](https://ko-fi.com/leonsivana).
