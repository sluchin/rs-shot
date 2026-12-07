import { listen } from "@tauri-apps/api/event";
import { commands, type FrontendLogEntry } from "@/bindings";

export type {
  CaptureMode,
  FrontendLogEntry,
  HotkeyInfo,
  StartupSettings,
  LogLevel,
  WindowInfo,
} from "@/bindings";

/**
 * ウィンドウを選ぶ方法を返す (OS によって違う).
 *
 * @returns OS が選ぶ画面を出すなら `native`. アプリが一覧を出すなら `list` (Windows).
 */
export function captureMode(): Promise<"native" | "list"> {
  return commands.captureMode();
}

/**
 * OS が出す画面でウィンドウを選んで撮り, ピクチャの `Screenshots` に保存する (Linux と macOS).
 *
 * @returns 保存したファイルのパス. 利用者が取り消したときは, `null`.
 */
export function captureWindow(): Promise<string | null> {
  return commands.captureWindow();
}

/**
 * 撮影のキーの状態を返す.
 *
 * @returns 撮影のキー. `systemManaged` が真なら, アプリからは変えられない (Linux).
 */
export function getHotkey(): Promise<{
  hotkey: string;
  systemManaged: boolean;
}> {
  return commands.getHotkey();
}

/**
 * 撮影のキーを替えて, 設定に保存する (Windows と macOS).
 *
 * @param hotkey - 新しいキー (`Ctrl+Alt+S` の形).
 * @returns 登録した, 正規の表記.
 */
export function setHotkey(hotkey: string): Promise<string> {
  return commands.setHotkey(hotkey);
}

/**
 * 起動に関する設定を返す.
 *
 * @returns ログイン時の自動起動 (OS に登録してあるか) と, 起動時にウィンドウを隠すか.
 */
export function getStartup(): Promise<{
  autostart: boolean;
  startHidden: boolean;
}> {
  return commands.getStartup();
}

/**
 * 起動に関する設定を替えて, 保存する. 自動起動は, OS に登録 (または解除) する.
 *
 * @param autostart - ログイン時に, 自動で起動するか.
 * @param startHidden - 起動したとき, ウィンドウを隠すか.
 */
export async function setStartup(
  autostart: boolean,
  startHidden: boolean,
): Promise<void> {
  await commands.setStartup(autostart, startHidden);
}

/** 撮影のキーで撮った結果. */
export interface CaptureResult {
  /** 保存したファイルのパス. 取り消したとき, または失敗したときは `null`. */
  path: string | null;
  /** 失敗の理由. 失敗していなければ `null`. */
  error: string | null;
}

/**
 * 撮影のキーで撮った結果を, 受け取る.
 *
 * @param callback - 結果を受け取る関数.
 * @returns 受け取りをやめる関数.
 */
export function onCaptureResult(
  callback: (result: CaptureResult) => void,
): Promise<() => void> {
  return listen<CaptureResult>("capture-result", (event) =>
    callback(event.payload),
  );
}

/**
 * 撮れるウィンドウの一覧を返す (Windows).
 *
 * @returns ウィンドウの一覧.
 */
export function listWindows(): Promise<
  { id: number; title: string; appName: string }[]
> {
  return commands.listWindows();
}

/**
 * 指定したウィンドウを撮って, ピクチャの `Screenshots` に保存する (Windows).
 *
 * @param id - ウィンドウの ID (`listWindows` が返したもの).
 * @returns 保存したファイルのパス.
 */
export function captureWindowById(id: number): Promise<string> {
  return commands.captureWindowById(id);
}

/**
 * フロントエンドのログを, バックエンドのログ (標準エラー出力とログファイル) へ記録する.
 *
 * @param entries - ログ (古い順).
 */
export async function logFrontendMessage(
  entries: FrontendLogEntry[],
): Promise<void> {
  await commands.logFrontendMessage(entries);
}
