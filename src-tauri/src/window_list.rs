//! Windows でウィンドウの一覧を取り, 選んだウィンドウを撮るモジュール (`xcap`).
//!
//! Windows には, ウィンドウを選ぶ標準の画面が無いので, アプリが一覧を出します.

use crate::model::WindowInfo;
use std::path::Path;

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
            (!own && !minimized && !title.trim().is_empty()).then_some(WindowInfo {
                id,
                title,
                app_name,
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
