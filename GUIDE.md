# KinoPlay User & Integration Guide

## 1. Library & Folders
KinoPlay automatically scans your user `Music`, `Videos`, and `Downloads` folders, plus any custom folders added in **Configuracion -> Carpetas de biblioteca -> + Agregar carpeta**.

## 2. Appearance
In **Configuracion -> Apariencia y Cristal**, you can switch between:
- **Blurred** (default translucent glass)
- **Transparent**
- **Mica**
- **Solido** (choose from 7 sober presets or enter any `#RRGGBB` hex color)

## 3. Keyboard Shortcuts (Player)
- `Space`: Play / Pause
- `Left` / `Right`: Seek `-5s` / `+5s`
- `Up` / `Down`: Volume `+10%` / `-10%`
- `M`: Mute / Unmute
- `F`: Toggle Fullscreen
- `O`: Open file dialog
- `Esc`: Close Properties or return to Library

## 4. RustyFiles & Windows "Open With" Integration
1. Open **Configuracion -> Integracion con Windows / RustyFiles y Cache**.
2. Click **Asociar con RustyFiles / Windows**.
3. Right-click any video or audio file in **RustyFiles** or Windows Explorer and select **Open with -> KinoPlay** (or set it as default).
4. You can also launch KinoPlay directly from CLI:
   ```powershell
   kinoplay.exe "C:\path\to\video.mp4"
   ```
