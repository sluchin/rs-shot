//! 撮影のキー (ホットキー) を受けて, 操作中のウィンドウを撮るモジュール.
//!
//! | OS | キーを受ける方法 | 撮るウィンドウ |
//! | :--- | :--- | :--- |
//! | Windows, macOS | `tauri-plugin-global-shortcut` | `xcap` で撮る, 操作中のウィンドウ |
//! | Linux (X11) | `tauri-plugin-global-shortcut` | `x11rb` で撮る, 操作中のウィンドウ |
//! | Linux (Wayland. GNOME 48 以降) | GlobalShortcuts のポータル | ポータルの選ぶ画面 |
//!
//! Wayland では, アプリが操作中のウィンドウを知れないので, キーを押すと, 選ぶ画面を出します.
//! 実際の画面と OS の機能が要るので, カバレッジの計測からは外している (`lib.rs` で `tarpaulin_include`).

use crate::config::{Config, DEFAULT_HOTKEY};
use crate::hotkey::Hotkey;
use crate::model::CaptureResult;
use std::sync::Mutex;
#[cfg(target_os = "linux")]
use tauri::Manager;
use tauri::{AppHandle, Emitter};

/// 撮った結果を, フロントエンドへ知らせるイベントの名前.
pub const RESULT_EVENT: &str = "capture-result";

/// いまの撮影のキー (アプリの管理状態).
///
/// Windows と macOS は, 登録したキーの正規の表記. Linux は, デスクトップが決めたキーの説明
/// (登録できるまでは, 希望したキーの表記).
pub struct HotkeyState(pub Mutex<String>);

/// 設定から, 撮影のキーを決めます. 解釈できなければ, 既定のキーにします.
///
/// # Arguments
///
/// * `config` - 設定.
///
/// # Returns
///
/// 使うキー.
pub fn hotkey_from(config: &Config) -> Hotkey {
    Hotkey::parse(&config.hotkey).unwrap_or_else(|e| {
        log::warn!("撮影のキーの設定が使えない. 既定の {DEFAULT_HOTKEY} にする: {e}");
        // 既定の表記は, 解釈できる (テストで確かめている).
        Hotkey::parse(DEFAULT_HOTKEY).unwrap_or(Hotkey {
            ctrl: true,
            alt: true,
            shift: false,
            meta: false,
            key: "S".to_string(),
        })
    })
}

/// 撮った結果を, フロントエンドへ知らせます.
///
/// # Arguments
///
/// * `app` - アプリ.
/// * `result` - 保存したパス (取り消したときは `None`), または失敗の理由.
fn announce(app: &AppHandle, result: Result<Option<String>, String>) {
    if let Err(e) = &result {
        log::error!("撮影に失敗: {e}");
    }
    if let Err(e) = app.emit(RESULT_EVENT, CaptureResult::from(result)) {
        log::error!("撮った結果を知らせられない: {e}");
    }
}

/// 操作中のウィンドウを撮って, PNG で `dest` に書きます.
///
/// # Arguments
///
/// * `dest` - 画像を書くパス.
///
/// # Returns
///
/// 失敗したら, [`Err`].
fn capture_focused(dest: &std::path::Path) -> Result<(), String> {
    #[cfg(any(windows, target_os = "macos"))]
    return crate::focused::capture_focused(dest);
    #[cfg(target_os = "linux")]
    return crate::x11::capture_active_window(dest);
}

/// 撮影のキーを押したときの処理.
///
/// X11, Windows, macOS は, 操作中のウィンドウを撮って, 保存します. Wayland は, ポータルの選ぶ画面を出して撮ります.
/// どちらも, 結果をフロントエンドへ知らせます.
///
/// # Arguments
///
/// * `app` - アプリ.
async fn on_pressed(app: AppHandle) {
    log::info!("撮影のキーが押された");
    #[cfg(target_os = "linux")]
    if !crate::session::current_is_x11() {
        let result = match app.get_webview_window("main") {
            Some(window) => crate::capture_native(&window).await,
            None => Err("The main window was not found".to_string()),
        };
        announce(&app, result);
        return;
    }
    let dest = crate::capture::temp_path(&chrono::Local::now());
    let target = dest.clone();
    let captured = tauri::async_runtime::spawn_blocking(move || capture_focused(&target))
        .await
        .map_err(|e| e.to_string())
        .and_then(|result| result);
    announce(
        &app,
        captured.and_then(|()| crate::save_captured(Some(dest))),
    );
}

