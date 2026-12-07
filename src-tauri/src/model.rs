//! フロントエンドと受け渡す型.

use serde::Serialize;
use specta::Type;

/// ウィンドウを選ぶ方法. OS によって違います.
#[derive(Serialize, Type, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CaptureMode {
    /// OS が選ぶ画面を出す (Linux のポータル, macOS の `screencapture`). アプリは, 撮るだけでよい.
    Native,
    /// アプリが, ウィンドウの一覧を出して選ばせる (Windows. 標準の選ぶ画面が無いため).
    List,
}

impl CaptureMode {
    /// 動いている OS での, ウィンドウを選ぶ方法.
    ///
    /// # Returns
    ///
    /// Windows は [`CaptureMode::List`]. それ以外は [`CaptureMode::Native`].
    pub const fn current() -> Self {
        Self::for_windows(cfg!(windows))
    }

    /// OS が Windows かどうかから, ウィンドウを選ぶ方法を決めます (どの OS でもテストできるように, 分けている).
    ///
    /// # Arguments
    ///
    /// * `windows` - Windows か.
    ///
    /// # Returns
    ///
    /// Windows は [`CaptureMode::List`]. それ以外は [`CaptureMode::Native`].
    pub const fn for_windows(windows: bool) -> Self {
        if windows {
            CaptureMode::List
        } else {
            CaptureMode::Native
        }
    }
}

/// 一覧から選べる, 撮る対象のウィンドウ.
#[derive(Serialize, Type, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WindowInfo {
    /// ウィンドウの ID (撮るときに指定する).
    pub id: u32,
    /// ウィンドウのタイトル.
    pub title: String,
    /// ウィンドウを持つアプリの名前.
    pub app_name: String,
    /// ウィンドウの縮小した画像 (PNG の data URL). 撮れなかったときは `None`.
    pub thumbnail: Option<String>,
}

/// 撮影のキーの状態 (フロントエンドの画面に出す).
#[derive(Serialize, Type, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyInfo {
    /// 撮影のキー. Linux では, デスクトップが決めたキーの説明.
    pub hotkey: String,
    /// キーを, OS (デスクトップ) の設定で決めるか. そうなら, アプリからは変えられない (Linux).
    pub system_managed: bool,
}

/// 撮影のキーで撮った結果 (イベント `capture-result` で, フロントエンドへ知らせる).
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct CaptureResult {
    /// 保存したファイルのパス. 取り消したとき, または失敗したときは, `None`.
    pub path: Option<String>,
    /// 失敗の理由. 失敗していなければ, `None`.
    pub error: Option<String>,
}

impl From<Result<Option<String>, String>> for CaptureResult {
    /// 撮影の結果から, 知らせる内容を作ります.
    ///
    /// # Arguments
    ///
    /// * `result` - 保存したパス (取り消したときは `None`), または失敗の理由.
    ///
    /// # Returns
    ///
    /// 知らせる内容.
    fn from(result: Result<Option<String>, String>) -> Self {
        match result {
            Ok(path) => CaptureResult { path, error: None },
            Err(error) => CaptureResult {
                path: None,
                error: Some(error),
            },
        }
    }
}

/// 起動に関する設定 (フロントエンドの画面に出す).
#[derive(Serialize, Type, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StartupSettings {
    /// ログインしたとき, 自動で起動するか (OS に登録してあるか).
    pub autostart: bool,
    /// 起動したとき, ウィンドウを隠すか.
    pub start_hidden: bool,
}
