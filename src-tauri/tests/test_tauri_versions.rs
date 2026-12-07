//! Rust の `tauri` クレートと, npm の `@tauri-apps/api` の版が合っていることの確認.
//!
//! 主版と副版が違うと, `tauri build` が失敗します (リリースのワークフローで起きた).
//! 依存の更新で, どちらかだけが上がったときに, 通常のテストで気づけるようにします.

use std::fs;
use std::path::Path;

/// `Cargo.lock` から, `tauri` クレートの版を取ります.
fn crate_version() -> String {
    let lock =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.lock")).unwrap();
    let mut lines = lock.lines();
    while let Some(line) = lines.next() {
        if line == "name = \"tauri\"" {
            let version = lines.next().unwrap();
            return version
                .trim_start_matches("version = \"")
                .trim_end_matches('"')
                .to_string();
        }
    }
    panic!("tauri was not found in Cargo.lock");
}

/// `package-lock.json` から, `@tauri-apps/api` の版を取ります.
fn npm_version() -> String {
    let lock =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../package-lock.json"))
            .unwrap();
    let json: serde_json::Value = serde_json::from_str(&lock).unwrap();
    json["packages"]["node_modules/@tauri-apps/api"]["version"]
        .as_str()
        .unwrap()
        .to_string()
}

/// 版から, 主版と副版を取ります (`2.13.0` -> `2.13`).
fn major_minor(version: &str) -> String {
    version.split('.').take(2).collect::<Vec<_>>().join(".")
}

/// `tauri` クレートと `@tauri-apps/api` の, 主版と副版が同じであること.
#[test]
fn test_tauri_crate_and_npm_package_versions_match() {
    let (krate, npm) = (crate_version(), npm_version());
    assert_eq!(
        major_minor(&krate),
        major_minor(&npm),
        "tauri crate {krate} and @tauri-apps/api {npm} are different. Update package.json and Cargo.lock together."
    );
}
