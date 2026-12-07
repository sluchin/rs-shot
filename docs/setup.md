# 環境構築

rs-shot (Tauri v2 + Rust + React + TypeScript) の、開発環境の構築手順です。

## 開発環境の要件

- **OS**: Linux (Ubuntu / Debian 系。Wayland と X11)、macOS、Windows
- **Node.js**: v22 以上 (npm)
- **Rust**: stable (rustup)
- **Linux だけ**: xdg-desktop-portal の実装 (`xdg-desktop-portal-gnome` など)。撮影の画面は、これが出します。Wayland の撮影のキーは、GlobalShortcuts のポータルで受けるので、GNOME 48 以降が要ります。X11 のキーと撮影は、追加のライブラリが要りません。
- **macOS だけ**: 初回の撮影で、「画面収録」の許可が要ります。開発中は、`npm run tauri:dev` を起動したターミナルのアプリに、許可を与えます。

### Linux のシステムライブラリ

Tauri v2 のビルドに必要なライブラリを入れます。Windows と macOS は、[Tauri の前提条件](https://tauri.app/start/prerequisites/)のとおりです。

```bash
sudo apt update
sudo apt install build-essential curl wget libssl-dev libgtk-3-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev patchelf
```

## 開発サーバーの起動

```bash
npm install
npm run tauri:dev
```

フロントエンドと Rust の、どちらも変更時に自動で再読み込みします。

## コマンド

すべてリポジトリのルートで実行します (`package.json` の scripts)。

| コマンド | 内容 |
| :--- | :--- |
| `npm run tauri:dev` | 開発サーバーを起動して、アプリを開く |
| `npm run tauri:build` | その OS 向けの、配布用のパッケージを作る |
| `npm run build` | フロントエンドをビルドする (`dist/`) |
| `npm run bindings:generate` | Rust のコマンドから、フロントエンドの型 `src/bindings.ts` を作り直す |
| `npm run test` | フロントエンドのテスト (Vitest) |
| `npm run test:rust` | バックエンドのテスト (`cargo test`) |
| `npm run test:all` | 両方のテスト |
| `npm run lint:all` | eslint と clippy |
| `npm run format` / `format:check` | 整形する / 整形を確認する (Prettier、`cargo fmt`、markdownlint) |
| `npm run coverage` | カバレッジ。フロントエンドもバックエンドも 100% でなければ失敗する (`cargo-tarpaulin` が要る) |
| `npm run doc` | ドキュメントの生成 (TypeDoc、`cargo doc`) |
| `npm run check` | 整形の確認、静的解析、テスト (CI と同じ) |

`tauri` クレート (`Cargo.lock`) と `@tauri-apps/api` (`package-lock.json`) は、主版と副版をそろえます (違うと `tauri build` が失敗します)。`cargo test` の `test_tauri_crate_and_npm_package_versions_match` が確かめるので、依存を更新するときは、両方を上げます。

`npm run test:rust` と `npm run lint:rust` は、`dist/` を参照するので、先に `npm run build` を実行します。

## ディレクトリ構成

```text
rs-shot/
├── src/                      フロントエンド (React / TypeScript)
│   ├── App.tsx               ボタンと、結果の表示
│   ├── bindings.ts           tauri-specta が作る IPC の型 (手で編集しない)
│   └── services/             tauriApi.ts (IPC の呼び出し)、logForwarder.ts (ログの転送)
├── tests/                    フロントエンドのテスト (src/ と同じ構成)
├── src-tauri/                バックエンド (Rust)
│   ├── src/lib.rs            起動と、IPC コマンド
│   ├── src/platform.rs       OS ごとの違いを、1 つの形にそろえる
│   ├── src/portal.rs         Linux: スクリーンショットのポータル (ashpd)
│   ├── src/macos.rs          macOS: screencapture の呼び出し
│   ├── src/window_list.rs    Windows: ウィンドウの一覧、サムネイル、撮影 (xcap)
│   ├── src/focused.rs        Windows と macOS: 操作中のウィンドウの撮影 (xcap)
│   ├── src/x11.rs            Linux (X11): 操作中のウィンドウの撮影 (x11rb)
│   ├── src/session.rs        Linux: X11 か Wayland かの判定
│   ├── src/tray.rs           常駐: トレイアイコンと、ウィンドウの表示
│   ├── src/shortcut.rs       撮影のキーの登録と、キーを押したときの処理
│   ├── src/hotkey.rs         キーの表記 (`Ctrl+Alt+S`) の解釈
│   ├── src/config.rs         設定ファイル (`config.json`) の読み書き
│   ├── src/model.rs          フロントエンドと受け渡す型
│   ├── src/capture.rs        保存先、ファイル名、保存 (OS に依存しない部分)
│   ├── src/logging.rs        標準エラー出力とログファイルへの出力
│   ├── src/commands/         フロントエンドのログを受けるコマンド
│   ├── tests/                結合テスト (capture、config、hotkey、logging、model、session、tauri の版)
│   ├── tests/unit/           単体テスト (非公開の関数を含む。src/ と同じ構成)
│   ├── capabilities/         Tauri の権限設定
│   └── build.rs              アプリ独自のコマンドの一覧
└── docs/                     文書
```

## IPC

| コマンド | 内容 |
| :--- | :--- |
| `capture_mode()` | ウィンドウを選ぶ方法を返す。`native` (OS が選ぶ画面を出す。Linux と macOS) か、`list` (アプリが一覧を出す。Windows) |
| `capture_window()` | `native` の OS で、このアプリのウィンドウを隠して、OS の画面で撮るウィンドウを選ばせ、画像を保存する。保存したパスを返す (取り消したときは `null`) |
| `list_windows()` | Windows で、撮れるウィンドウの一覧 (`id`、`title`、`appName`、`thumbnail`。縮小した画像の data URL) を返す |
| `capture_window_by_id(id)` | Windows で、指定したウィンドウを撮って、画像を保存する。保存したパスを返す |
| `get_hotkey()` | 撮影のキーの状態 (`hotkey`、`systemManaged`) を返す。Linux の Wayland では、キーをデスクトップが決める (`systemManaged` が真) |
| `set_hotkey(hotkey)` | Windows、macOS、Linux の X11 で、撮影のキーを替えて、設定ファイルに保存する。登録した、正規の表記を返す (登録できないときは、もとのキーに戻して、エラーを返す) |
| `get_startup()` | 起動の設定 (`autostart`、`startHidden`) を返す。`autostart` は、OS に登録してあるか |
| `set_startup(autostart, startHidden)` | 自動起動を OS に登録 (または解除) して、2 つの設定を `config.json` に保存する |
| `log_frontend_message(entries)` | フロントエンドのログを、バックエンドのログへ記録する |

新しいコマンドを足すときは、`#[tauri::command]` の後に `#[specta::specta]` を付けて、`src-tauri/src/lib.rs` の `specta_builder` の `collect_commands!` に登録します。そのあと `npm run bindings:generate` で `src/bindings.ts` を作り直し、`src-tauri/build.rs` の `COMMANDS` と `src-tauri/capabilities/default.json` に足します。作り直しや足し忘れがあると、`cargo test` の `test_specta_builder_bindings_up_to_date` か `test_capabilities_allow_every_command` が失敗します。

常駐のため、ウィンドウを閉じると隠れるだけで、終了はトレイのメニューです (`tray.rs`。トレイを作れなかったときは、閉じると終了します)。自動起動は `tauri-plugin-autostart` で、OS に登録します。ウィンドウは、隠した状態で作り (`tauri.conf.json` の `visible`)、起動の設定とトレイの有無で、`setup` が出すかを決めます。2 つ目の起動は、`tauri-plugin-single-instance` が、動いているほうのウィンドウを出します。撮る間にウィンドウを隠す処理は、もともと隠れているときは、撮ったあとも隠したままにします。

撮影のキーで撮った結果は、イベント `capture-result` (`{ path, error }`) で、フロントエンドへ知らせます。

コマンドと `specta_builder` と `platform.rs` と `shortcut.rs` は、実際の画面と OS の機能が要るので、カバレッジの計測から外しています (`#[cfg(not(tarpaulin_include))]`)。`specta_builder` に関するテスト (`tests/unit/test_lib.rs`) は、`cargo test` だけで動きます。

## OS ごとの違い

ウィンドウを選んで撮る方法は、OS ごとに違います。違いは `platform.rs` に集め、コマンドは、どの OS でも同じ形で登録します (`src/bindings.ts` が、OS によらず同じになるため)。その OS で使えないコマンドは、エラーを返します。

- OS 専用のコードは、`#[cfg(target_os = ...)]` で分けます。依存も、OS ごとに分けています (`ashpd` と `url` は Linux、`xcap` は Windows)。
- OS に依存しない処理 (保存先、ファイル名、`screencapture` の引数、一時ファイルの名前) は、`capture.rs` に置いて、Linux でテストします。
- macOS と Windows のコードは、CI の `check-os` が、ビルド、clippy、テストを確認します。実際の撮影は、手で確認します。

## ログ

- バックエンドは `src-tauri/src/logging.rs` で、標準エラー出力とログファイル (`<データディレクトリ>/rsshot/logs/rsshot.log`。5 MB で世代送り、3 世代) へ出します。場所と見かたは [README.md](../README.md) にあります。
- レベルは、環境変数 `RUST_LOG` で上書きできます (既定は、デバッグ版がデバッグ以上、リリース版が情報以上)。
- フロントエンドは loglevel を使います。`src/services/logForwarder.ts` が、ログを開発者ツールのコンソールに加えて、`log_frontend_message` コマンドでバックエンドへ転送します (機能ごとのロガーの名前は `front/<名前>` になります)。
- 撮った画像の中身は、ログに書きません。書くのは、撮影の開始、保存したパス、取り消し、失敗の理由です。

## GitHub Actions

| ワークフロー | 内容 |
| :--- | :--- |
| `ci.yml` | `main` への push と、すべての PR で実行する。`check` (整形、静的解析、テスト。Linux)、`check-os` (Windows と macOS で、ビルド、clippy、テスト)、`coverage` (100% でなければ失敗)、`deploy-docs` (TypeDoc と `cargo doc` を GitHub Pages に公開。`main` への push だけ) |
| `release.yml` | `v*` のタグの push で、3 OS 向けにビルドして、GitHub Releases にドラフトを作る。手動でも実行できる (成果物は Artifacts) |
| `debug-build.yml` | 手動で実行する。選んだ OS 向けのデバッグ版 (`tauri build --debug`) を作って、Artifacts に置く (14 日で消える) |

`deploy-docs` を動かすには、リポジトリの Settings > Pages で、Source を「GitHub Actions」にします。
