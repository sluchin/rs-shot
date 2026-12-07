//! ビルドスクリプト. Tauri のビルド (設定・権限・アイコンなど) を行います.

/// フロントエンドから呼べる, アプリ独自の IPC コマンド (`lib.rs` の `specta_builder` と同じもの).
///
/// ここに書いたコマンドには, 権限 `allow-<コマンド名 (`_` を `-` にしたもの)>` が作られます.
/// 呼べるのは, `capabilities/default.json` で許可したコマンドだけです (書き忘れると, 実行時に拒否される).
const COMMANDS: &[&str] = &[
    "capture_mode",
    "capture_window",
    "get_hotkey",
    "get_startup",
    "set_startup",
    "set_hotkey",
    "list_windows",
    "capture_window_by_id",
    "log_frontend_message",
];

/// Windows (MSVC) で, Common Controls v6 のマニフェストを, すべての実行ファイルに埋め込みます.
///
/// `tauri` をリンクした実行ファイルは, このマニフェストが無いと, 起動できません
/// (`STATUS_ENTRYPOINT_NOT_FOUND`). `tauri-build` は, アプリ本体のリソースにだけ埋め込み,
/// テストの実行ファイル (ライブラリの単体テストと結合テスト) には, 埋め込みません.
/// そのため, `tauri-build` のマニフェストはやめて (`main` を参照), 同じ内容を, リンクの引数で, 本体にもテストにも埋めます.
///
/// # Returns
///
/// 埋め込んだなら `true` (このとき, `tauri-build` のマニフェストは要らない).
fn embed_common_controls_manifest() -> bool {
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if os != "windows" || env != "msvc" {
        return false;
    }
    println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
    println!(
        "cargo:rustc-link-arg=/MANIFESTDEPENDENCY:type='win32' name='Microsoft.Windows.Common-Controls' version='6.0.0.0' processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'"
    );
    true
}

fn main() {
    let mut attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS));
    if embed_common_controls_manifest() {
        attributes = attributes
            .windows_attributes(tauri_build::WindowsAttributes::new_without_app_manifest());
    }
    tauri_build::try_build(attributes).expect("failed to run tauri-build");
}
