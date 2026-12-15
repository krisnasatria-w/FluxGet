import { describe, expect, it } from "vitest";
import {
  getProgressPercent,
  getSuggestedFileName,
  mergeRestoredDownloads,
  upsertDownload,
  type DownloadUpdate,
} from "./types";

describe("download helpers", () => {
  it("suggests a safe filename from a URL path", () => {
    expect(
      getSuggestedFileName("https://example.com/release%20notes.zip?token=x"),
    ).toBe("release notes.zip");
    expect(getSuggestedFileName("https://example.com/CON")).toBe("download");
  });

  it("leaves progress indeterminate until a non-zero total is known", () => {
    const download: DownloadUpdate = {
      id: "download-1",
      fileName: "archive.zip",
      status: "downloading",
      bytesReceived: 0,
      totalBytes: null,
      bytesPerSecond: 0,
      error: null,
    };

    expect(getProgressPercent(download)).toBeNull();
    expect(
      getProgressPercent({ ...download, totalBytes: 0, status: "completed" }),
    ).toBe(100);
  });

  it("keeps a pending pause until the backend confirms it", () => {
    const first: DownloadUpdate = {
      id: "download-1",
      fileName: "archive.zip",
      status: "downloading",
      bytesReceived: 4,
      totalBytes: 10,
      bytesPerSecond: 8,
      error: null,
    };
    const pending = { ...first, pendingAction: "pause" as const };
    const stillDownloading = upsertDownload([pending], {
      ...first,
      bytesReceived: 6,
    });

    expect(stillDownloading).toHaveLength(1);
    expect(stillDownloading[0].pendingAction).toBe("pause");

    const paused = upsertDownload([stillDownloading[0]], {
      ...first,
      status: "paused",
      bytesReceived: 6,
    });
    expect(paused).toHaveLength(1);
    expect(paused[0]).toMatchObject({
      id: "download-1",
      status: "paused",
      bytesReceived: 6,
    });
    expect(paused[0].pendingAction).toBeUndefined();
  });

  it("does not replace a newer event with stale restored history", () => {
    const current: DownloadUpdate[] = [
      {
        id: "download-1",
        fileName: "archive.zip",
        status: "downloading",
        bytesReceived: 64,
        totalBytes: 100,
        bytesPerSecond: 16,
        error: null,
      },
    ];
    const restored: DownloadUpdate[] = [
      { ...current[0], status: "failed", bytesReceived: 0 },
      {
        id: "download-2",
        fileName: "manual.pdf",
        status: "completed",
        bytesReceived: 200,
        totalBytes: 200,
        bytesPerSecond: 0,
        error: null,
      },
    ];

    expect(mergeRestoredDownloads(current, restored)).toEqual([
      current[0],
      restored[1],
    ]);
  });
});
