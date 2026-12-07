# rs-shot

選んだウィンドウのスクリーンショットを撮って保存する、小さなデスクトップアプリです。Linux、macOS、Windows で動きます。Tauri v2 (バックエンドは Rust、フロントエンドは React / TypeScript / Vite) で作っています。

## 使い方

### 撮影のキー

基本の使い方は、撮影のキーを押して、操作中のウィンドウを撮ることです。rs-shot は、ウィンドウを隠していても (または、ほかのアプリを操作していても)、キーを受けます。

| OS | キーを押したとき | キーを決める方法 |
| :----------------------------- | :--------------------------------- | :----------------------------------------------------------------------------------------------- |
| Windows、macOS、Linux (X11) | 操作中のウィンドウを、そのまま撮る | アプリの `撮影のキー` の欄でキーを押して、`設定` を押す (既定は `Ctrl+Alt+S`) |
| Linux (Wayland。GNOME 48 以降) | 撮るウィンドウを選ぶ画面を出す | 初回に、GNOME が確認の画面を出す。変えるときは、GNOME の設定の「キーボード」の「ショートカット」 |

- キーは、`Ctrl+Alt+S` の形に書きます。修飾キーは `Ctrl`、`Alt` (macOS は Option)、`Shift`、`Super` (Windows キー、macOS は Command) で、`Shift` 以外を 1 つ以上付けます。キーは、英字、数字、`F1` から `F24`、`Space`、`Enter`、`Tab`、`Home`、`End`、`PageUp`、`PageDown`、`Insert`、`Delete`、矢印、記号のキーです。記号のキーは、キーの位置で決まるので、`Alt+@` (JIS 配列の `@` のキー) は、`Alt+BracketLeft` と表示します (US 配列では `[` のキーです)。他の記号は、`Minus`、`Equal`、`BracketRight`、`Semicolon`、`Quote`、`Comma`、`Period`、`Slash`、`Backslash`、`Backquote` です。
- 設定は、設定ファイルに保存します (Linux は `~/.config/rsshot/config.json`、macOS は `~/Library/Application Support/rsshot/config.json`、Windows は `%APPDATA%\rsshot\config.json`)。
- Linux の Wayland では、アプリが操作中のウィンドウを知れないので、キーを押すと、選ぶ画面を出します。GNOME 48 より前のバージョンでは、キーを使えません。ボタンで撮れます。X11 のセッションでは、Windows と同じに、操作中のウィンドウを直接撮れます。
- ほかのアプリが同じキーを使っているときは、登録できません。別のキーに替えます。

### 常駐

rs-shot は、常駐するアプリです。ウィンドウを閉じても終了せず、トレイ (通知領域、メニューバー) に残って、撮影のキーを受け続けます。

- トレイのアイコンを左クリックすると、ウィンドウを開きます。右クリックのメニューは、`ウィンドウを開く` と `終了` です。終了するには、メニューの `終了` を選びます。
- 2 つ目を起動すると、動いているほうのウィンドウを開きます。
- 隠れているときに、キー (Wayland は選ぶ画面) で撮っても、ウィンドウは出ません。撮った結果は、ウィンドウを開くと見えます。
- Linux の GNOME は、標準ではトレイのアイコンを出しません。AppIndicator の拡張機能 (Ubuntu は、標準で有効) が要ります。トレイのアイコンを作れないときは、ウィンドウを閉じると終了します。
- アプリの画面の `ログイン時に起動する` で、ログインしたときの自動起動を設定します (Windows はレジストリ、macOS は LaunchAgent、Linux は `~/.config/autostart` に登録します)。
- `起動時にウィンドウを隠す` を付けると、起動したとき、ウィンドウを出さずに、トレイに残ります。自動起動と組み合わせると、ログインしたあと、画面に何も出さずに、撮影のキーを受けられます。トレイのアイコンを作れないときは、隠さずに、ウィンドウを出します。
- 設定は、設定ファイル (`config.json`) の `autostart` と `startHidden` に保存します。

### ボタンで撮る

Linux と macOS では、OS が撮るウィンドウを選ぶ画面を出します。Windows には標準の画面が無いので、アプリが撮れるウィンドウの一覧を、画像つきで出します。

### Linux と macOS

1. `ウィンドウを撮る` を押します。
2. OS の撮影の画面が出るので、撮るウィンドウを選びます。
   - Linux (GNOME): 撮影の画面で「ウィンドウ」を選んでから、ウィンドウをクリックします。
   - macOS: カーソルがカメラの形になるので、ウィンドウの上でクリックします。
3. 画像を保存します。

### Windows

1. `ウィンドウを選ぶ` を押します。
2. 撮れるウィンドウの一覧が、縮小した画像 (サムネイル) つきで出るので、撮るウィンドウを選びます。一覧には、最小化したウィンドウ、タイトルのないウィンドウ、このアプリのウィンドウを出しません。
3. 画像を保存します。

