//! フロントエンドから呼ぶ IPC コマンド (`#[tauri::command]`) の集まり.

/// フロントエンドのログを, バックエンドのログとして記録するコマンド.
pub mod frontend_log;
