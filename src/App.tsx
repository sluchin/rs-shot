import { useEffect, useState, type ReactElement } from "react";
import log from "loglevel";
import {
  captureMode,
  captureWindow,
  captureWindowById,
  getHotkey,
  listWindows,
  onCaptureResult,
  setHotkey,
  type CaptureMode,
  type HotkeyInfo,
  type WindowInfo,
} from "@/services/tauriApi";

/**
 * 撮影の状態.
 *
 * - `idle`: まだ撮っていない.
 * - `busy`: 撮っている (ウィンドウを選んでいる, または一覧を取っている).
 * - `choosing`: 撮るウィンドウを, アプリの一覧から選んでいる (`windows` は選べるウィンドウ. Windows).
 * - `saved`: 保存した (`message` は保存したパス).
 * - `cancelled`: 利用者が取り消した.
 * - `error`: 失敗した (`message` はエラーの内容).
 */
export type CaptureStatus =
  | { kind: "idle" }
  | { kind: "busy" }
  | { kind: "choosing"; windows: WindowInfo[] }
  | { kind: "saved"; message: string }
  | { kind: "cancelled" }
  | { kind: "error"; message: string };

/**
 * ウィンドウを選んで撮るボタンと, 結果を表示する画面.
 *
 * ウィンドウを選ぶ方法は OS によって違う. Linux と macOS は, OS が選ぶ画面を出す. Windows は, 標準の
 * 選ぶ画面が無いので, 撮れるウィンドウの一覧を出して選ばせる.
 *
 * @returns 画面.
 */
export default function App(): ReactElement {
  const [mode, setMode] = useState<CaptureMode>("native");
  const [status, setStatus] = useState<CaptureStatus>({ kind: "idle" });
  const [hotkey, setHotkeyInfo] = useState<HotkeyInfo | null>(null);

  useEffect(() => {
    getHotkey()
      .then(setHotkeyInfo)
      .catch((e) => log.error("get_hotkey failed", e));
  }, []);

  // 撮影のキーで撮った結果を, 画面に出す.
  useEffect(() => {
    const unlisten = onCaptureResult((result) => {
      if (result.error !== null) {
        setStatus({ kind: "error", message: result.error });
      } else if (result.path !== null) {
        setStatus({ kind: "saved", message: result.path });
      } else {
        setStatus({ kind: "cancelled" });
      }
    });
    return () => {
      unlisten.then((stop) => stop());
    };
  }, []);

  useEffect(() => {
    captureMode()
      .then(setMode)
      .catch((e) => {
        log.error("capture_mode failed", e);
        setStatus({ kind: "error", message: String(e) });
      });
  }, []);

  /** 撮る処理を実行して, 結果を状態にする. 保存したパスが `null` なら, 取り消し. */
  const run = async (task: () => Promise<string | null>): Promise<void> => {
    setStatus({ kind: "busy" });
    try {
      const saved = await task();
      setStatus(
        saved === null
          ? { kind: "cancelled" }
          : { kind: "saved", message: saved },
      );
    } catch (e) {
      log.error("capture failed", e);
      setStatus({ kind: "error", message: String(e) });
    }
  };

  /** ボタンを押したとき. OS が選ぶ画面を出すか, ウィンドウの一覧を出す. */
  const start = async (): Promise<void> => {
    if (mode === "native") {
      await run(captureWindow);
      return;
    }
    setStatus({ kind: "busy" });
    try {
      setStatus({ kind: "choosing", windows: await listWindows() });
    } catch (e) {
      log.error("list_windows failed", e);
      setStatus({ kind: "error", message: String(e) });
    }
  };

  return (
    <main className="app">
      {hotkey !== null && (
        <HotkeySetting
          info={hotkey}
          onChange={setHotkeyInfo}
          onError={(message) => setStatus({ kind: "error", message })}
        />
      )}
      <button
        type="button"
        onClick={start}
        disabled={status.kind === "busy" || status.kind === "choosing"}
      >
        {mode === "native" ? "ウィンドウを撮る" : "ウィンドウを選ぶ"}
      </button>
      {status.kind === "choosing" && (
        <WindowList
          windows={status.windows}
          onSelect={(id) => run(() => captureWindowById(id))}
          onCancel={() => setStatus({ kind: "cancelled" })}
        />
      )}
      <p className={`status status-${status.kind}`} role="status">
        {describe(status, mode)}
      </p>
    </main>
  );
}

