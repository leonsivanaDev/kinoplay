# KinoPlay

Native, ultra-fast media player for Windows built with **Rust** and **GPUI**, featuring a translucent HyperGlass / Blurred interface, instant cached library loading, responsive media grid, and full-canvas playback.

## Features

- **Instant Startup**: Preloads cached media metadata (`library_cache.json`) on the first frame while rescanning folders in the background.
- **Translucent UI**: `Blurred` (default), `Transparent`, `Mica`, and customizable `Solid` color themes with adjustable glass opacity.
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
  - Registers `kinoplay.exe` in `HKCU\Software\Classes` (`Applications\kinoplay.exe`, `OpenWithList`, `SystemFileAssociations`, `RegisteredApplications`) for **Open With** support.

## Supported Formats

- **Video**: `mp4`, `mkv`, `webm`, `mov`, `avi`, `flv`, `wmv`, `ts`, `m4v`, `3gp`, `mpg`, `mpeg`, `vob`, `ogv`
- **Audio**: `mp3`, `wav`, `m4a`, `ogg`, `flac`, `aac`, `opus`, `wma`, `aiff`, `alac`

## Download & Installation

1. Download `kinoplay.exe` from [GitHub Releases (v0.1.0)](https://github.com/leonsivanaDev/kinoplay/releases/tag/v0.1.0).
2. Ensure `ffmpeg` and `ffprobe` are available in your system `PATH`.
3. Launch `kinoplay.exe` (no console window is opened in release builds).
4. See [GUIDE.md](GUIDE.md) for usage, shortcuts, and RustyFiles integration.

## Build from Source

```powershell
cargo build --release
```

## Support

If you enjoy KinoPlay, you can support development at [ko-fi.com/leonsivana](https://ko-fi.com/leonsivana).
