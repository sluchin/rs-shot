//! OS ごとの違い (ウィンドウを選んで撮る方法) を, 1 つの形にそろえるモジュール.
//!
//! 実際の画面とポータルなどが要るので, カバレッジの計測からは外している (`lib.rs` で `tarpaulin_include`).
//!
//! | OS | 選ぶ方法 |
//! | :--- | :--- |
//! | Linux | xdg-desktop-portal のスクリーンショットのポータル |
//! | macOS | 標準の `screencapture -i -w` |
//! | Windows | 画面のウィンドウをクリックして選ぶ (マウスのフック. 右クリックで取り消し) |

use crate::model::WindowInfo;
use std::path::{Path, PathBuf};

/// OS が出す画面でウィンドウを選ばせて撮り, 画像のパスを返します (Linux).
///
/// # Returns
///
/// 撮った画像のパス. 利用者が取り消したときは, `None`. 失敗したら, [`Err`].
#[cfg(target_os = "linux")]
pub async fn pick_native() -> Result<Option<PathBuf>, String> {
    let Some(uri) = crate::portal::request_window().await? else {
        return Ok(None);
    };
    crate::capture::uri_to_path(&uri).map(Some)
}

/// OS が出す画面でウィンドウを選ばせて撮り, 画像のパスを返します (macOS).
///
/// # Returns
///
/// 撮った画像のパス. 利用者が取り消したときは, `None`. 失敗したら, [`Err`].
#[cfg(target_os = "macos")]
pub async fn pick_native() -> Result<Option<PathBuf>, String> {
    crate::macos::capture_window().await
}

/// 画面のウィンドウをクリックさせて撮り, 画像のパスを返します (Windows).
///
/// 左クリックしたウィンドウを撮ります. クリックは, そのウィンドウへ渡しません. 右クリックで取り消します.
///
/// # Returns
///
/// 撮った画像のパス. 利用者が取り消したときは, `None`. 失敗したら, [`Err`].
#[cfg(windows)]
pub async fn pick_native() -> Result<Option<PathBuf>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let Some((x, y)) = crate::window_list::wait_click()? else {
            return Ok(None);
        };
        let dest = crate::capture::temp_path(&chrono::Local::now());
        crate::window_list::capture_at(x, y, &dest)?;
        Ok(Some(dest))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// 撮れるウィンドウの一覧を返します (Windows).
///
/// # Returns
///
/// ウィンドウの一覧. 失敗したら, [`Err`].
#[cfg(windows)]
pub fn list_windows() -> Result<Vec<WindowInfo>, String> {
    crate::window_list::list_windows()
}

/// 撮れるウィンドウの一覧は, この OS では使えません.
///
/// # Returns
///
/// 常に [`Err`].
#[cfg(not(windows))]
pub fn list_windows() -> Result<Vec<WindowInfo>, String> {
    Err("The window list is only available on Windows".to_string())
}

/// 指定したウィンドウを撮って, 画像を `dest` に書きます (Windows).
///
/// # Arguments
///
/// * `id` - ウィンドウの ID (`list_windows` が返したもの).
/// * `dest` - 画像 (PNG) を書くパス.
///
/// # Returns
///
/// 失敗したら, [`Err`].
#[cfg(windows)]
pub fn capture_by_id(id: u32, dest: &Path) -> Result<(), String> {
    crate::window_list::capture_window(id, dest)
}

/// 指定したウィンドウを撮ることは, この OS では使えません.
///
/// # Returns
///
/// 常に [`Err`].
#[cfg(not(windows))]
pub fn capture_by_id(_id: u32, _dest: &Path) -> Result<(), String> {
    Err("Capturing by the window ID is only available on Windows".to_string())
}
