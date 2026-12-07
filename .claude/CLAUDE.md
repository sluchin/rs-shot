# プロジェクト設定

rs-shot は, ウィンドウを選んで, スクリーンショットを撮って保存するアプリ. Linux, macOS, Windows で動く. Tauri v2 (バックエンド: Rust, フロントエンド: React 19 / TypeScript / Vite) で作る. 公開リポジトリ.

## コマンド

すべて, リポジトリのルートで実行する (`package.json` の scripts).

- 開発用に起動: `npm run tauri:dev`
- ビルド: `npm run build` (フロントエンド). `npm run tauri:build` (その OS 向けのパッケージ)
- 確認: `npm run check` (prettier と `cargo fmt` の整形の確認, eslint, clippy (`-D warnings`), vitest, cargo test. CI と同じ)
- 整形: `npm run format`
- IPC の型の作り直し: `npm run bindings:generate` (`src/bindings.ts`. tauri-specta が作るので, 手で編集しない)
- ドキュメントの生成: `npm run doc` (TypeDoc と `cargo doc`)
- カバレッジ: `npm run coverage` (フロントエンド (vitest) とバックエンド (cargo tarpaulin --engine llvm). どちらも 100% を下回ると失敗する. CI の `coverage` のジョブも同じ)

## プロジェクト構成

- `src/`: フロントエンド. `App.tsx` (ボタンと, 結果の表示. Windows では, 撮れるウィンドウの一覧も出す). `services/tauriApi.ts` (IPC の呼び出し. `bindings.ts` の `commands` を包む). `services/logForwarder.ts` (loglevel の出力を, バックエンドのログへ転送する). テストは `tests/` (`src/` と同じ構成. `src/` は `@/` で参照する).
- `src-tauri/src/`: バックエンド.
  - `lib.rs`: Tauri の起動と, IPC コマンド `capture_window` (ウィンドウを隠す, ポータルで撮る, ウィンドウを戻す, 保存先へ移す). `specta_builder` が, コマンドを tauri-specta に登録する.
  - `logging.rs`: 標準エラー出力とログファイルへのログ出力 (5 MB で世代送り). `commands/frontend_log.rs` が, フロントエンドのログを受ける. 撮った画像の中身は, ログに書かない.
  - `platform.rs`: OS ごとの違い (ウィンドウを選んで撮る方法) を, 1 つの形にそろえる. `portal.rs` (Linux: xdg-desktop-portal のスクリーンショットのポータル. ashpd), `macos.rs` (macOS: `screencapture -i -w`), `window_list.rs` (Windows: マウスのフックで, 画面のクリックで選んで, xcap で撮る) を呼ぶ. 依存も OS ごとに分ける (`Cargo.toml` の `[target.'cfg(...)'.dependencies]`).
  - `shortcut.rs`: 撮影のキー (ホットキー) を受けて撮る. Windows, macOS, Linux の X11 は `tauri-plugin-global-shortcut` で受けて, 操作中のウィンドウを撮る (Windows と macOS は `focused.rs` (xcap), X11 は `x11.rs` (x11rb)). Linux の Wayland は GlobalShortcuts のポータル (`portal.rs`, GNOME 48 以降) で受けて, 選ぶ画面を出す. `session.rs` が X11 か Wayland かを判定する. 撮った結果は, イベント `capture-result` で知らせる. `hotkey.rs` (キーの表記の解釈), `config.rs` (`config.json` の読み書き) は, OS に依存しないので, テストする.
  - `tray.rs`: 常駐. トレイアイコン (ウィンドウを開く, 終了) を作る. ウィンドウを閉じても終了せず, 隠すだけ (トレイを作れたときだけ). 2 つ目の起動は `tauri-plugin-single-instance` が処理する. 自動起動は `tauri-plugin-autostart`. ウィンドウは隠して作り (`tauri.conf.json`), `setup` が, `start_hidden` とトレイの有無で出す. `with_window_hidden` は, もともと隠れているウィンドウを, 撮ったあとに出さない.
  - `model.rs`: フロントエンドと受け渡す型 (`CaptureMode`, `WindowInfo`, `HotkeyInfo`, `CaptureResult`).
  - `capture.rs`: ファイルの名前, 保存先 (`~/Pictures/Screenshots`), URI からパスへの変換, 保存先への移動. Tauri とポータルに依存しない関数にして, テストする.
- `src-tauri/tests/`: Rust のテスト. 公開する関数の結合テスト (`test_capture.rs`, `test_logging.rs`) と, 非公開の関数の単体テスト (`unit/`).
- `.github/workflows/`: `ci.yml` (`check`, `check-os` (Windows と macOS), `coverage`, `deploy-docs`), `release.yml` (`v*` のタグで, 3 OS 向けのドラフトのリリースを作る), `debug-build.yml` (手動. デバッグ版).

## コードの規約

