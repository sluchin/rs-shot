//! rs-shot: ウィンドウを選んで, スクリーンショットを撮って保存するアプリ.
//!
//! Linux, macOS, Windows で動きます. ウィンドウを選ぶ方法は OS によって違います (`platform` モジュール).

pub mod capture;
/// フロントエンドと通信する IPC コマンドを提供するモジュール.
pub mod commands;
/// 設定ファイル (`config.json`) を読み書きするモジュール.
pub mod config;
#[cfg(any(windows, target_os = "macos"))]
mod focused;
/// 撮影のキー (ホットキー) の表記を解釈するモジュール.
pub mod hotkey;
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
/// Linux のセッション (X11 か Wayland か) の判定.
pub mod session;
#[cfg(not(tarpaulin_include))]
mod shortcut;
#[cfg(not(tarpaulin_include))]
mod tray;
#[cfg(windows)]
mod window_list;
#[cfg(target_os = "linux")]
mod x11;

use model::{CaptureMode, HotkeyInfo, StartupSettings, WindowInfo};
use std::future::Future;
use std::path::PathBuf;
use std::time::Duration;
#[cfg(not(tarpaulin_include))]
use tauri::Manager;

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
    // 常駐で, もともと隠れているときは, 撮ったあとも隠したままにする.
    let was_visible = window.is_visible().map_err(|e| e.to_string())?;
    if was_visible {
        window.hide().map_err(|e| e.to_string())?;
        tokio::time::sleep(HIDE_DELAY).await;
    }
    let output = task.await;
    if was_visible {
        window.show().map_err(|e| e.to_string())?;
    }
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

/// このアプリのウィンドウを隠して, OS が出す画面でウィンドウを選んで撮り, `Screenshots` に保存します (Linux と macOS).
///
/// # Arguments
///
/// * `window` - このアプリのウィンドウ.
///
/// # Returns
///
/// 保存したファイルのパス. 利用者が取り消したときは, `None`. 失敗したら, [`Err`] (表示用の文字列).
#[cfg(not(tarpaulin_include))]
async fn capture_native(window: &tauri::WebviewWindow) -> Result<Option<String>, String> {
    log::info!("撮影を開始");
    let picked = with_window_hidden(window, platform::pick_native()).await?;
    save_captured(picked.inspect_err(|e| log::error!("撮影に失敗: {e}"))?)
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
    capture_native(&window).await
}

/// 起動に関する設定 (ログイン時の自動起動, 起動時にウィンドウを隠すか) を返します.
///
/// # Arguments
///
/// * `app` - アプリ.
/// * `path` - 設定ファイルの場所.
///
/// # Returns
///
/// 自動起動は, OS に登録してあるか (登録を調べられないときは, `false`). 隠すかは, 設定ファイルの値.
#[cfg(not(tarpaulin_include))]
#[tauri::command]
#[specta::specta]
fn get_startup(
    app: tauri::AppHandle,
    path: tauri::State<'_, config::ConfigPath>,
) -> StartupSettings {
    use tauri_plugin_autostart::ManagerExt;
    let (config, _) = config::load_from(path.0.as_deref());
    StartupSettings {
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        start_hidden: config.start_hidden,
    }
}

/// 起動に関する設定を替えて, 保存します. 自動起動は, OS に登録 (または解除) します.
///
/// # Arguments
///
/// * `app` - アプリ.
/// * `path` - 設定ファイルの場所.
/// * `autostart` - ログイン時に, 自動で起動するか.
/// * `start_hidden` - 起動したとき, ウィンドウを隠すか.
///
/// # Returns
///
/// 失敗したら, [`Err`] (表示用の文字列).
#[cfg(not(tarpaulin_include))]
#[tauri::command]
#[specta::specta]
fn set_startup(
    app: tauri::AppHandle,
    path: tauri::State<'_, config::ConfigPath>,
    autostart: bool,
    start_hidden: bool,
) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;
    let launcher = app.autolaunch();
    let registered = if autostart {
        launcher.enable()
    } else {
        launcher.disable()
    };
    registered.map_err(|e| format!("Could not change the autostart: {e}"))?;
    config::update(path.0.as_deref(), |config| {
        config.autostart = autostart;
        config.start_hidden = start_hidden;
    })
    .map(|_| ())
    .inspect_err(|e| log::error!("起動の設定を保存できない: {e}"))
}

