//! 常駐のためのトレイアイコンと, ウィンドウの表示を扱うモジュール.
//!
//! ウィンドウを閉じても, アプリは終了せず, トレイに残って, 撮影のキーを受け続けます.
//! 終了は, トレイのメニューの「終了」です. 実際の画面が要るので, カバレッジの計測からは外している (`lib.rs` で `tarpaulin_include`).

use std::sync::atomic::{AtomicBool, Ordering};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

/// トレイアイコンを作れたか (作れたときだけ, ウィンドウを閉じても終了しない).
static ACTIVE: AtomicBool = AtomicBool::new(false);

/// ウィンドウを閉じたとき, トレイに残るか.
///
/// # Returns
///
/// トレイアイコンがあれば `true`. 無ければ `false` (閉じると, 戻せなくなるので, 終了する).
pub fn keeps_running() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// メインウィンドウを表示して, 前面に出します.
///
/// # Arguments
///
/// * `app` - アプリ.
pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        for result in [window.show(), window.unminimize(), window.set_focus()] {
            if let Err(e) = result {
                log::warn!("ウィンドウを表示できない: {e}");
            }
        }
    }
}

/// トレイアイコンとメニュー (ウィンドウを開く, 終了) を作ります.
///
/// 作れなくても, アプリは起動します (警告のログだけを出して, ウィンドウを閉じたら終了します).
///
/// # Arguments
///
/// * `app` - アプリ.
pub fn setup(app: &tauri::App) {
    match build(app) {
        Ok(()) => ACTIVE.store(true, Ordering::Relaxed),
        Err(e) => log::warn!("トレイアイコンを作れない. 常駐しない: {e}"),
    }
}

/// トレイアイコンを作ります.
///
/// # Arguments
///
/// * `app` - アプリ.
///
/// # Returns
///
/// 失敗したら, [`Err`].
fn build(app: &tauri::App) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "ウィンドウを開く", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "終了", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;
    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("rs-shot")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}
