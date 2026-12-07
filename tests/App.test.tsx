import { describe, it, expect, vi, beforeEach } from "vitest";
import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { invoke } from "@tauri-apps/api/core";
import App, { describe as describeStatus, hotkeyFromEvent } from "@/App";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

/** `capture-result` イベントの受け取り (テストから結果を送るために, 控える). */
const events = vi.hoisted(() => ({
  callback: null as null | ((event: { payload: unknown }) => void),
  unlisten: vi.fn(),
}));
vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(async (_name: string, callback: (event: unknown) => void) => {
    events.callback = callback as typeof events.callback;
    return events.unlisten;
  }),
}));

const mockedInvoke = vi.mocked(invoke);

const HOTKEY = { hotkey: "Ctrl+Alt+S", systemManaged: false };
const STARTUP = { autostart: false, startHidden: false };

type Handler = (args?: unknown) => unknown;

/** コマンドごとの応答を決める. 決めていないコマンドを呼んだら, 失敗にする. */
function mockBackend(handlers: Record<string, Handler>): void {
  const all: Record<string, Handler> = {
    get_hotkey: () => HOTKEY,
    get_startup: () => STARTUP,
    ...handlers,
  };
  mockedInvoke.mockImplementation(async (command, args) => {
    const handler = all[command];
    if (!handler) {
      throw new Error(`unexpected command: ${command}`);
    }
    return handler(args);
  });
}

/** Linux と macOS (OS が選ぶ画面を出す) のバックエンド. */
function mockNative(capture: Handler): void {
  mockBackend({ capture_mode: () => "native", capture_window: capture });
}

/** Windows (アプリが一覧を出す) のバックエンド. */
function mockList(windows: Handler, capture: Handler = () => ""): void {
  mockBackend({
    capture_mode: () => "list",
    list_windows: windows,
    capture_window_by_id: capture,
  });
}

const WINDOWS = [
  {
    id: 11,
    title: "Document",
    appName: "editor.exe",
    thumbnail: "data:image/png;base64,AA",
  },
  { id: 22, title: "Browser", appName: "browser.exe", thumbnail: null },
];

describe("App (OS が選ぶ画面)", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("正常系: 最初は, ウィンドウを選ぶように案内すること", async () => {
    mockNative(() => null);
    render(<App />);
    expect(screen.getByRole("status")).toHaveTextContent(
      "次の画面で選んでください",
    );
    expect(
      await screen.findByRole("button", { name: "ウィンドウを撮る" }),
    ).toBeInTheDocument();
    expect(mockedInvoke).toHaveBeenCalledWith("capture_mode");
  });

  it("正常系: 撮ったら, 保存したパスを表示すること", async () => {
    mockNative(() => "/home/u/Pictures/Screenshots/rs-shot.png");
    render(<App />);
    await userEvent.click(
      screen.getByRole("button", { name: "ウィンドウを撮る" }),
    );
    expect(mockedInvoke).toHaveBeenCalledWith("capture_window");
    expect(
      await screen.findByText(/保存しました: .*rs-shot\.png/),
    ).toBeInTheDocument();
  });

  it("正常系: 取り消したら, 取り消したことを表示すること", async () => {
    mockNative(() => null);
    render(<App />);
    await userEvent.click(
      screen.getByRole("button", { name: "ウィンドウを撮る" }),
    );
    expect(await screen.findByText("取り消しました.")).toBeInTheDocument();
  });

  it("異常系: 失敗したら, エラーの内容を表示すること", async () => {
    mockNative(() => {
      throw "Screenshot portal failed";
    });
    render(<App />);
    await userEvent.click(
      screen.getByRole("button", { name: "ウィンドウを撮る" }),
    );
    expect(
      await screen.findByText("撮れませんでした: Screenshot portal failed"),
    ).toBeInTheDocument();
  });

  it("正常系: 撮っている間は, ボタンを押せないこと", async () => {
    let finish: (value: string | null) => void = () => {};
    mockNative(() => new Promise((resolve) => (finish = resolve)));
    render(<App />);
    const button = screen.getByRole("button", { name: "ウィンドウを撮る" });
    await userEvent.click(button);
    expect(button).toBeDisabled();
    expect(screen.getByRole("status")).toHaveTextContent("選んでいます");
    finish(null);
    expect(await screen.findByText("取り消しました.")).toBeInTheDocument();
  });

  it("異常系: 選ぶ方法を取れなかったら, エラーを表示すること", async () => {
    mockBackend({
      capture_mode: () => {
        throw "no backend";
      },
    });
    render(<App />);
    expect(
      await screen.findByText("撮れませんでした: no backend"),
    ).toBeInTheDocument();
  });
});

