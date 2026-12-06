//! macOS で, 標準の `screencapture` を使って, ウィンドウを選んで撮るモジュール.
//!
//! `screencapture -i -w` は, OS が, ウィンドウを選ぶ画面 (カーソルがカメラの形になる) を出します.
//! 利用者が取り消す (Esc) と, ファイルを作りません. 初回は, 「画面収録」の許可が要ります.

use crate::capture::{screencapture_args, temp_path};
use std::path::PathBuf;
use std::process::Command;

/// `screencapture` を起動して, 利用者にウィンドウを選ばせて撮ります.
///
/// # Returns
///
/// 撮った画像 (一時ファイル) のパス. 取り消したときは, `None`. 起動できなければ, [`Err`].
pub async fn capture_window() -> Result<Option<PathBuf>, String> {
    let path = temp_path(&chrono::Local::now());
    let args = screencapture_args(&path);
    let status = tauri::async_runtime::spawn_blocking(move || {
        Command::new("screencapture").args(args).status()
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("Could not run screencapture: {e}"))?;
    if path.exists() {
        return Ok(Some(path));
    }
    // 取り消しと, 画面収録の許可がないときは, どちらもファイルができない.
    log::info!("screencapture が画像を作らなかった: {status}");
    Ok(None)
}