画像は PNG で、ピクチャのディレクトリの `Screenshots` に、`rs-shot-YYYYMMDD-HHMMSS.png` の名前で保存します。同じ名前のファイルがあれば、`-1` などの番号を付けます。Linux では、ピクチャのディレクトリが `xdg-user-dirs` の設定に従います。

撮る間は rs-shot のウィンドウを隠します。撮影の画面で取り消すと、何も保存しません。

## 仕組みと、動く環境

| OS | 撮る方法 | 必要なもの |
| :--------------------- | :--------------------------------------------------------------------------------------------------------------------------------------------------- | :----------------------------------------------- |
| Linux (Wayland と X11) | [xdg-desktop-portal](https://flatpak.github.io/xdg-desktop-portal/) のスクリーンショットのポータル (Rust の [ashpd](https://crates.io/crates/ashpd)) | ポータルの実装 (`xdg-desktop-portal-gnome` など) |
| macOS | 標準の `screencapture -i -w`。キーでは、`xcap` で、操作中のウィンドウを撮る | 初回に、「画面収録」の許可 |
| Windows | [xcap](https://crates.io/crates/xcap) で、ウィンドウの一覧と画像を取り、選んだウィンドウを撮る。キーでは、操作中のウィンドウを撮る | なし |

- Linux の Wayland では、ほかのウィンドウの画像をアプリが直接は読めないので、ポータルに頼みます。撮影の画面の見た目と、ウィンドウを選べるかどうかは、デスクトップによって違います。
- macOS では、初回の撮影のときに、「画面収録」の許可を求められます。許可したあと、アプリを開き直します。許可がないと、画像ができないので、「取り消しました」と表示します。
- Windows では、ほかのウィンドウに隠れたウィンドウや、一部のアプリ (ハードウェアの支援で描くものなど) は、黒く撮れることがあります。
- 開発している環境は Ubuntu (GNOME Shell 50、Wayland) です。Windows と macOS は、CI でビルドとテストを確認する設定です (`check-os`)。実機での撮影は、確認できていません。

## ログ

ログは、標準エラー出力と、ログファイルの両方に出ます。

| OS | ログファイル |
| :------ | :----------------------------------------------------- |
| Linux | `~/.local/share/rsshot/logs/rsshot.log` |
| macOS | `~/Library/Application Support/rsshot/logs/rsshot.log` |
| Windows | `%LOCALAPPDATA%\rsshot\logs\rsshot.log` |

- 1 ファイルが 5 MB を超えると、世代を送ります (`rsshot.log.1` から `.3` まで残します)。
- デバッグ版 (`npm run tauri:dev`) はデバッグ以上、リリース版は情報以上を出します。環境変数 `RUST_LOG` で、レベルを変えられます (例: `RUST_LOG=debug`)。
- 撮影の開始、保存したパス、取り消し、失敗の理由を残します。撮った画像の中身は、書きません。

## インストール

[リリース](https://github.com/sluchin/rs-shot/releases) から、OS に合うファイルをダウンロードします。

| OS | ファイル |
| :------ | :----------------------------------------------------------------------- |
| Linux | `.deb`、`.rpm`、`.AppImage` |
| Windows | `_x64-setup.exe`、`.msi`、`_windows_x64_portable.zip` (インストール不要) |
| macOS | `.dmg` (Apple シリコンと Intel の両方) |

アプリは、署名と公証をしていません。そのため、初回の起動で、OS が警告を出します。次の手順で、起動できます。

- Windows: 「WindowsによってPCが保護されました」と出たら、「詳細情報」を押して、「実行」を押します。
- macOS: 「開発元を確認できません」と出たら、アプリを右クリックして、「開く」を選びます。それでも開けないときは、次のコマンドで、隔離の属性を外します。

  ```bash
  xattr -dr com.apple.quarantine /Applications/rs-shot.app
  ```

- Linux: 警告は出ません。`.AppImage` は、実行権限を付けます (`chmod +x rs-shot_*.AppImage`)。

## 開発

必要なもの: Node.js 20 以上、Rust (stable)、OS ごとの Tauri の依存 ([Tauri の前提条件](https://tauri.app/start/prerequisites/)。Linux は `libwebkit2gtk-4.1-dev` など)。

```bash
npm install
npm run tauri:dev     # 開発用に起動する
npm run check         # 整形の確認, eslint, clippy, vitest, cargo test
npm run coverage      # カバレッジ (フロントエンドとバックエンド. 100% を下回ると失敗する)
npm run bindings:generate  # Rust のコマンドから、src/bindings.ts を作り直す
npm run doc           # ドキュメントを作る (TypeDoc と cargo doc)
npm run tauri:build   # その OS 向けのパッケージを作る
```

開発環境の構築、IPC、GitHub Actions の詳細は、[docs/setup.md](docs/setup.md) にあります。今後の予定は、[TODO.md](TODO.md) にあります。

## ライセンス

[GPL-3.0-or-later](LICENSE)
