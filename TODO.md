# TODO

## マイルストーン

- [x] Phase 1: ウィンドウを選んで撮り、保存する
- [x] Phase 2: 開発の土台 (tauri-specta、ログ、ドキュメントの公開、リリースのワークフロー)
- [ ] Phase 3: マルチプラットフォーム (Windows と macOS)
- [ ] Phase 4: 撮影のキー (操作中のウィンドウを、キーで撮る)
- [ ] Phase 5: 撮影の機能の拡張

## タスク詳細

### Phase 1: ウィンドウを撮る

- [x] xdg-desktop-portal のスクリーンショットのポータルで、ウィンドウを選んで撮る (`src-tauri/src/portal.rs`)
- [x] `~/Pictures/Screenshots/rs-shot-YYYYMMDD-HHMMSS.png` に保存する (`src-tauri/src/capture.rs`)
- [x] 撮る間、このアプリのウィンドウを隠す
- [x] 単体テストとカバレッジ 100% (フロントエンド、バックエンド)
- [x] CI (GitHub Actions)

### Phase 2: 開発の土台

- [x] tauri-specta による、IPC の型 (`src/bindings.ts`) の生成
- [x] ログファイルへの出力 (5 MB で世代送り。画面側のログも転送)
- [x] ドキュメントの生成と公開 (TypeDoc、`cargo doc`、GitHub Pages)
- [x] リリースのワークフロー (`release.yml`、`debug-build.yml`) の作成
- [ ] リリースのワークフローの動作の確認 (手動の実行と、タグでのドラフトの作成)

### Phase 3: マルチプラットフォーム

- [x] OS ごとの撮る方法の切り分け (`platform.rs`。Linux はポータル、macOS は `screencapture`、Windows は `xcap`)
- [x] Windows: ウィンドウの一覧を出して、選ばせる
- [x] CI に、Windows と macOS のビルドとテストの確認 (`check-os`) を追加
- [x] 3 OS 向けのリリースのワークフロー (`release.yml`、`debug-build.yml`) の対応
- [x] `check-os` の動作の確認 (Windows と macOS で、ビルドとテストが通る)
- [ ] 3 OS 向けのリリースのワークフローの動作の確認 (手動の実行と、タグでのドラフトの作成)
- [ ] Windows と macOS の実機での撮影の確認
- [ ] Windows: 一覧にサムネイルを出す
- [ ] 署名と公証 (macOS と Windows)

### Phase 4: 撮影のキー

- [x] 撮影のキーの設定 (設定ファイル `config.json`、アプリの入力欄)
- [x] Windows と macOS: キーで、操作中のウィンドウを撮る (`tauri-plugin-global-shortcut`、`xcap`)
- [x] Linux (GNOME 48 以降): GlobalShortcuts のポータルで、キーを受ける
- [ ] Windows、macOS、GNOME 48 の実機での、キーの確認
- [x] Linux の X11: キーで、操作中のウィンドウを撮る (`x11rb`)
- [ ] X11 のセッションでの、実機の確認

### 常駐

- [x] トレイアイコン、ウィンドウを閉じても終了しない、2 つ目の起動の抑止
- [ ] Windows、macOS、GNOME の実機での、トレイの確認
- [x] ログイン時の自動起動 (`tauri-plugin-autostart`)
- [x] 起動時にウィンドウを隠す設定
- [ ] 自動起動の、Windows、macOS、Linux の実機での確認

### Phase 5: 撮影の機能の拡張

- [ ] 全画面と範囲の撮影
- [ ] 保存先とファイル名の設定
- [ ] クリップボードへのコピー
- [ ] 撮るまでの遅延の指定
