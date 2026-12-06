import { commands, type FrontendLogEntry } from "@/bindings";

export type {
  CaptureMode,
  FrontendLogEntry,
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
