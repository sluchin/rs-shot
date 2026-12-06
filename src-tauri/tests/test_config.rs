//! `rs_shot::config` の結合テスト.

use rs_shot::config::{load_from, save_to, Config, ConfigPath, DEFAULT_HOTKEY};
use std::fs;

/// 既定の設定が, 既定のキーを持つこと.
#[test]
fn test_default_config_has_the_default_hotkey() {
    assert_eq!(Config::default().hotkey, DEFAULT_HOTKEY);
}

/// 場所が分からない, またはファイルが無いときは, 理由なしで既定の設定になること.
#[test]
fn test_load_from_without_file_gives_the_default() {
    assert_eq!(load_from(None), (Config::default(), None));
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        load_from(Some(&dir.path().join("none.json"))),
        (Config::default(), None)
    );
}

/// 書いた設定を, 読み戻せること (ディレクトリが無ければ作る).
#[test]
fn test_save_then_load_round_trips() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sub/config.json");
    let config = Config {
        hotkey: "Ctrl+Shift+F9".to_string(),
    };
    save_to(Some(&path), &config).unwrap();
    assert_eq!(load_from(Some(&path)), (config, None));
}

/// 書いていない項目は, 既定値になること.
#[test]
fn test_load_from_fills_missing_fields() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    fs::write(&path, "{}").unwrap();
    assert_eq!(load_from(Some(&path)), (Config::default(), None));
}

/// 書式が正しくないときは, 既定の設定と理由になること.
#[test]
fn test_load_from_invalid_json_gives_the_default_with_a_reason() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    fs::write(&path, "{ not json").unwrap();
    let (config, error) = load_from(Some(&path));
    assert_eq!(config, Config::default());
    assert!(error.unwrap().contains("Invalid config file"));
}

/// 読めないとき (ファイルではなくディレクトリ) は, 既定の設定と理由になること.
#[test]
fn test_load_from_unreadable_gives_the_default_with_a_reason() {
    let dir = tempfile::tempdir().unwrap();
    let (config, error) = load_from(Some(dir.path()));
    assert_eq!(config, Config::default());
    assert!(error.unwrap().contains("Could not read"));
}

/// 場所が無い, または書けないときは, 失敗になること.
#[test]
fn test_save_to_fails_without_a_writable_path() {
    assert!(save_to(None, &Config::default()).is_err());
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("file");
    fs::write(&file, "x").unwrap();
    // 親がファイルなので, ディレクトリを作れない
    assert!(save_to(Some(&file.join("config.json")), &Config::default())
        .unwrap_err()
        .contains("Could not create"));
    // 書き込み先がディレクトリなので, 書けない
    assert!(save_to(Some(dir.path()), &Config::default())
        .unwrap_err()
        .contains("Could not write"));
}

/// 既定の場所が, 設定ディレクトリの下の `rsshot/config.json` であること.
#[test]
fn test_config_path_default_location() {
    let path = ConfigPath::default_location().0;
    if let Some(path) = path {
        assert!(path.ends_with("rsshot/config.json") || path.ends_with("rsshot\\config.json"));
    }
}
