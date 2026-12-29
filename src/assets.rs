use anyhow::Result;
use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

pub struct PlayerAssets;

impl AssetSource for PlayerAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let data: Option<&'static [u8]> = match path {
            "icons/play.svg" => Some(include_bytes!("../assets/play.svg")),
            "icons/pause.svg" => Some(include_bytes!("../assets/pause.svg")),
            "icons/volume.svg" => Some(include_bytes!("../assets/volume.svg")),
            "icons/mute.svg" => Some(include_bytes!("../assets/mute.svg")),
            "icons/fullscreen.svg" => Some(include_bytes!("../assets/fullscreen.svg")),
            "icons/folder.svg" => Some(include_bytes!("../assets/folder.svg")),
            "icons/playlist.svg" => Some(include_bytes!("../assets/playlist.svg")),
            "icons/repeat.svg" => Some(include_bytes!("../assets/repeat.svg")),
            "icons/prev.svg" => Some(include_bytes!("../assets/prev.svg")),
            "icons/next.svg" => Some(include_bytes!("../assets/next.svg")),
            "icons/camera.svg" => Some(include_bytes!("../assets/camera.svg")),
            "icons/home.svg" => Some(include_bytes!("../assets/home.svg")),
            "icons/music.svg" => Some(include_bytes!("../assets/music.svg")),
            "icons/video.svg" => Some(include_bytes!("../assets/video.svg")),
            "icons/search.svg" => Some(include_bytes!("../assets/search.svg")),
            "icons/chevron-down.svg" => Some(include_bytes!("../assets/chevron-down.svg")),
            "icons/chevron-up.svg" => Some(include_bytes!("../assets/chevron-up.svg")),
            "icons/chevron-left.svg" => Some(include_bytes!("../assets/chevron-left.svg")),
            "icons/arrow-right.svg" => Some(include_bytes!("../assets/arrow-right.svg")),
            "icons/info.svg" => Some(include_bytes!("../assets/info.svg")),
            "icons/settings.svg" => Some(include_bytes!("../assets/settings.svg")),
            "icons/minimize.svg" => Some(include_bytes!("../assets/minimize.svg")),
            "icons/maximize.svg" => Some(include_bytes!("../assets/maximize.svg")),
            "icons/restore.svg" => Some(include_bytes!("../assets/restore.svg")),
            "icons/close.svg" => Some(include_bytes!("../assets/close.svg")),
            "icons/filter.svg" => Some(include_bytes!("../assets/filter.svg")),
            "icons/sort.svg" => Some(include_bytes!("../assets/sort.svg")),
            "icons/grid.svg" => Some(include_bytes!("../assets/grid.svg")),
            "icons/refresh.svg" => Some(include_bytes!("../assets/refresh.svg")),
            "icons/trash.svg" => Some(include_bytes!("../assets/trash.svg")),
            "icons/plus.svg" => Some(include_bytes!("../assets/plus.svg")),
            "icons/sidebar.svg" => Some(include_bytes!("../assets/sidebar.svg")),
            "icons/support.svg" => Some(include_bytes!("../assets/support.svg")),
            "icons/heart.svg" => Some(include_bytes!("../assets/heart.svg")),
            "icons/heart-filled.svg" => Some(include_bytes!("../assets/heart-filled.svg")),
            "icons/bookmark.svg" => Some(include_bytes!("../assets/bookmark.svg")),
            "icons/share.svg" => Some(include_bytes!("../assets/share.svg")),
            "icons/shuffle.svg" => Some(include_bytes!("../assets/shuffle.svg")),
            "icons/rewind10.svg" => Some(include_bytes!("../assets/rewind10.svg")),
            "icons/forward10.svg" => Some(include_bytes!("../assets/forward10.svg")),
            "icons/subtitles.svg" => Some(include_bytes!("../assets/subtitles.svg")),
            "icons/cast.svg" => Some(include_bytes!("../assets/cast.svg")),
            "icons/check.svg" => Some(include_bytes!("../assets/check.svg")),
            "icons/globe.svg" => Some(include_bytes!("../assets/globe.svg")),
            "icons/palette.svg" => Some(include_bytes!("../assets/palette.svg")),
            "icons/film.svg" => Some(include_bytes!("../assets/film.svg")),
            "icons/app_icon.png" | "app_icon.png" => Some(include_bytes!("../assets/app_icon.png")),
            _ => None,
        };
        Ok(data.map(Cow::Borrowed))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let all = [
            "icons/play.svg",
            "icons/pause.svg",
            "icons/volume.svg",
            "icons/mute.svg",
            "icons/fullscreen.svg",
            "icons/folder.svg",
            "icons/playlist.svg",
            "icons/repeat.svg",
            "icons/prev.svg",
            "icons/next.svg",
            "icons/camera.svg",
            "icons/home.svg",
            "icons/music.svg",
            "icons/video.svg",
            "icons/search.svg",
            "icons/chevron-down.svg",
            "icons/chevron-up.svg",
            "icons/chevron-left.svg",
            "icons/arrow-right.svg",
            "icons/info.svg",
            "icons/settings.svg",
            "icons/minimize.svg",
            "icons/maximize.svg",
            "icons/restore.svg",
            "icons/close.svg",
            "icons/filter.svg",
            "icons/sort.svg",
            "icons/grid.svg",
            "icons/refresh.svg",
            "icons/trash.svg",
            "icons/plus.svg",
            "icons/sidebar.svg",
            "icons/support.svg",
            "icons/heart.svg",
            "icons/heart-filled.svg",
            "icons/bookmark.svg",
            "icons/share.svg",
            "icons/shuffle.svg",
            "icons/rewind10.svg",
            "icons/forward10.svg",
            "icons/subtitles.svg",
            "icons/cast.svg",
            "icons/check.svg",
            "icons/globe.svg",
            "icons/palette.svg",
            "icons/film.svg",
            "icons/app_icon.png",
        ];
        Ok(all
            .into_iter()
            .filter(|i| i.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}
