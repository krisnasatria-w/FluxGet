import {
  formatBytes,
  getProgressPercent,
  type DownloadAction,
  type DownloadItem,
} from "./types";

type DownloadPage = "all" | "active" | "completed" | "queue" | "failed";

const emptyStates: Record<
  DownloadPage,
  { title: string; description: string }
> = {
  all: {
    title: "Your download list is clear",
    description: "Your saved download history will appear here.",
  },
  active: {
    title: "Nothing is downloading",
    description: "Active transfers and their progress will appear here.",
  },
  completed: {
    title: "No completed downloads yet",
    description: "Completed downloads will appear here.",
  },
  queue: {
    title: "Your queue is empty",
    description:
      "New downloads wait here when all transfer slots are occupied.",
  },
  failed: {
    title: "No failed downloads",
    description: "Failed and interrupted downloads will appear here.",
  },
};

export function DownloadList({
  page,
  downloads,
  onCancel,
  onSetPaused,
}: {
  page: DownloadPage;
  downloads: DownloadItem[];
  onCancel: (id: string) => void;
  onSetPaused: (id: string, paused: boolean) => void;
}) {
  if (downloads.length === 0) {
    const copy = emptyStates[page];
    return (
      <section className="empty-page">
        <div className="empty-page-icon" aria-hidden="true">
          ↓
        </div>
        <span className="section-kicker">NOTHING TO SHOW</span>
        <h2>{copy.title}</h2>
        <p>{copy.description}</p>
      </section>
    );
  }

  return (
    <section aria-label={`${page} downloads`} className="download-list">
      {downloads.map((download) => (
        <DownloadCard
          download={download}
          key={download.id}
          onCancel={onCancel}
          onSetPaused={onSetPaused}
        />
      ))}
    </section>
  );
}

export function RecentDownloads({
  downloads,
  onCancel,
  onSetPaused,
}: {
  downloads: DownloadItem[];
  onCancel: (id: string) => void;
  onSetPaused: (id: string, paused: boolean) => void;
}) {
  return (
    <div className="recent-downloads">
      {downloads.slice(0, 3).map((download) => (
        <DownloadCard
          compact
          download={download}
          key={download.id}
          onCancel={onCancel}
          onSetPaused={onSetPaused}
        />
      ))}
    </div>
  );
}

function DownloadCard({
  download,
  onCancel,
  onSetPaused,
  compact = false,
}: {
  download: DownloadItem;
  onCancel: (id: string) => void;
  onSetPaused: (id: string, paused: boolean) => void;
  compact?: boolean;
}) {
  const progress = getProgressPercent(download);
  const actionLabels: Record<DownloadAction, string> = {
    cancel: "Cancelling",
    pause: "Pausing",
    resume: "Resuming",
  };
  const statusLabel =
    download.pendingAction === "cancel"
      ? actionLabels.cancel
      : download.pendingAction === "pause"
        ? actionLabels.pause
        : download.pendingAction === "resume"
          ? actionLabels.resume
          : download.status[0].toUpperCase() + download.status.slice(1);
  const isActive =
    download.status === "downloading" || download.status === "retrying";

  return (
    <article
      aria-label={`${download.fileName}, ${statusLabel}`}
      className={`download-card${compact ? " download-card-compact" : ""}`}
    >
      <div className="download-card-icon" aria-hidden="true">
        ↓
      </div>
      <div className="download-card-main">
        <div className="download-card-heading">
          <strong title={download.fileName}>{download.fileName}</strong>
          <span className={`download-status status-${download.status}`}>
            {statusLabel}
          </span>
        </div>
        <div className="download-progress-meta">
          {download.status === "queued" ? (
            <span>Waiting for an available transfer slot</span>
          ) : (
            <>
              <span>
                {formatBytes(download.bytesReceived)}
                {download.totalBytes === null
                  ? " downloaded"
                  : ` of ${formatBytes(download.totalBytes)}`}
              </span>
              {download.status === "downloading" && (
                <span>{formatBytes(download.bytesPerSecond)}/s</span>
              )}
            </>
          )}
        </div>
        <progress
          aria-label={`Progress for ${download.fileName}`}
          className="download-progress"
          max={100}
          value={download.status === "queued" ? 0 : (progress ?? undefined)}
        />
        {download.error && (
          <p className="download-error" role="alert">
            {download.error}
          </p>
        )}
      </div>
      {(isActive ||
        download.status === "paused" ||
        download.status === "queued") &&
        !compact && (
          <div className="download-card-actions">
            {(isActive || download.status === "paused") && (
              <button
                className="button button-secondary cancel-download-button"
                disabled={Boolean(download.pendingAction)}
                onClick={() => onSetPaused(download.id, isActive)}
                type="button"
              >
                {download.pendingAction === "pause"
                  ? "Pausing…"
                  : download.pendingAction === "resume"
                    ? "Resuming…"
                    : isActive
                      ? "Pause"
                      : "Resume"}
              </button>
            )}
            <button
              className="button button-secondary cancel-download-button"
              disabled={Boolean(download.pendingAction)}
              onClick={() => onCancel(download.id)}
              type="button"
            >
              {download.pendingAction === "cancel" ? "Cancelling…" : "Cancel"}
            </button>
          </div>
        )}
    </article>
  );
}
