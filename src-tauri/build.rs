//! ビルドスクリプト. Tauri のビルド (設定・権限・アイコンなど) を行います.

/// フロントエンドから呼べる, アプリ独自の IPC コマンド (`lib.rs` の `specta_builder` と同じもの).
///
/// ここに書いたコマンドには, 権限 `allow-<コマンド名 (`_` を `-` にしたもの)>` が作られます.
/// 呼べるのは, `capabilities/default.json` で許可したコマンドだけです (書き忘れると, 実行時に拒否される).
const COMMANDS: &[&str] = &[
    "capture_mode",
    "capture_window",
    "list_windows",
    "capture_window_by_id",
    "log_frontend_message",
];

/// Windows (MSVC) のテストの実行ファイルに, Common Controls v6 のマニフェストを埋め込みます.
///
/// `tauri` をリンクした実行ファイルは, このマニフェストが無いと, 起動できません
/// (`STATUS_ENTRYPOINT_NOT_FOUND`). アプリ本体には, `tauri-build` が埋め込みます. テストには埋め込まないので,
/// テストの分だけ (`rustc-link-arg-tests`), ここで足します.
fn embed_test_manifest() {
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if os == "windows" && env == "msvc" {
        println!("cargo:rustc-link-arg-tests=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-tests=/MANIFESTDEPENDENCY:type='win32' name='Microsoft.Windows.Common-Controls' version='6.0.0.0' processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'"
        );
    }
}

fn main() {
    embed_test_manifest();
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("failed to run tauri-build");
}
