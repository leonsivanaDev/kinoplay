# KinoPlay User & Integration Guide

## 1. Prerequisites
Ensure **`ffmpeg`** and **`ffprobe`** are installed and available in your system `PATH` (for example via `winget install Gyan.FFmpeg`).

## 2. Library & Folders
KinoPlay scans your user `Music`, `Videos`, and `Downloads` folders automatically, plus any custom folders added in **Configuracion -> Carpetas de biblioteca -> + Agregar carpeta**.
All configuration and cache files live cleanly in `%APPDATA%\KinoPlay` and `%LOCALAPPDATA%\KinoPlay`.

## 3. Appearance
In **Configuracion -> Apariencia y Cristal**, you can switch between:
- **Blurred** (default translucent glass)
- **Transparent**
- **Mica**
- **Solido** (choose from 7 sober presets or enter any `#RRGGBB` hex color)

## Interface language
KinoPlay follows the system UI language by default: Korean systems use the Korean interface, while other systems retain the existing interface. Open **Configuracion (Settings) -> Idioma (Language)** to choose **Sistema (System)**, **Español**, or **한국어**. Restart KinoPlay to apply the choice. The language is saved as `"language": "system"`, `"es"`, or `"ko"` in the existing `config.json`. Existing configuration files without this field continue to work. When launched by RustyFiles, KinoPlay follows the host's resolved language from its supplied look file, with the host command-line language as fallback; the standalone preference is retained for direct launches. Reopen KinoPlay after changing the host language.

## 4. Keyboard Shortcuts (Player)
- `Space`: Play / Pause
- `Left` / `Right`: Seek `-5s` / `+5s`
- `Up` / `Down`: Volume `+10%` / `-10%`
- `M`: Mute / Unmute
- `F`: Toggle Fullscreen
- `O`: Open file dialog
- `Esc`: Close Properties or return to Library

## 5. RustyFiles & Windows "Open With" Integration
1. Open **Configuracion -> Integracion con Windows / RustyFiles y Cache**.
2. Click **Asociar con RustyFiles / Windows**.
3. Right-click any video or audio file in **RustyFiles** or Windows Explorer and select **Open with -> KinoPlay**.
4. To cleanly remove all Windows registry entries created by KinoPlay:
   ```powershell
   kinoplay.exe --uninstall
   ```
