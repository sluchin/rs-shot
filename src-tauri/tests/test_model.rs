//! `model` のテスト.

use rs_shot::model::{CaptureMode, CaptureResult, HotkeyInfo, StartupSettings, WindowInfo};

/// ウィンドウを選ぶ方法が, OS ごとに決まっていること (Windows だけが一覧).
#[test]
fn test_capture_mode_current_depends_on_os() {
    let expected = if cfg!(windows) {
        CaptureMode::List
    } else {
        CaptureMode::Native
    };
    assert_eq!(CaptureMode::current(), expected);
}

/// Windows だけが一覧で, ほかは OS の画面であること (どの OS でも確かめる).
#[test]
fn test_capture_mode_for_windows() {
    assert_eq!(CaptureMode::for_windows(true), CaptureMode::List);
    assert_eq!(CaptureMode::for_windows(false), CaptureMode::Native);
}

/// フロントエンドへ渡す形 (小文字の方法の名前, キャメルケースの項目) になること.
#[test]
fn test_model_serializes_for_the_frontend() {
    assert_eq!(
        serde_json::to_string(&CaptureMode::Native).unwrap(),
        "\"native\""
    );
    assert_eq!(
        serde_json::to_string(&CaptureMode::List).unwrap(),
        "\"list\""
    );
    let info = WindowInfo {
        id: 7,
        title: "t".to_string(),
        app_name: "a".to_string(),
        thumbnail: Some("data:image/png;base64,AA".to_string()),
    };
    assert_eq!(
        serde_json::to_string(&info).unwrap(),
        r#"{"id":7,"title":"t","appName":"a","thumbnail":"data:image/png;base64,AA"}"#
    );
}

/// 撮影の結果から, 知らせる内容 (パス, 取り消し, 失敗の理由) を作れること.
#[test]
fn test_capture_result_from_result() {
    let saved = CaptureResult::from(Ok(Some("/p/a.png".to_string())));
    assert_eq!(saved.path.as_deref(), Some("/p/a.png"));
    assert_eq!(saved.error, None);
    let cancelled = CaptureResult::from(Ok(None));
    assert_eq!((cancelled.path, cancelled.error), (None, None));
    let failed = CaptureResult::from(Err("boom".to_string()));
    assert_eq!(failed.path, None);
    assert_eq!(failed.error.as_deref(), Some("boom"));
    assert_eq!(
        serde_json::to_string(&failed).unwrap(),
        r#"{"path":null,"error":"boom"}"#
    );
}

/// 撮影のキーの状態が, キャメルケースの項目で渡ること.
#[test]
fn test_hotkey_info_serializes_in_camel_case() {
    let info = HotkeyInfo {
        hotkey: "Ctrl+Alt+S".to_string(),
        system_managed: true,
    };
    assert_eq!(
        serde_json::to_string(&info).unwrap(),
        r#"{"hotkey":"Ctrl+Alt+S","systemManaged":true}"#
    );
}

/// 起動の設定が, キャメルケースの項目で渡ること.
#[test]
fn test_startup_settings_serializes_in_camel_case() {
    let settings = StartupSettings {
        autostart: true,
        start_hidden: false,
    };
    assert_eq!(
        serde_json::to_string(&settings).unwrap(),
        r#"{"autostart":true,"startHidden":false}"#
    );
}
