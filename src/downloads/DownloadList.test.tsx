import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { DownloadList } from "./DownloadList";
import type { DownloadItem } from "./types";

const activeDownload: DownloadItem = {
  id: "download-1",
  fileName: "archive.zip",
  status: "downloading",
  bytesReceived: 40,
  totalBytes: 100,
  bytesPerSecond: 12,
  error: null,
};

afterEach(cleanup);

describe("download controls", () => {
  it("exposes pause and cancel actions for an active transfer", () => {
    const onCancel = vi.fn();
    const onSetPaused = vi.fn();
    render(
      <DownloadList
        downloads={[activeDownload]}
        onCancel={onCancel}
        onSetPaused={onSetPaused}
        page="all"
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "Pause" }));
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));

    expect(onSetPaused).toHaveBeenCalledWith("download-1", true);
    expect(onCancel).toHaveBeenCalledWith("download-1");
  });

  it("exposes resume for a paused transfer", () => {
    const onSetPaused = vi.fn();
    render(
      <DownloadList
        downloads={[{ ...activeDownload, status: "paused" }]}
        onCancel={vi.fn()}
        onSetPaused={onSetPaused}
        page="active"
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "Resume" }));

    expect(onSetPaused).toHaveBeenCalledWith("download-1", false);
  });

  it("keeps a retrying transfer cancellable and pausable", () => {
    const onCancel = vi.fn();
    const onSetPaused = vi.fn();
    render(
      <DownloadList
        downloads={[{ ...activeDownload, status: "retrying" }]}
        onCancel={onCancel}
        onSetPaused={onSetPaused}
        page="active"
      />,
    );

    expect(screen.getByText("Retrying")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Pause" }));
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));

    expect(onSetPaused).toHaveBeenCalledWith("download-1", true);
    expect(onCancel).toHaveBeenCalledWith("download-1");
  });

  it("shows queued transfers as waiting and allows cancellation", () => {
    const onCancel = vi.fn();
    render(
      <DownloadList
        downloads={[{ ...activeDownload, status: "queued" }]}
        onCancel={onCancel}
        onSetPaused={vi.fn()}
        page="queue"
      />,
    );

    expect(
      screen.getByText("Waiting for an available transfer slot"),
    ).toBeInTheDocument();
    expect(
      screen.queryByRole("button", { name: "Pause" }),
    ).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));

    expect(onCancel).toHaveBeenCalledWith("download-1");
  });
});