describe("App (アプリの一覧から選ぶ)", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("正常系: ボタンが「ウィンドウを選ぶ」になり, 一覧を出すと案内すること", async () => {
    mockList(() => WINDOWS);
    render(<App />);
    expect(
      await screen.findByRole("button", { name: "ウィンドウを選ぶ" }),
    ).toBeInTheDocument();
    expect(screen.getByRole("status")).toHaveTextContent("一覧を出します");
  });

  it("正常系: 押すと, 撮れるウィンドウの一覧を出すこと", async () => {
    mockList(() => WINDOWS);
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: "ウィンドウを選ぶ" }),
    );
    expect(mockedInvoke).toHaveBeenCalledWith("list_windows");
    expect(await screen.findByText("Document")).toBeInTheDocument();
    expect(screen.getByText("browser.exe")).toBeInTheDocument();
    // 画像があるウィンドウは画像を出し, ないウィンドウは「画像なし」を出す.
    expect(document.querySelector("img.window-thumbnail")).toHaveAttribute(
      "src",
      "data:image/png;base64,AA",
    );
    expect(screen.getAllByText("画像なし")).toHaveLength(1);
    expect(screen.getByRole("status")).toHaveTextContent("一覧から選んで");
    expect(
      screen.getByRole("button", { name: "ウィンドウを選ぶ" }),
    ).toBeDisabled();
  });

  it("正常系: 一覧から選ぶと, そのウィンドウを撮って, 保存したパスを表示すること", async () => {
    mockList(
      () => WINDOWS,
      () => "C:\\Pictures\\Screenshots\\rs-shot.png",
    );
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: "ウィンドウを選ぶ" }),
    );
    await userEvent.click(await screen.findByText("Browser"));
    expect(mockedInvoke).toHaveBeenCalledWith("capture_window_by_id", {
      id: 22,
    });
    expect(
      await screen.findByText(/保存しました: .*rs-shot\.png/),
    ).toBeInTheDocument();
    expect(screen.queryByText("Document")).toBeNull();
  });

  it("異常系: 撮れなかったら, エラーの内容を表示すること", async () => {
    mockList(
      () => WINDOWS,
      () => {
        throw "The window 11 was not found";
      },
    );
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: "ウィンドウを選ぶ" }),
    );
    await userEvent.click(await screen.findByText("Document"));
    expect(
      await screen.findByText("撮れませんでした: The window 11 was not found"),
    ).toBeInTheDocument();
  });

  it("境界: 撮れるウィンドウがなければ, その旨を表示すること", async () => {
    mockList(() => []);
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: "ウィンドウを選ぶ" }),
    );
    expect(
      await screen.findByText("撮れるウィンドウがありません."),
    ).toBeInTheDocument();
  });

  it("正常系: 「やめる」を押すと, 取り消して, もう一度ボタンを押せること", async () => {
    mockList(() => WINDOWS);
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: "ウィンドウを選ぶ" }),
    );
    await userEvent.click(
      await screen.findByRole("button", { name: "やめる" }),
    );
    expect(screen.getByText("取り消しました.")).toBeInTheDocument();
    expect(screen.queryByText("Document")).toBeNull();
    expect(
      screen.getByRole("button", { name: "ウィンドウを選ぶ" }),
    ).toBeEnabled();
  });

  it("異常系: 一覧を取れなかったら, エラーの内容を表示すること", async () => {
    mockList(() => {
      throw "enumeration failed";
    });
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: "ウィンドウを選ぶ" }),
    );
    expect(
      await screen.findByText("撮れませんでした: enumeration failed"),
    ).toBeInTheDocument();
  });
});

