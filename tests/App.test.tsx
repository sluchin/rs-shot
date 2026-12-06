import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { invoke } from "@tauri-apps/api/core";
import App, { describe as describeStatus } from "@/App";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const mockedInvoke = vi.mocked(invoke);

type Handler = (args?: unknown) => unknown;

/** コマンドごとの応答を決める. 決めていないコマンドを呼んだら, 失敗にする. */
function mockBackend(handlers: Record<string, Handler>): void {
  mockedInvoke.mockImplementation(async (command, args) => {
    const handler = handlers[command];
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
  { id: 11, title: "Document", appName: "editor.exe" },
  { id: 22, title: "Browser", appName: "browser.exe" },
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
