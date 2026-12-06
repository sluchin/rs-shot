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
}
