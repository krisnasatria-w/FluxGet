export type DownloadStatus =
  | "queued"
  | "downloading"
  | "paused"
  | "retrying"
  | "completed"
  | "failed"
  | "cancelled";
export type DownloadAction = "pause" | "resume" | "cancel";

export interface DownloadUpdate {
  id: string;
  fileName: string;
  status: DownloadStatus;
  bytesReceived: number;
  totalBytes: number | null;
  bytesPerSecond: number;
  error: string | null;
}

export interface DownloadItem extends DownloadUpdate {
  pendingAction?: DownloadAction;
}

export function upsertDownload(
  current: DownloadItem[],
  update: DownloadUpdate,
): DownloadItem[] {
  const existing = current.find((item) => item.id === update.id);
  const pendingAction = existing?.pendingAction;
  const isTerminal =
    update.status === "completed" ||
    update.status === "failed" ||
    update.status === "cancelled";
  const actionFinished =
    isTerminal ||
    (pendingAction === "pause" && update.status === "paused") ||
    (pendingAction === "resume" && update.status === "downloading");
  const next = {
    ...existing,
    ...update,
    pendingAction: actionFinished ? undefined : pendingAction,
  };
  return [next, ...current.filter((item) => item.id !== update.id)];
}

export function mergeRestoredDownloads(
  current: DownloadItem[],
  restored: DownloadUpdate[],
): DownloadItem[] {
  const currentIds = new Set(current.map((download) => download.id));
  return [
    ...current,
    ...restored.filter((download) => !currentIds.has(download.id)),
  ];
}

export function getSuggestedFileName(rawUrl: string): string {
  let name = "download";

  try {
    const url = new URL(rawUrl);
    const lastSegment = url.pathname.split("/").filter(Boolean).pop();
    if (lastSegment) {
      try {
        name = decodeURIComponent(lastSegment);
      } catch {
        name = lastSegment;
      }
    }
  } catch {
    return name;
  }

  name = Array.from(name, (character) => {
    const code = character.charCodeAt(0);
    return code <= 0x1f || /[<>:"/\\|?*]/.test(character) ? "_" : character;
  })
    .join("")
    .replace(/[. ]+$/g, "")
    .slice(0, 180);

  if (!name || /^(con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\..*)?$/i.test(name)) {
    return "download";
  }

  return name;
}

export function formatBytes(bytes: number): string {
  if (bytes <= 0) {
    return "0 B";
  }

  const units = ["B", "KB", "MB", "GB", "TB"];
  const unitIndex = Math.min(
    Math.floor(Math.log(bytes) / Math.log(1024)),
    units.length - 1,
  );
  const value = bytes / 1024 ** unitIndex;
  return `${new Intl.NumberFormat(undefined, { maximumFractionDigits: 1 }).format(value)} ${units[unitIndex]}`;
}

export function getProgressPercent(item: DownloadUpdate): number | null {
  if (item.totalBytes === null) {
    return null;
  }
  if (item.totalBytes === 0) {
    return item.status === "completed" ? 100 : null;
  }

  return Math.min(100, (item.bytesReceived / item.totalBytes) * 100);
}
