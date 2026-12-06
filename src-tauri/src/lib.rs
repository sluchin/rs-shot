//! rs-shot: ウィンドウを選んで, スクリーンショットを撮って保存するアプリ.
//!
//! Linux, macOS, Windows で動きます. ウィンドウを選ぶ方法は OS によって違います (`platform` モジュール).

pub mod capture;
/// フロントエンドと通信する IPC コマンドを提供するモジュール.
pub mod commands;
/// 標準エラー出力とログファイルへのログ出力を設定するモジュール.
pub mod logging;
#[cfg(target_os = "macos")]
mod macos;
/// フロントエンドと受け渡す型.
pub mod model;
#[cfg(not(tarpaulin_include))]
mod platform;
#[cfg(target_os = "linux")]
mod portal;
#[cfg(windows)]
mod window_list;

use model::{CaptureMode, WindowInfo};
use std::future::Future;
use std::path::PathBuf;
use std::time::Duration;

/// 撮る前に, このアプリのウィンドウを隠してから待つ時間 (画面から消えるのを待つ).
#[cfg(not(tarpaulin_include))]
const HIDE_DELAY: Duration = Duration::from_millis(300);

/// このアプリのウィンドウを隠して, `task` を実行し, ウィンドウを戻します.
///
/// 撮る間は, このアプリのウィンドウを隠します (選ぶ画面や, 撮る画像の邪魔にならないように).
///
/// # Arguments
///
/// * `window` - このアプリのウィンドウ.
/// * `task` - ウィンドウを隠している間に実行する処理.
///
/// # Returns
///
/// `task` の結果. ウィンドウを隠せない, または戻せなかったときは, [`Err`] (表示用の文字列).
#[cfg(not(tarpaulin_include))]
async fn with_window_hidden<T>(
    window: &tauri::WebviewWindow,
    task: impl Future<Output = T>,
) -> Result<T, String> {
    window.hide().map_err(|e| e.to_string())?;
    tokio::time::sleep(HIDE_DELAY).await;
    let output = task.await;
    window.show().map_err(|e| e.to_string())?;
    Ok(output)
}

/// 撮った画像 (一時ファイルなど) を, ピクチャの `Screenshots` へ移します.
///
/// # Arguments
///
/// * `source` - 撮った画像のパス. 利用者が取り消したときは, `None`.
///
/// # Returns
///
/// 保存したファイルのパス. 取り消したときは, `None`. 失敗したら, [`Err`] (表示用の文字列).
#[cfg(not(tarpaulin_include))]
fn save_captured(source: Option<PathBuf>) -> Result<Option<String>, String> {
    let Some(source) = source else {
        log::info!("撮影を取り消した");
        return Ok(None);
    };
    let dir = capture::save_dir(dirs::picture_dir(), dirs::home_dir())?;
    let name = capture::file_name(&chrono::Local::now());
    let saved = capture::store(&source, &dir, &name)?;
    log::info!("撮影を保存: {}", saved.display());
    Ok(Some(saved.display().to_string()))
}

/// ウィンドウを選ぶ方法を返します (OS によって違います).
///
/// # Returns
///
/// OS が選ぶ画面を出すなら [`CaptureMode::Native`]. アプリが一覧を出すなら [`CaptureMode::List`].
#[cfg(not(tarpaulin_include))]
#[tauri::command]
#[specta::specta]
fn capture_mode() -> CaptureMode {
    CaptureMode::current()
}

/// OS が出す画面でウィンドウを選んで撮り, ピクチャの `Screenshots` に保存します (Linux と macOS).
///
/// # Arguments
///
/// * `window` - このアプリのウィンドウ.
///
/// # Returns
///
/// 保存したファイルのパス. 利用者が取り消したときは, `None`. 失敗したら, [`Err`] (表示用の文字列).
#[cfg(not(tarpaulin_include))]
#[tauri::command]
#[specta::specta]
async fn capture_window(window: tauri::WebviewWindow) -> Result<Option<String>, String> {
    log::info!("撮影を開始");
    let picked = with_window_hidden(&window, platform::pick_native()).await?;
    save_captured(picked.inspect_err(|e| log::error!("撮影に失敗: {e}"))?)
}

/// 撮れるウィンドウの一覧を返します (Windows).
///
/// # Returns
///
/// ウィンドウの一覧. この OS では使えないとき, または失敗したときは, [`Err`] (表示用の文字列).
#[cfg(not(tarpaulin_include))]
#[tauri::command]
#[specta::specta]
async fn list_windows() -> Result<Vec<WindowInfo>, String> {
    tauri::async_runtime::spawn_blocking(platform::list_windows)
        .await
        .map_err(|e| e.to_string())?
        .inspect_err(|e| log::error!("ウィンドウの一覧を取れない: {e}"))
}

/// 指定したウィンドウを撮り, ピクチャの `Screenshots` に保存します (Windows).
///
/// # Arguments
///
/// * `window` - このアプリのウィンドウ.
/// * `id` - 撮るウィンドウの ID (`list_windows` が返したもの).
///
/// # Returns
///
/// 保存したファイルのパス. この OS では使えないとき, または失敗したときは, [`Err`] (表示用の文字列).
#[cfg(not(tarpaulin_include))]
#[tauri::command]
#[specta::specta]
async fn capture_window_by_id(window: tauri::WebviewWindow, id: u32) -> Result<String, String> {
    log::info!("撮影を開始: ウィンドウ {id}");
    let dest = capture::temp_path(&chrono::Local::now());
    let target = dest.clone();
    let captured = with_window_hidden(&window, async move {
        tauri::async_runtime::spawn_blocking(move || platform::capture_by_id(id, &target))
            .await
            .map_err(|e| e.to_string())?
    })
    .await?;
    captured.inspect_err(|e| log::error!("撮影に失敗: {e}"))?;
    save_captured(Some(dest))?.ok_or_else(|| "Nothing was saved".to_string())
}

/// フロントエンドと通信する IPC コマンドの Specta ビルダーを構築します.
///
/// フロントエンドの型 (`src/bindings.ts`) は, このビルダーから作ります (`npm run bindings:generate`).
///
/// # Returns
///
/// 登録済みの全 IPC コマンドを含む [`tauri_specta::Builder`].
// コマンドは, 実際の画面とポータルが要るので, カバレッジの計測では除いている (ビルダーも同じ).
#[cfg(not(tarpaulin_include))]
pub fn specta_builder() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::<tauri::Wry>::new()
        // 失敗したコマンドは, エラー (文字列) で Promise を reject する
        .error_handling(tauri_specta::ErrorHandlingMode::Throw)
        .commands(tauri_specta::collect_commands![
            capture_mode,
            capture_window,
            list_windows,
            capture_window_by_id,
            commands::frontend_log::log_frontend_message,
        ])
}

/// アプリを起動します.
///
/// ログは標準エラー出力とログファイルへ出します (`logging` モジュール). レベルは環境変数 `RUST_LOG` で変更できます.
///
/// # Panics
///
/// Tauri の起動に失敗したとき.
#[cfg(not(tarpaulin_include))]
pub fn run() {
    logging::init_logging();
    tauri::Builder::default()
        .invoke_handler(specta_builder().invoke_handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(all(test, not(tarpaulin_include)))]
#[path = "../tests/unit/test_lib.rs"]
mod tests;
