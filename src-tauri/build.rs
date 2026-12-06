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

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("failed to run tauri-build");
}
