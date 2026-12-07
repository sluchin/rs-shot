//! Windows でウィンドウの一覧を取り, 選んだウィンドウを撮るモジュール (`xcap`).
//!
//! Windows には, ウィンドウを選ぶ標準の画面が無いので, アプリが一覧を出します.

use crate::model::WindowInfo;
use base64::Engine;
use std::path::Path;

/// サムネイルの幅の上限 (px).
const THUMBNAIL_WIDTH: u32 = 240;
/// サムネイルの高さの上限 (px).
const THUMBNAIL_HEIGHT: u32 = 160;

/// 撮れるウィンドウの一覧を返します.
///
/// 最小化したウィンドウ, タイトルのないウィンドウ, このアプリのウィンドウは, 含めません.
///
/// # Returns
///
/// ウィンドウの一覧. 失敗したら, [`Err`].
pub fn list_windows() -> Result<Vec<WindowInfo>, String> {
    let own_pid = std::process::id();
    let windows = xcap::Window::all().map_err(|e| e.to_string())?;
    Ok(windows
        .iter()
        .filter_map(|window| {
            // 項目を取れないウィンドウ (閉じかけなど) は, 飛ばす.
            let (id, title, app_name) = (
                window.id().ok()?,
                window.title().ok()?,
                window.app_name().ok()?,
            );
            let own = window.pid().ok() == Some(own_pid);
            let minimized = window.is_minimized().unwrap_or(true);
            (!own && !minimized && !title.trim().is_empty()).then(|| WindowInfo {
                id,
                title,
                app_name,
                thumbnail: thumbnail(window),
            })
        })
        .collect())
}

/// 指定したウィンドウを撮って, PNG で `dest` に書きます.
///
/// # Arguments
///
/// * `id` - ウィンドウの ID.
/// * `dest` - 画像を書くパス.
///
/// # Returns
///
/// 失敗したら, [`Err`] (ウィンドウが無い, 撮れない, 書けない).
pub fn capture_window(id: u32, dest: &Path) -> Result<(), String> {
    let windows = xcap::Window::all().map_err(|e| e.to_string())?;
    let window = windows
        .iter()
        .find(|window| window.id().ok() == Some(id))
        .ok_or_else(|| format!("The window {id} was not found"))?;
    let image = window.capture_image().map_err(|e| e.to_string())?;
    image
        .save(dest)
        .map_err(|e| format!("Could not write {}: {e}", dest.display()))
}

/// ウィンドウの縮小した画像を, PNG の data URL にします.
///
/// # Arguments
///
/// * `window` - 撮るウィンドウ.
///
/// # Returns
///
/// data URL. 撮れない, 変換できないときは, `None` (一覧には, 画像なしで出す).
fn thumbnail(window: &xcap::Window) -> Option<String> {
    let image = window.capture_image().ok()?;
    // 縦横の比を保って, 枠に収める (拡大はしない).
    let scale = (f64::from(THUMBNAIL_WIDTH) / f64::from(image.width().max(1)))
        .min(f64::from(THUMBNAIL_HEIGHT) / f64::from(image.height().max(1)))
        .min(1.0);
    let width = (f64::from(image.width()) * scale).round().max(1.0) as u32;
    let height = (f64::from(image.height()) * scale).round().max(1.0) as u32;
    let small = image::imageops::thumbnail(&image, width, height);
    let mut png = std::io::Cursor::new(Vec::new());
    small.write_to(&mut png, image::ImageFormat::Png).ok()?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(png.into_inner());
    Some(format!("data:image/png;base64,{encoded}"))
}