describe("describe", () => {
  it("正常系: 状態ごとの文を返すこと", () => {
    expect(describeStatus({ kind: "busy" })).toContain("選んでいます");
    expect(describeStatus({ kind: "cancelled" })).toBe("取り消しました.");
    expect(describeStatus({ kind: "idle" }, "list")).toContain("一覧");
  });
});

describe("hotkeyFromEvent", () => {
  const base = {
    ctrlKey: false,
    altKey: false,
    shiftKey: false,
    metaKey: false,
  };

  it("正常系: 修飾キーとキーを, 表記にすること", () => {
    expect(
      hotkeyFromEvent({ ...base, code: "KeyS", ctrlKey: true, altKey: true }),
    ).toBe("Ctrl+Alt+S");
    expect(hotkeyFromEvent({ ...base, code: "Digit1", metaKey: true })).toBe(
      "Super+1",
    );
    expect(hotkeyFromEvent({ ...base, code: "F12", shiftKey: true })).toBe(
      "Shift+F12",
    );
    expect(hotkeyFromEvent({ ...base, code: "ArrowUp", altKey: true })).toBe(
      "Alt+Up",
    );
    expect(
      hotkeyFromEvent({ ...base, code: "BracketLeft", altKey: true }),
    ).toBe("Alt+BracketLeft");
  });

  it("境界: 修飾キーだけ, 対応しないキー, 修飾キーなしの Tab は null", () => {
    expect(hotkeyFromEvent({ ...base, code: "ControlLeft" })).toBeNull();
    expect(hotkeyFromEvent({ ...base, code: "Escape" })).toBeNull();
    expect(hotkeyFromEvent({ ...base, code: "Tab" })).toBeNull();
    expect(hotkeyFromEvent({ ...base, code: "Tab", altKey: true })).toBe(
      "Alt+Tab",
    );
  });
});

describe("App (撮影のキー)", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    events.callback = null;
  });

  /** イベントの受け取りが登録されるのを待って, 結果を送る. */
  async function sendResult(payload: unknown): Promise<void> {
    await waitFor(() => expect(events.callback).not.toBeNull());
    act(() => events.callback?.({ payload }));
  }

  it("正常系: 撮影のキーを, 入力欄に出すこと", async () => {
    mockNative(() => null);
    render(<App />);
    expect(await screen.findByLabelText("撮影のキー")).toHaveValue(
      "Ctrl+Alt+S",
    );
    expect(mockedInvoke).toHaveBeenCalledWith("get_hotkey");
    expect(screen.getByRole("button", { name: "設定" })).toBeDisabled();
  });

  it("正常系: キーを書き換えて設定すると, 正規の表記で保存されること", async () => {
    mockBackend({
      capture_mode: () => "native",
      set_hotkey: () => "Ctrl+Shift+F9",
    });
    render(<App />);
    const input = await screen.findByLabelText("撮影のキー");
    await userEvent.click(input);
    fireEvent.keyDown(input, {
      code: "F9",
      ctrlKey: true,
      shiftKey: true,
    });
    await userEvent.click(screen.getByRole("button", { name: "設定" }));
    expect(mockedInvoke).toHaveBeenCalledWith("set_hotkey", {
      hotkey: "Ctrl+Shift+F9",
    });
    await waitFor(() => expect(input).toHaveValue("Ctrl+Shift+F9"));
    expect(screen.getByRole("button", { name: "設定" })).toBeDisabled();
  });

  it("異常系: キーを設定できなかったら, エラーを表示すること", async () => {
    mockBackend({
      capture_mode: () => "native",
      set_hotkey: () => {
        throw "Could not register Ctrl+Alt+X";
      },
    });
    render(<App />);
    const input = await screen.findByLabelText("撮影のキー");
    await userEvent.click(input);
    await userEvent.keyboard("{Control>}{Alt>}x{/Alt}{/Control}");
    await userEvent.click(screen.getByRole("button", { name: "設定" }));
    expect(
      await screen.findByText(
        "撮れませんでした: Could not register Ctrl+Alt+X",
      ),
    ).toBeInTheDocument();
  });

  it("正常系: デスクトップがキーを決める OS では, 表示だけをすること", async () => {
    mockBackend({
      capture_mode: () => "native",
      get_hotkey: () => ({ hotkey: "Ctrl+Alt+S", systemManaged: true }),
    });
    render(<App />);
    expect(await screen.findByText("Ctrl+Alt+S")).toBeInTheDocument();
    expect(screen.queryByLabelText("撮影のキー")).not.toBeInTheDocument();
  });

  it("異常系: キーの状態を取れなくても, 画面は使えること", async () => {
    mockBackend({
      capture_mode: () => "native",
      get_hotkey: () => {
        throw "no hotkey";
      },
    });
    render(<App />);
    expect(
      await screen.findByRole("button", { name: "ウィンドウを撮る" }),
    ).toBeInTheDocument();
    expect(screen.queryByLabelText("撮影のキー")).not.toBeInTheDocument();
  });

  it("正常系: キーで撮った結果 (保存, 取り消し, 失敗) を表示すること", async () => {
    mockNative(() => null);
    render(<App />);
    await sendResult({ path: "/p/key.png", error: null });
    expect(
      await screen.findByText("保存しました: /p/key.png"),
    ).toBeInTheDocument();
    await sendResult({ path: null, error: null });
    expect(await screen.findByText("取り消しました.")).toBeInTheDocument();
    await sendResult({ path: null, error: "no focused window" });
    expect(
      await screen.findByText("撮れませんでした: no focused window"),
    ).toBeInTheDocument();
  });

  it("正常系: 画面を閉じたら, 結果の受け取りをやめること", async () => {
    mockNative(() => null);
    const { unmount } = render(<App />);
    await waitFor(() => expect(events.callback).not.toBeNull());
    unmount();
    await waitFor(() => expect(events.unlisten).toHaveBeenCalled());
  });
});

