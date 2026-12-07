import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  captureMode,
  captureWindow,
  captureWindowById,
  getHotkey,
  getStartup,
  listWindows,
  onCaptureResult,
  setHotkey,
  setStartup,
  logFrontendMessage,
} from "@/services/tauriApi";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn() }));

const mockedInvoke = vi.mocked(invoke);

describe("tauriApi", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("正常系: captureWindow は capture_window を呼び, 保存したパスを返すこと", async () => {
    mockedInvoke.mockResolvedValue("/p/a.png");
    await expect(captureWindow()).resolves.toBe("/p/a.png");
    expect(mockedInvoke).toHaveBeenCalledWith("capture_window");
  });

  it("正常系: 取り消したときは, null を返すこと", async () => {
    mockedInvoke.mockResolvedValue(null);
    await expect(captureWindow()).resolves.toBeNull();
  });

  it("正常系: captureMode は capture_mode を呼び, 選ぶ方法を返すこと", async () => {
    mockedInvoke.mockResolvedValue("list");
    await expect(captureMode()).resolves.toBe("list");
    expect(mockedInvoke).toHaveBeenCalledWith("capture_mode");
  });

  it("正常系: listWindows は list_windows を呼び, 一覧を返すこと", async () => {
    const windows = [{ id: 1, title: "t", appName: "a", thumbnail: null }];
    mockedInvoke.mockResolvedValue(windows);
    await expect(listWindows()).resolves.toEqual(windows);
    expect(mockedInvoke).toHaveBeenCalledWith("list_windows");
  });

  it("正常系: getHotkey は get_hotkey を呼び, 状態を返すこと", async () => {
    const info = { hotkey: "Ctrl+Alt+S", systemManaged: false };
    mockedInvoke.mockResolvedValue(info);
    await expect(getHotkey()).resolves.toEqual(info);
    expect(mockedInvoke).toHaveBeenCalledWith("get_hotkey");
  });

  it("正常系: setHotkey は表記を渡して, 正規の表記を返すこと", async () => {
    mockedInvoke.mockResolvedValue("Ctrl+Alt+S");
    await expect(setHotkey("ctrl+alt+s")).resolves.toBe("Ctrl+Alt+S");
    expect(mockedInvoke).toHaveBeenCalledWith("set_hotkey", {
      hotkey: "ctrl+alt+s",
    });
  });

  it("正常系: onCaptureResult はイベントの中身を渡し, 受け取りをやめる関数を返すこと", async () => {
    const stop = vi.fn();
    vi.mocked(listen).mockResolvedValue(stop);
    const callback = vi.fn();
    await expect(onCaptureResult(callback)).resolves.toBe(stop);
    expect(listen).toHaveBeenCalledWith("capture-result", expect.any(Function));
    const handler = vi.mocked(listen).mock.calls[0][1];
    handler({
      event: "capture-result",
      id: 1,
      payload: { path: "/p/a.png", error: null },
    });
    expect(callback).toHaveBeenCalledWith({ path: "/p/a.png", error: null });
  });

  it("正常系: getStartup は get_startup を呼び, 設定を返すこと", async () => {
    const settings = { autostart: true, startHidden: false };
    mockedInvoke.mockResolvedValue(settings);
    await expect(getStartup()).resolves.toEqual(settings);
    expect(mockedInvoke).toHaveBeenCalledWith("get_startup");
  });

  it("正常系: setStartup は 2 つの設定を渡すこと", async () => {
    mockedInvoke.mockResolvedValue(null);
    await expect(setStartup(true, false)).resolves.toBeUndefined();
    expect(mockedInvoke).toHaveBeenCalledWith("set_startup", {
      autostart: true,
      startHidden: false,
    });
  });

  it("正常系: captureWindowById は ID を渡して, 保存したパスを返すこと", async () => {
    mockedInvoke.mockResolvedValue("C:\\p\\a.png");
    await expect(captureWindowById(5)).resolves.toBe("C:\\p\\a.png");
    expect(mockedInvoke).toHaveBeenCalledWith("capture_window_by_id", {
      id: 5,
    });
  });

  it("正常系: logFrontendMessage は log_frontend_message を呼ぶこと", async () => {
    mockedInvoke.mockResolvedValue(undefined);
    const entries = [
      { level: "info" as const, time: 1, name: "", message: "m" },
    ];
    await logFrontendMessage(entries);
    expect(mockedInvoke).toHaveBeenCalledWith("log_frontend_message", {
      entries,
    });
  });
});
