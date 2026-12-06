//! 操作中 (フォーカスのある) ウィンドウを撮るモジュール (Windows と macOS. `xcap`).
//!
//! 撮影のキーを押したときに使います. Linux (Wayland) では, アプリが操作中のウィンドウを知れないので使えません.

use std::path::Path;

/// 操作中のウィンドウを撮って, PNG で `dest` に書きます.
///
/// # Arguments
///
/// * `dest` - 画像を書くパス.
///
/// # Returns
///
/// 失敗したら, [`Err`] (操作中のウィンドウが無い, 撮れない, 書けない).
pub fn capture_focused(dest: &Path) -> Result<(), String> {
    let windows = xcap::Window::all().map_err(|e| e.to_string())?;
    let window = windows
        .iter()
        .find(|window| window.is_focused().unwrap_or(false))
        .ok_or_else(|| "There is no focused window".to_string())?;
    let image = window.capture_image().map_err(|e| e.to_string())?;
    image
        .save(dest)
        .map_err(|e| format!("Could not write {}: {e}", dest.display()))
}