describe("App (起動の設定)", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("正常系: 自動起動と, 隠して始める設定を, チェックボックスに出すこと", async () => {
    mockBackend({
      capture_mode: () => "native",
      get_startup: () => ({ autostart: true, startHidden: false }),
    });
    render(<App />);
    expect(await screen.findByLabelText("ログイン時に起動する")).toBeChecked();
    expect(screen.getByLabelText("起動時にウィンドウを隠す")).not.toBeChecked();
  });

  it("正常系: チェックを替えると, 2 つの設定をまとめて保存すること", async () => {
    mockBackend({ capture_mode: () => "native", set_startup: () => null });
    render(<App />);
    await userEvent.click(
      await screen.findByLabelText("起動時にウィンドウを隠す"),
    );
    expect(mockedInvoke).toHaveBeenCalledWith("set_startup", {
      autostart: false,
      startHidden: true,
    });
    await waitFor(() =>
      expect(screen.getByLabelText("起動時にウィンドウを隠す")).toBeChecked(),
    );
    await userEvent.click(screen.getByLabelText("ログイン時に起動する"));
    expect(mockedInvoke).toHaveBeenCalledWith("set_startup", {
      autostart: true,
      startHidden: true,
    });
  });

  it("異常系: 保存できなかったら, チェックを戻して, エラーを表示すること", async () => {
    mockBackend({
      capture_mode: () => "native",
      set_startup: () => {
        throw "Could not change the autostart";
      },
    });
    render(<App />);
    await userEvent.click(await screen.findByLabelText("ログイン時に起動する"));
    expect(
      await screen.findByText(
        "撮れませんでした: Could not change the autostart",
      ),
    ).toBeInTheDocument();
    expect(screen.getByLabelText("ログイン時に起動する")).not.toBeChecked();
  });

  it("異常系: 設定を取れなくても, 画面は使えること", async () => {
    mockBackend({
      capture_mode: () => "native",
      get_startup: () => {
        throw "no startup";
      },
    });
    render(<App />);
    expect(
      await screen.findByRole("button", { name: "ウィンドウを撮る" }),
    ).toBeInTheDocument();
    expect(
      screen.queryByLabelText("ログイン時に起動する"),
    ).not.toBeInTheDocument();
  });
});
