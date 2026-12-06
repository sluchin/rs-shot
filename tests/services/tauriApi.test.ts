import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import {
  captureMode,
  captureWindow,
  captureWindowById,
  listWindows,
  logFrontendMessage,
} from "@/services/tauriApi";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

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
    const windows = [{ id: 1, title: "t", appName: "a" }];
    mockedInvoke.mockResolvedValue(windows);
    await expect(listWindows()).resolves.toEqual(windows);
    expect(mockedInvoke).toHaveBeenCalledWith("list_windows");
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
