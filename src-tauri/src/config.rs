//! 設定ファイル (`config.json`) を読み書きするモジュール.
//!
//! 場所は, 設定ディレクトリの下の `rsshot/config.json` です (Linux は `~/.config`,
//! macOS は `~/Library/Application Support`, Windows は `%APPDATA%`).

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// 撮影のキーの既定値.
pub const DEFAULT_HOTKEY: &str = "Ctrl+Alt+S";

/// 設定.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(default)]
pub struct Config {
    /// 撮影のキー (`Ctrl+Alt+S` の形).
    pub hotkey: String,
    /// 起動したとき, ウィンドウを隠して, トレイに残るか.
    pub start_hidden: bool,
    /// ログインしたとき, 自動で起動するか (OS への登録は, アプリが別に行う. ここは, 設定の記録).
    pub autostart: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            hotkey: DEFAULT_HOTKEY.to_string(),
            start_hidden: false,
            autostart: false,
        }
    }
}

/// 設定ファイルの場所 (管理状態として, アプリが持つ). 設定ディレクトリが分からないときは, `None`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigPath(pub Option<PathBuf>);

impl ConfigPath {
    /// 既定の場所 (`<設定ディレクトリ>/rsshot/config.json`).
    ///
    /// # Returns
    ///
    /// 設定ディレクトリを取得できなければ, `None` を持つ値.
    pub fn default_location() -> Self {
        ConfigPath(dirs::config_dir().map(|dir| dir.join("rsshot").join("config.json")))
    }
}

/// 設定ファイルを読みます.
///
/// ファイルが無ければ, 既定の設定です. 読めない, または書式が正しくなければ, 既定の設定と理由を返します.
///
/// # Arguments
///
/// * `path` - 設定ファイルの場所. `None` なら, 既定の設定.
///
/// # Returns
///
/// 使う設定と, 読めなかったときの理由.
pub fn load_from(path: Option<&Path>) -> (Config, Option<String>) {
    let Some(path) = path else {
        return (Config::default(), None);
    };
    match fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str::<Config>(&text) {
            Ok(config) => (config, None),
            Err(e) => (
                Config::default(),
                Some(format!("Invalid config file {}: {e}", path.display())),
            ),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Config::default(), None),
        Err(e) => (
            Config::default(),
            Some(format!("Could not read {}: {e}", path.display())),
        ),
    }
}

/// 設定ファイルに書きます (ディレクトリが無ければ, 作ります).
///
/// # Arguments
///
/// * `path` - 設定ファイルの場所. `None` なら, 書けないので [`Err`].
/// * `config` - 書く設定.
///
/// # Returns
///
/// 失敗したら, [`Err`] (表示用の理由).
pub fn save_to(path: Option<&Path>, config: &Config) -> Result<(), String> {
    let path = path.ok_or_else(|| "Could not find the config directory".to_string())?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    fs::write(path, text + "\n").map_err(|e| format!("Could not write {}: {e}", path.display()))
}

/// 設定ファイルを読んで, `change` で書き換えて, 書き戻します (ほかの項目は, そのまま残します).
///
/// ファイルが無い, または読めないときは, 既定の設定から書き換えます.
///
/// # Arguments
///
/// * `path` - 設定ファイルの場所. `None` なら, 書けないので [`Err`].
/// * `change` - 設定を書き換える関数.
///
/// # Returns
///
/// 書き換えた設定. 書けなければ, [`Err`] (表示用の理由).
pub fn update(path: Option<&Path>, change: impl FnOnce(&mut Config)) -> Result<Config, String> {
    let (mut config, _) = load_from(path);
    change(&mut config);
    save_to(path, &config)?;
    Ok(config)
}