/** {@link HotkeySetting} のプロパティ. */
interface HotkeySettingProps {
  /** 撮影のキーの状態. */
  info: HotkeyInfo;
  /** キーを替えたとき. */
  onChange: (info: HotkeyInfo) => void;
  /** キーを替えられなかったとき (理由). */
  onError: (message: string) => void;
}

/**
 * 撮影のキーの表示と, 設定.
 *
 * このキーを押すと, 操作中のウィンドウを撮る (Linux は, 撮るウィンドウを選ぶ画面を出す).
 * Linux では, キーをデスクトップが決めるので, 表示だけをする.
 *
 * @param props - プロパティ.
 * @returns 表示と設定の欄.
 */
function HotkeySetting({
  info,
  onChange,
  onError,
}: HotkeySettingProps): ReactElement {
  const [draft, setDraft] = useState(info.hotkey);

  if (info.systemManaged) {
    return (
      <p className="hotkey">
        撮影のキー: <kbd>{info.hotkey}</kbd> (デスクトップの設定で変えられます)
      </p>
    );
  }

  const save = async (): Promise<void> => {
    try {
      const saved = await setHotkey(draft);
      setDraft(saved);
      onChange({ ...info, hotkey: saved });
    } catch (e) {
      log.error("set_hotkey failed", e);
      onError(String(e));
    }
  };

  return (
    <div className="hotkey">
      <label>
        撮影のキー
        <input
          type="text"
          value={draft}
          onChange={(event) => setDraft(event.target.value)}
        />
      </label>
      <button type="button" onClick={save} disabled={draft === info.hotkey}>
        設定
      </button>
    </div>
  );
}

/** {@link WindowList} のプロパティ. */
interface WindowListProps {
  /** 選べるウィンドウ. */
  windows: WindowInfo[];
  /** ウィンドウを選んだとき. */
  onSelect: (id: number) => void;
  /** 選ぶのをやめたとき. */
  onCancel: () => void;
}

/**
 * 撮るウィンドウを選ぶ一覧.
 *
 * @param props - プロパティ.
 * @returns 一覧.
 */
function WindowList({
  windows,
  onSelect,
  onCancel,
}: WindowListProps): ReactElement {
  return (
    <div className="window-picker">
      {windows.length === 0 ? (
        <p className="window-empty">撮れるウィンドウがありません.</p>
      ) : (
        <ul className="window-list">
          {windows.map((window) => (
            <li key={window.id}>
              <button
                type="button"
                className="window-item"
                onClick={() => onSelect(window.id)}
              >
                <span className="window-title">{window.title}</span>
                <span className="window-app">{window.appName}</span>
              </button>
            </li>
          ))}
        </ul>
      )}
      <button type="button" className="secondary" onClick={onCancel}>
        やめる
      </button>
    </div>
  );
}

/**
 * 撮影の状態を, 表示する文にします.
 *
 * @param status - 撮影の状態.
 * @param mode - ウィンドウを選ぶ方法 (最初の案内の文が変わる).
 * @returns 表示する文.
 */
export function describe(
  status: CaptureStatus,
  mode: CaptureMode = "native",
): string {
  switch (status.kind) {
    case "idle":
      return mode === "native"
        ? "撮るウィンドウを, 次の画面で選んでください."
        : "ボタンを押すと, 撮れるウィンドウの一覧を出します.";
    case "busy":
      return "ウィンドウを選んでいます…";
    case "choosing":
      return "撮るウィンドウを, 一覧から選んでください.";
    case "saved":
      return `保存しました: ${status.message}`;
    case "cancelled":
      return "取り消しました.";
    case "error":
      return `撮れませんでした: ${status.message}`;
  }
}