/// 撮影のキーの状態を返します.
///
/// # Arguments
///
/// * `state` - いまの撮影のキー.
///
/// # Returns
///
/// 撮影のキー. Linux では, キーはデスクトップが決める (`system_managed`).
#[cfg(not(tarpaulin_include))]
#[tauri::command]
#[specta::specta]
fn get_hotkey(state: tauri::State<'_, shortcut::HotkeyState>) -> HotkeyInfo {
    HotkeyInfo {
        hotkey: state.0.lock().map(|key| key.clone()).unwrap_or_default(),
        system_managed: shortcut::system_managed(),
    }
}

/// 撮影のキーを替えて, 設定ファイルに保存します (Windows, macOS, Linux の X11).
///
/// # Arguments
///
/// * `app` - アプリ.
/// * `state` - いまの撮影のキー.
/// * `path` - 設定ファイルの場所.
/// * `hotkey` - 新しいキー (`Ctrl+Alt+S` の形).
///
/// # Returns
///
/// 登録した, 正規の表記. 解釈できない, 登録できない, 保存できない, またはこの OS では使えないときは, [`Err`] (表示用の文字列).
#[cfg(not(tarpaulin_include))]
#[tauri::command]
#[specta::specta]
fn set_hotkey(
    app: tauri::AppHandle,
    state: tauri::State<'_, shortcut::HotkeyState>,
    path: tauri::State<'_, config::ConfigPath>,
    hotkey: String,
) -> Result<String, String> {
    set_hotkey_impl(&app, &state, &path, &hotkey)
        .inspect_err(|e| log::error!("撮影のキーを替えられない: {e}"))
}

/// 撮影のキーを替えます. デスクトップがキーを決める環境 (Linux の Wayland) では, 替えられません.
///
/// # Arguments
///
/// * `app` - アプリ.
/// * `state` - いまの撮影のキー.
/// * `path` - 設定ファイルの場所.
/// * `hotkey` - 新しいキー.
///
/// # Returns
///
/// 登録した, 正規の表記. 失敗したら, [`Err`].
#[cfg(not(tarpaulin_include))]
fn set_hotkey_impl(
    app: &tauri::AppHandle,
    state: &shortcut::HotkeyState,
    path: &config::ConfigPath,
    hotkey: &str,
) -> Result<String, String> {
    if shortcut::system_managed() {
        return Err(
            "The shortcut is managed by the desktop. Change it in the system settings.".to_string(),
        );
    }
    let new = hotkey::Hotkey::parse(hotkey)?;
    let mut current = state.0.lock().map_err(|e| e.to_string())?;
    let old = hotkey::Hotkey::parse(&current)?;
    shortcut::replace(app, &old, &new)?;
    let canonical = new.to_string();
    let saved = config::update(path.0.as_deref(), |config| {
        config.hotkey = canonical.clone()
    });
    if let Err(e) = saved {
        // 保存できないと, 次の起動で, もとのキーに戻る. 登録も, もとに戻す.
        shortcut::replace(app, &new, &old)?;
        return Err(e);
    }
    log::info!("撮影のキーを替えた: {canonical}");
    *current = canonical.clone();
    Ok(canonical)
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
            get_hotkey,
            get_startup,
            set_startup,
            set_hotkey,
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
        // 常駐: 2 つ目の起動は, 動いているほうのウィンドウを出して, 終わる.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_main(app);
        }))
        // ログイン時の自動起動.
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        // 常駐: ウィンドウを閉じても終了せず, トレイに残る (トレイアイコンがあるとき).
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if tray::keeps_running() {
                    api.prevent_close();
                    if let Err(e) = window.hide() {
                        log::warn!("ウィンドウを隠せない: {e}");
                    }
                }
            }
        })
        .setup(|app| {
            let path = config::ConfigPath::default_location();
            let (config, error) = config::load_from(path.0.as_deref());
            if let Some(error) = error {
                log::warn!("設定を読めない. 既定を使う: {error}");
            }
            let hotkey = shortcut::hotkey_from(&config);
            app.manage(path);
            app.manage(shortcut::HotkeyState(std::sync::Mutex::new(
                hotkey.to_string(),
            )));
            tray::setup(app);
            // ウィンドウは, 隠した状態で作ってある (tauri.conf.json). 隠して始める設定で, トレイがあるときだけ, 隠したままにする.
            if !(config.start_hidden && tray::keeps_running()) {
                tray::show_main(app.handle());
            }
            shortcut::start(app.handle(), &hotkey);
            Ok(())
        })
        .invoke_handler(specta_builder().invoke_handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(all(test, not(tarpaulin_include)))]
#[path = "../tests/unit/test_lib.rs"]
mod tests;