- ドキュメントコメントとコメントは, 日本語. 句読点は「, 」と「.」. ログとエラーの文字列, 識別子は英語.
- Rust の公開する関数には `///` を付けて, `# Arguments`, `# Returns`, `# Panics` を書く. IPC コマンドは `Result<T, String>` を返し, `#[specta::specta]` を付けて, `specta_builder` に登録する (`build.rs` の `COMMANDS` と `capabilities/default.json` にも足す. 漏れると `cargo test` が失敗する). 実行時のコードでは `unwrap()` / `expect()` を使わない (`run()` の起動の失敗だけは除く).
- ロジックは, Tauri とポータルに依存しない関数 (`capture.rs`) に書く. OS に依存しない処理は, `capture.rs` と `model.rs` に書いて, Linux でテストする. 実際の画面と OS の機能が要る部分 (`portal.rs`, `platform.rs`, `shortcut.rs`, `tray.rs`, IPC コマンド, `specta_builder`, `run`) だけを, `#[cfg(not(tarpaulin_include))]` でカバレッジから外す. OS 専用のコードは `#[cfg(target_os = ...)]` で分け, どの OS でも, コマンドは同じ形で登録する (`bindings.ts` が, OS によらず同じになるため).
- OS 専用のコード (`macos.rs`, `window_list.rs`) は, Linux では組み込まれない. 直したら, `cargo clippy --target x86_64-pc-windows-msvc` などで, 他の OS 向けのコンパイルを確かめる (CI の `check-os` も確かめる).
- フロントエンドは, 関数コンポーネント. `any` を使わない. 公開する型と関数には TSDoc を付ける. バックエンドは `services/tauriApi.ts` を通して呼ぶ. ログは `console.*` ではなく `loglevel` を使う.

## テストの規約

- **Rust のテストは, `src-tauri/tests/` にファイルを分けて置く**. 公開する関数は, 結合テストで検証する. 非公開の関数 (`logging.rs` など) は, 本番のソースの末尾に `#[cfg(test)] #[path = "../tests/unit/test_<名前>.rs"] mod tests;` だけを書いて, `tests/unit/` のファイルを子モジュールとして組み込む (テストの本体は, 本番のソースの中に書かない). 名前は `test_<対象の関数名>_<内容>`. ファイルを使うテストは `tempfile` を使う.
- フロントエンドは vitest. `@tauri-apps/api/core` の `invoke` を `vi.mock` でモックする (`bindings.ts` の `commands` も, 中で `invoke` を呼ぶので, 同じモックで動く). `bindings.ts` は, カバレッジの対象外. `it` の説明は「正常系: ...」「異常系: ...」「境界: ...」. 各テストの前に `vi.clearAllMocks()`.
- 機能を足したり直したりしたら, テストを足す. カバレッジは 100% を保つ (フロントエンドもバックエンドも).
- 実際の撮影 (ポータル, `screencapture`, `xcap`, デスクトップの撮影の画面) は, 単体テストでは確認できないので, `npm run tauri:dev` で, 手で確認する.

## 開発ルール

- コードを直したら, `npm run build` と `npm run check` を実行して, エラーと警告がなくなるまで直す (整形で失敗したら `npm run format`). 変更が Markdown だけのときは, 実行しない.
- 依存を変えたときだけ, `package-lock.json` と `Cargo.lock` を更新する. バージョン (`package.json`, `Cargo.toml`, `tauri.conf.json`) は, 勝手に変えない.
- 修正が終わったら, `git diff --stat` を確認して, 変更点と理由を簡潔に報告する. 依頼されない限り, `git commit` / `git push` はしない.
- Markdown (`*.md`) の日本語の文章は、句読点に「、」「。」を使う (「,」「.」は使わない)。インラインコード・コードブロック・URL・ファイル名・数値 (`1.2.0`、`1,000`) は対象外。
- Markdown のコードブロック (3 つのバッククォートで囲んだ部分) の中の日本語は、ソースのコメントと同じく、句読点に「, 」「.」を使う。記号は、なるべく半角にする (`()` `""` `->` `<-` `~` `x` `>=` など)。罫線の図 (`─` `│` `▶` など) の中の矢印は、図がずれるので、そのままにする。見出しや番号付きリストの「1.」の形は変えない。`docs/` の生成物と、この `CLAUDE.md` は対象外。
- Markdown (`*.md`。この `CLAUDE.md` を除く) には、AI の目線の記述を書かない。読み手 (人) に向けて、事実、仕様、手順だけを書く。「承認されたら実装します」「教えてください」「提案します」のような、AI からの依頼や約束、作業の報告、「Claude が」のような書き手の記述は、会話で伝えて、ファイルには残さない。
- Markdown (`*.md`) を書く・直すときは、本多勝一著『日本語の作文技術』の原則 (修飾語の順序、ねじれのない係り受け、簡潔な一文一義など) を、厳密に守って、ドキュメントをブラッシュアップする。
  - 修飾語は、長いものを前に、短いものを後ろに置く。句点・読点は、係り受けを区切る所だけに打つ (余分な読点を入れない)。
  - 主語と述語を対応させて、ねじれをなくす。1 つの文には、1 つのことだけを書く (長い文は、分ける)。
  - 冗長な説明、くり返し、読み手の役に立たない補足は、削る。

## コミットガイドライン

- コミットメッセージは英語. 件名は Conventional Commits (`type(scope): description`. description は命令形). type は `feat` `fix` `docs` `style` `refactor` `test` `build` `ci` `chore`. scope は `backend` (`src-tauri/` だけ), `frontend` (`src/` だけ), `deps`. 省略できる.
- 件名のあとに空行を 1 行入れて, 本文を `- ` で始まる箇条書きで書く.
- コミットメッセージに `Co-Authored-By` などの帰属の行を付けない.
- rebase したあとの push は `git push --force-with-lease --force-if-includes origin <ブランチ名>` (`--force` は使わない). 依頼されたときだけ push する.
