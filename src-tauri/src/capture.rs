//! 撮ったスクリーンショットのファイルを, 保存先へ移すモジュール.
//!
//! OS (Linux のポータル, macOS の `screencapture`) や `xcap` は, 撮った画像を一時的な場所に置きます.
//! ここでは, 撮った時刻の名前で, 保存先のディレクトリへ移します. OS に依存しない部分だけを持ちます.

use chrono::{DateTime, TimeZone};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
#[cfg(target_os = "linux")]
use url::Url;

/// 保存先のディレクトリの名前 (ピクチャのディレクトリの下).
pub const SAVE_DIR_NAME: &str = "Screenshots";

/// 同じ名前のファイルがあるときに, 番号を付けて試す最大の回数.
pub const MAX_SUFFIX: u32 = 999;

/// 撮った時刻から, 保存するファイルの名前を作ります.
///
/// # Arguments
///
/// * `time` - 撮った時刻.
///
/// # Returns
///
/// `rs-shot-YYYYMMDD-HHMMSS.png` の形の名前.
pub fn file_name<Tz: TimeZone>(time: &DateTime<Tz>) -> String
where
    Tz::Offset: std::fmt::Display,
{
    format!("rs-shot-{}.png", time.format("%Y%m%d-%H%M%S"))
}

/// 保存先のディレクトリを決めます.
///
/// # Arguments
///
/// * `pictures` - ピクチャのディレクトリ (分からないときは, `None`).
/// * `home` - ホームディレクトリ (分からないときは, `None`).
///
/// # Returns
///
/// ピクチャのディレクトリの下の `Screenshots`. ピクチャのディレクトリがなければ,
/// `~/Pictures/Screenshots`. どちらも分からなければ, [`Err`].
pub fn save_dir(pictures: Option<PathBuf>, home: Option<PathBuf>) -> Result<PathBuf, String> {
    pictures
        .or_else(|| home.map(|h| h.join("Pictures")))
        .map(|dir| dir.join(SAVE_DIR_NAME))
        .ok_or_else(|| "Could not find the pictures directory".to_string())
}

/// ポータルが返した URI を, ファイルのパスにします (Linux).
///
/// # Arguments
///
/// * `uri` - 撮った画像の URI (`file://...`).
///
/// # Returns
///
/// ファイルのパス. `file` の URI でなければ, [`Err`].
#[cfg(target_os = "linux")]
pub fn uri_to_path(uri: &str) -> Result<PathBuf, String> {
    let url = Url::parse(uri).map_err(|e| format!("Invalid URI {uri}: {e}"))?;
    url.to_file_path()
        .map_err(|()| format!("Not a file URI: {uri}"))
}

/// 撮った画像を, 保存先へ移すまでのあいだ置く, 一時ファイルのパスを作ります.
///
/// # Arguments
///
/// * `time` - 撮った時刻.
///
/// # Returns
///
/// 一時ディレクトリの下の, `rs-shot-tmp-YYYYMMDD-HHMMSS.png`.
pub fn temp_path<Tz: TimeZone>(time: &DateTime<Tz>) -> PathBuf
where
    Tz::Offset: std::fmt::Display,
{
    let name = file_name(time).replacen("rs-shot-", "rs-shot-tmp-", 1);
    std::env::temp_dir().join(name)
}

/// macOS の `screencapture` に渡す引数を作ります.
///
/// # Arguments
///
/// * `path` - 画像 (PNG) を書くパス.
///
/// # Returns
///
/// `-i` (選ぶ画面を出す), `-w` (ウィンドウを選ぶ), `-o` (ウィンドウの影を入れない), パス.
pub fn screencapture_args(path: &Path) -> Vec<OsString> {
    vec![
        OsString::from("-i"),
        OsString::from("-w"),
        OsString::from("-o"),
        path.as_os_str().to_owned(),
    ]
}

/// 保存先で, まだ使われていないパスを選びます.
///
/// # Arguments
///
/// * `dir` - 保存先のディレクトリ.
/// * `name` - ファイルの名前 (`.png` で終わる).
///
/// # Returns
///
/// `dir/name`. すでにあれば, `-1` から順に番号を付けたもの. 番号が尽きたら, [`Err`].
pub fn unique_path(dir: &Path, name: &str) -> Result<PathBuf, String> {
    let first = dir.join(name);
    if !first.exists() {
        return Ok(first);
    }
    let stem = name.strip_suffix(".png").unwrap_or(name);
    (1..=MAX_SUFFIX)
        .map(|n| dir.join(format!("{stem}-{n}.png")))
        .find(|path| !path.exists())
        .ok_or_else(|| format!("Too many files named {name} in {}", dir.display()))
}

/// 撮った画像を, 保存先へ移します (保存先のディレクトリがなければ, 作ります).
///
/// 名前の変更で移せない (別のファイルシステムの) ときは, コピーしてから, 元のファイルを消します.
///
/// # Arguments
///
/// * `source` - 撮った画像のパス.
/// * `dir` - 保存先のディレクトリ.
/// * `name` - ファイルの名前.
///
/// # Returns
///
/// 保存したパス. 失敗したら, [`Err`].
pub fn store(source: &Path, dir: &Path, name: &str) -> Result<PathBuf, String> {
    store_with(source, dir, name, |from, to| fs::rename(from, to))
}

/// [`store`] の本体. 名前の変更を, 引数で受け取ります (別のファイルシステムのときを, テストで再現するため).
///
/// # Arguments
///
/// * `source` - 撮った画像のパス.
/// * `dir` - 保存先のディレクトリ.
/// * `name` - ファイルの名前.
/// * `rename` - 名前を変えて移す関数 (失敗したらコピーしてから消す).
///
/// # Returns
///
/// 保存したパス. 失敗したら, [`Err`].
pub fn store_with(
    source: &Path,
    dir: &Path,
    name: &str,
    rename: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    let dest = unique_path(dir, name)?;
    if rename(source, &dest).is_err() {
        fs::copy(source, &dest).map_err(|e| format!("Could not save {}: {e}", dest.display()))?;
        fs::remove_file(source)
            .map_err(|e| format!("Could not remove {}: {e}", source.display()))?;
    }
    Ok(dest)
}

/// X11 の画像 (1 画素が 4 バイトの B, G, R, 未使用) を, RGBA に変えます.
///
/// # Arguments
///
/// * `data` - 画素の並び (左上から, 行ごと. 1 画素 4 バイト).
/// * `width` - 幅 (画素).
/// * `height` - 高さ (画素).
///
/// # Returns
///
/// RGBA の並び (不透明). `data` の長さが, `width` と `height` に合わないときは, `None`.
pub fn bgrx_to_rgba(data: &[u8], width: u32, height: u32) -> Option<Vec<u8>> {
    let length = usize::try_from(width)
        .ok()?
        .checked_mul(usize::try_from(height).ok()?)?;
    if data.len() != length.checked_mul(4)? {
        return None;
    }
    Some(
        data.as_chunks::<4>()
            .0
            .iter()
            .flat_map(|pixel| [pixel[2], pixel[1], pixel[0], 255])
            .collect(),
    )
}