/// 撮影のキーを, デスクトップ (OS の設定) が決めるか.
///
/// # Returns
///
/// Linux の Wayland なら `true` (キーはポータルに登録して, デスクトップが決める). それ以外は `false`.
pub fn system_managed() -> bool {
    #[cfg(target_os = "linux")]
    return !crate::session::current_is_x11();
    #[cfg(not(target_os = "linux"))]
    return false;
}

/// 撮影のキーを登録します (Windows, macOS, Linux の X11).
///
/// # Arguments
///
/// * `app` - アプリ.
/// * `hotkey` - 登録するキー.
///
/// # Returns
///
/// 失敗したら, [`Err`] (ほかのアプリが使っているなど).
pub fn register(app: &AppHandle, hotkey: &Hotkey) -> Result<(), String> {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
    let handle = app.clone();
    app.global_shortcut()
        .on_shortcut(
            hotkey.to_accelerator().as_str(),
            move |_app, _shortcut, event| {
                if event.state() == ShortcutState::Pressed {
                    tauri::async_runtime::spawn(on_pressed(handle.clone()));
                }
            },
        )
        .map_err(|e| format!("Could not register {hotkey}: {e}"))
}

/// 撮影のキーを, 別のキーに替えます (Windows, macOS, Linux の X11). 登録できなければ, もとのキーに戻します.
///
/// # Arguments
///
/// * `app` - アプリ.
/// * `old` - いま登録しているキー.
/// * `new` - 新しいキー.
///
/// # Returns
///
/// 失敗したら, [`Err`] (表示用の文字列).
pub fn replace(app: &AppHandle, old: &Hotkey, new: &Hotkey) -> Result<(), String> {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    app.global_shortcut()
        .unregister_all()
        .map_err(|e| e.to_string())?;
    register(app, new).inspect_err(|_| {
        if let Err(e) = register(app, old) {
            log::error!("もとのキーに戻せない: {e}");
        }
    })
}

/// 撮影のキーを, GlobalShortcuts のポータルに登録して, 聞き続けます (Linux の Wayland).
///
/// ポータルが使えない (GNOME 48 より前など) ときは, 警告のログだけを出します. ボタンでは, 撮れます.
///
/// # Arguments
///
/// * `app` - アプリ.
/// * `hotkey` - 希望するキー.
#[cfg(target_os = "linux")]
fn listen(app: &AppHandle, hotkey: &Hotkey) {
    let trigger = hotkey.to_portal_trigger();
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let bound = handle.clone();
        let pressed = handle.clone();
        let result = crate::portal::listen_shortcut(
            &trigger,
            move |description| {
                log::info!("撮影のキーを登録: {description}");
                if let Some(state) = bound.try_state::<HotkeyState>() {
                    if let Ok(mut current) = state.0.lock() {
                        *current = description;
                    }
                }
            },
            move || {
                tauri::async_runtime::spawn(on_pressed(pressed.clone()));
            },
        )
        .await;
        if let Err(e) = result {
            log::warn!("撮影のキーを使えない (GNOME 48 以降が要る): {e}");
        }
    });
}

/// 撮影のキーの受け付けを始めます.
///
/// Windows, macOS, Linux の X11 は, キー登録のプラグインで受けます. Linux の Wayland は, ポータルで受けます.
/// 受けられなくても, ボタンで撮れるので, 警告のログだけを出します.
///
/// # Arguments
///
/// * `app` - アプリ.
/// * `hotkey` - 撮影のキー.
pub fn start(app: &AppHandle, hotkey: &Hotkey) {
    #[cfg(target_os = "linux")]
    if system_managed() {
        listen(app, hotkey);
        return;
    }
    let plugin = tauri_plugin_global_shortcut::Builder::new().build();
    if let Err(e) = app.plugin(plugin) {
        log::warn!("撮影のキーのプラグインを使えない: {e}");
        return;
    }
    if let Err(e) = register(app, hotkey) {
        log::warn!("撮影のキーを登録できない: {e}");
    }
}
