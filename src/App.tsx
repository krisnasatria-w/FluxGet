import { useEffect, useState, type ReactNode } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import "./App.css";
import { DownloadDialog } from "./downloads/DownloadDialog";
import { DownloadList, RecentDownloads } from "./downloads/DownloadList";
import {
  formatBytes,
  mergeRestoredDownloads,
  upsertDownload,
  type DownloadItem,
  type DownloadUpdate,
} from "./downloads/types";

type PageId =
  | "dashboard"
  | "all"
  | "active"
  | "completed"
  | "queue"
  | "failed"
  | "settings";

type Theme = "dark" | "light";
type IconName =
  | "activity"
  | "arrow-down"
  | "arrow-right"
  | "check"
  | "clock"
  | "download"
  | "failed"
  | "grid"
  | "moon"
  | "plus"
  | "queue"
  | "settings"
  | "sun";

const navigation: { id: PageId; label: string; icon: IconName }[] = [
  { id: "dashboard", label: "Dashboard", icon: "grid" },
  { id: "all", label: "All downloads", icon: "download" },
  { id: "active", label: "In progress", icon: "activity" },
  { id: "completed", label: "Completed", icon: "check" },
  { id: "queue", label: "Queue", icon: "queue" },
  { id: "failed", label: "Failed", icon: "failed" },
  { id: "settings", label: "Settings", icon: "settings" },
];

const pageDetails: Record<PageId, { title: string; description: string }> = {
  dashboard: {
    title: "Dashboard",
    description: "A clear view of your downloads, all in one place.",
  },
  all: {
    title: "All downloads",
    description: "Your locally saved download history.",
  },
  active: {
    title: "In progress",
    description: "Keep an eye on transfers as they happen.",
  },
  completed: {
    title: "Completed",
    description: "Your successfully finished downloads.",
  },
  queue: {
    title: "Queue",
    description: "Downloads waiting for an available transfer slot.",
  },
  failed: {
    title: "Failed",
    description: "Transfers that need another try.",
  },
  settings: {
    title: "Settings",
    description: "Make FluxGet feel at home on your desktop.",
  },
};

const icons: Record<IconName, ReactNode> = {
  activity: <path d="M3 12h4l3-8 4 16 3-8h4" />,
  "arrow-down": (
    <>
      <path d="M12 3v12" />
      <path d="m7 10 5 5 5-5" />
      <path d="M5 21h14" />
    </>
  ),
  "arrow-right": (
    <>
      <path d="M5 12h14" />
      <path d="m13 6 6 6-6 6" />
    </>
  ),
  check: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="m8 12 2.5 2.5L16.5 9" />
    </>
  ),
  clock: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 7v5l3 2" />
    </>
  ),
  download: (
    <>
      <path d="M12 3v12" />
      <path d="m7 10 5 5 5-5" />
      <path d="M5 20h14" />
    </>
  ),
  failed: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="m9 9 6 6m0-6-6 6" />
    </>
  ),
  grid: (
    <>
      <rect x="3" y="3" width="8" height="8" rx="2" />
      <rect x="13" y="3" width="8" height="5" rx="2" />
      <rect x="13" y="10" width="8" height="11" rx="2" />
      <rect x="3" y="13" width="8" height="8" rx="2" />
    </>
  ),
  moon: <path d="M20.5 14.5A8.5 8.5 0 0 1 9.5 3.5 8.5 8.5 0 1 0 20.5 14.5Z" />,
  plus: <path d="M12 5v14M5 12h14" />,
  queue: (
    <>
      <path d="M9 6h11M9 12h11M9 18h11" />
      <circle cx="4" cy="6" r="1" />
      <circle cx="4" cy="12" r="1" />
      <circle cx="4" cy="18" r="1" />
    </>
  ),
  settings: (
    <>
      <circle cx="12" cy="12" r="3" />
      <path d="m19.4 15 .1.1 1.2.9-1.2 2.1-1.4-.5a7.8 7.8 0 0 1-1.4.8l-.2 1.5h-2.4l-.3-1.5a7.8 7.8 0 0 1-1.5-.8l-1.4.5-1.2-2.1 1.2-.9a7.7 7.7 0 0 1 0-1.7l-1.2-.9 1.2-2.1 1.4.5a7.8 7.8 0 0 1 1.5-.8l.3-1.5h2.4l.2 1.5a7.8 7.8 0 0 1 1.4.8l1.4-.5 1.2 2.1-1.2.9a7.7 7.7 0 0 1 0 1.6Z" />
    </>
  ),
  sun: (
    <>
      <circle cx="12" cy="12" r="4" />
      <path d="M12 2v2m0 16v2M4.93 4.93l1.42 1.42m11.3 11.3 1.42 1.42M2 12h2m16 0h2M4.93 19.07l1.42-1.42m11.3-11.3 1.42-1.42" />
    </>
  ),
};

function Icon({
  name,
  size = 18,
  className,
}: {
  name: IconName;
  size?: number;
  className?: string;
}) {
  return (
    <svg
      aria-hidden="true"
      className={className}
      fill="none"
      height={size}
      stroke="currentColor"
      strokeLinecap="round"
      strokeLinejoin="round"
      strokeWidth="1.7"
      viewBox="0 0 24 24"
      width={size}
    >
      {icons[name]}
    </svg>
  );
}

function getInitialTheme(): Theme {
  return window.localStorage.getItem("fluxget-theme") === "light"
    ? "light"
    : "dark";
}

function getInitialDownloadLimit(): number {
  const savedLimit = Number(
    window.localStorage.getItem("fluxget-download-limit"),
  );
  return Number.isInteger(savedLimit) && savedLimit >= 1 && savedLimit <= 10
    ? savedLimit
    : 3;
}

function App() {
  const [activePage, setActivePage] = useState<PageId>("dashboard");
  const [theme, setTheme] = useState<Theme>(getInitialTheme);
  const [downloadLimit, setDownloadLimit] = useState<number>(
    getInitialDownloadLimit,
  );
  const [downloads, setDownloads] = useState<DownloadItem[]>([]);
  const [showDownloadDialog, setShowDownloadDialog] = useState(false);
  const [actionError, setActionError] = useState<string | null>(null);
  const [downloadEventsReady, setDownloadEventsReady] = useState(!isTauri());

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    window.localStorage.setItem("fluxget-theme", theme);
  }, [theme]);

  useEffect(() => {
    window.localStorage.setItem(
      "fluxget-download-limit",
      String(downloadLimit),
    );
  }, [downloadLimit]);

  useEffect(() => {
    if (!isTauri()) {
      return;
    }

    void invoke("set_download_limit", { limit: downloadLimit }).catch(
      (reason: unknown) => {
        console.error("Could not apply the download limit.", reason);
        setActionError("FluxGet could not apply the download limit.");
      },
    );
  }, [downloadLimit]);

  useEffect(() => {
    if (!isTauri()) {
      return;
    }

    let isMounted = true;
    let unlisten: (() => void) | undefined;

    void listen<DownloadUpdate>("download://update", ({ payload }) => {
      setDownloads((current) => upsertDownload(current, payload));
    })
      .then((stopListening) => {
        if (isMounted) {
          unlisten = stopListening;
          setDownloadEventsReady(true);
        } else {
          stopListening();
        }
      })
      .catch((reason: unknown) => {
        console.error("Could not listen for download updates.", reason);
        setActionError("FluxGet could not connect to download updates.");
      });

    void invoke<DownloadUpdate[]>("list_downloads")
      .then((savedDownloads) => {
        if (isMounted) {
          setDownloads((current) =>
            mergeRestoredDownloads(current, savedDownloads),
          );
        }
      })
      .catch((reason: unknown) => {
        console.error("Could not load saved download history.", reason);
        if (isMounted) {
          setActionError("FluxGet could not load saved download history.");
        }
      });

    return () => {
      isMounted = false;
      unlisten?.();
    };
  }, []);

  useEffect(() => {
    if (!showDownloadDialog) {
      return;
    }

    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        setShowDownloadDialog(false);
      }
    }

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [showDownloadDialog]);

  const page = pageDetails[activePage];
  const openDownloadDialog = () => {
    if (isTauri() && !downloadEventsReady) {
      setActionError("FluxGet is still connecting to download updates.");
      return;
    }
    setActionError(null);
    setShowDownloadDialog(true);
  };
  const addDownload = (download: DownloadUpdate) => {
    setDownloads((current) =>
      current.some((item) => item.id === download.id)
        ? current
        : [download, ...current],
    );
  };
  const cancelDownload = async (id: string) => {
    setActionError(null);
    setDownloads((current) =>
      current.map((item) =>
        item.id === id ? { ...item, pendingAction: "cancel" } : item,
      ),
    );

    try {
      await invoke("cancel_download", { id });
    } catch (reason) {
      setDownloads((current) =>
        current.map((item) =>
          item.id === id ? { ...item, pendingAction: undefined } : item,
        ),
      );
      setActionError(reason instanceof Error ? reason.message : String(reason));
    }
  };
  const setDownloadPaused = async (id: string, paused: boolean) => {
    setActionError(null);
    setDownloads((current) =>
      current.map((item) =>
        item.id === id
          ? { ...item, pendingAction: paused ? "pause" : "resume" }
          : item,
      ),
    );

    try {
      await invoke(paused ? "pause_download" : "resume_download", { id });
    } catch (reason) {
      setDownloads((current) =>
        current.map((item) =>
          item.id === id ? { ...item, pendingAction: undefined } : item,
        ),
      );
      setActionError(reason instanceof Error ? reason.message : String(reason));
    }
  };
  const visibleDownloads =
    activePage === "dashboard" || activePage === "settings"
      ? []
      : getDownloadsForPage(activePage, downloads);

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <button
          aria-label="FluxGet dashboard"
          className="brand"
          onClick={() => setActivePage("dashboard")}
          type="button"
        >
          <span aria-hidden="true" className="brand-mark">
            <span>F</span>
            <Icon className="brand-arrow" name="arrow-down" size={14} />
          </span>
          <span className="brand-copy">
            <strong>FluxGet</strong>
            <span>FAST. SMART. SEAMLESS.</span>
          </span>
        </button>

        <div className="sidebar-label">WORKSPACE</div>
        <nav aria-label="Main navigation" className="primary-nav">
          {navigation.map((item) => (
            <button
              aria-current={activePage === item.id ? "page" : undefined}
              className={`nav-item${activePage === item.id ? " is-active" : ""}`}
              key={item.id}
              onClick={() => setActivePage(item.id)}
              type="button"
            >
              <Icon name={item.icon} size={18} />
              <span>{item.label}</span>
            </button>
          ))}
        </nav>

        <div className="sidebar-spacer" />
        <div className="sidebar-status">
          <span aria-hidden="true" className="status-indicator" />
          <span>
            <strong>HTTP download engine</strong>
            <small>Single-connection transfers</small>
          </span>
        </div>
        <div className="sidebar-footer">
          FluxGet <span>v0.1.0</span>
        </div>
      </aside>

      <main className="main-panel">
        <header className="topbar">
          <div className="topbar-title">
            <div className="breadcrumb">
              <span>FluxGet</span>
              <Icon name="arrow-right" size={13} />
              <span className="breadcrumb-current">{page.title}</span>
            </div>
            <h1>{page.title}</h1>
            <p>{page.description}</p>
          </div>
          <div className="topbar-actions">
            <span className="build-tag">
              <span aria-hidden="true" className="status-indicator" />
              HTTP download beta
            </span>
            <button
              aria-label={`Switch to ${theme === "dark" ? "light" : "dark"} theme`}
              className="icon-button"
              onClick={() =>
                setTheme((current) => (current === "dark" ? "light" : "dark"))
              }
              title={`Switch to ${theme === "dark" ? "light" : "dark"} theme`}
              type="button"
            >
              <Icon name={theme === "dark" ? "sun" : "moon"} size={18} />
            </button>
            <button
              className="button button-primary"
              onClick={openDownloadDialog}
              type="button"
            >
              <Icon name="plus" size={17} />
              <span>New download</span>
            </button>
          </div>
        </header>

        <div className="content-area">
          {actionError && (
            <p className="app-alert" role="alert">
              {actionError}
            </p>
          )}
          {activePage === "dashboard" ? (
            <Dashboard
              downloads={downloads}
              onAddDownload={openDownloadDialog}
              onCancelDownload={cancelDownload}
              onSetPaused={setDownloadPaused}
              onOpenAll={() => setActivePage("all")}
            />
          ) : activePage === "settings" ? (
            <SettingsPage
              downloadLimit={downloadLimit}
              onDownloadLimitChange={setDownloadLimit}
              onThemeChange={setTheme}
              theme={theme}
            />
          ) : (
            <DownloadList
              downloads={visibleDownloads}
              onCancel={cancelDownload}
              onSetPaused={setDownloadPaused}
              page={activePage}
            />
          )}
        </div>
      </main>

      {showDownloadDialog && (
        <DownloadDialog
          onClose={() => setShowDownloadDialog(false)}
          onStarted={addDownload}
        />
      )}
    </div>
  );
}

function getDownloadsForPage(
  page: DownloadPageId,
  downloads: DownloadItem[],
): DownloadItem[] {
  if (page === "active") {
    return downloads.filter(
      (item) =>
        item.status === "downloading" ||
        item.status === "paused" ||
        item.status === "retrying",
    );
  }
  if (page === "completed" || page === "failed") {
    return downloads.filter((item) => item.status === page);
  }
  if (page === "queue") {
    return downloads.filter((item) => item.status === "queued").reverse();
  }
  return downloads;
}

function Dashboard({
  downloads,
  onAddDownload,
  onCancelDownload,
  onSetPaused,
  onOpenAll,
}: {
  downloads: DownloadItem[];
  onAddDownload: () => void;
  onCancelDownload: (id: string) => void;
  onSetPaused: (id: string, paused: boolean) => void;
  onOpenAll: () => void;
}) {
  const activeDownloads = downloads.filter(
    (download) =>
      download.status === "downloading" || download.status === "retrying",
  );
  const completedDownloads = downloads.filter(
    (download) => download.status === "completed",
  );
  const currentSpeed = activeDownloads.reduce(
    (total, download) => total + download.bytesPerSecond,
    0,
  );
  const queuedDownloads = downloads.filter(
    (download) => download.status === "queued",
  );

  return (
    <div className="dashboard-page">
      <section className="welcome-card">
        <div className="welcome-content">
          <span className="section-kicker">WELCOME TO FLUXGET</span>
          <h2>
            Your downloads,
            <br />
            all in one place.
          </h2>
          <p>
            Download files over HTTP or HTTPS, with clear progress and control
            over where each file is saved.
          </p>
          <button
            className="button button-primary"
            onClick={onAddDownload}
            type="button"
          >
            <Icon name="plus" size={17} />
            Add a download
          </button>
        </div>
        <div aria-hidden="true" className="welcome-art">
          <div className="art-orbit orbit-one" />
          <div className="art-orbit orbit-two" />
          <div className="art-file-card">
            <div className="art-file-icon">
              <Icon name="download" size={27} />
            </div>
            <span className="art-file-line line-long" />
            <span className="art-file-line line-short" />
            <span className="art-progress-track">
              <span />
            </span>
            <small>READY WHEN YOU ARE</small>
          </div>
          <span className="art-spark spark-one" />
          <span className="art-spark spark-two" />
        </div>
        <div className="welcome-glow" />
      </section>

      <section aria-label="Download overview" className="metrics-grid">
        <MetricCard
          icon="activity"
          label="Active downloads"
          note="Running now"
          value={String(activeDownloads.length)}
        />
        <MetricCard
          icon="check"
          label="Completed"
          note="Saved history"
          value={String(completedDownloads.length)}
        />
        <MetricCard
          icon="download"
          label="Total downloads"
          note="Saved history"
          value={String(downloads.length)}
        />
        <MetricCard
          icon="queue"
          label="Queued"
          note="Waiting for a slot"
          value={String(queuedDownloads.length)}
        />
        <MetricCard
          icon="arrow-down"
          label="Current speed"
          note="Combined active transfers"
          value={`${formatBytes(currentSpeed)}/s`}
        />
      </section>

      <div className="dashboard-lower">
        <section className="surface-card activity-card">
          <div className="card-heading">
            <div>
              <span className="section-kicker">YOUR LIBRARY</span>
              <h2>Recent activity</h2>
            </div>
            <button className="text-button" onClick={onOpenAll} type="button">
              All downloads
              <Icon name="arrow-right" size={15} />
            </button>
          </div>
          <div
            className={`activity-empty${downloads.length > 0 ? " has-recent-downloads" : ""}`}
          >
            {downloads.length === 0 ? (
              <>
                <div className="empty-icon">
                  <Icon name="clock" size={21} />
                </div>
                <h3>No activity just yet</h3>
                <p>Add a download to see its progress here.</p>
              </>
            ) : (
              <RecentDownloads
                downloads={downloads}
                onCancel={onCancelDownload}
                onSetPaused={onSetPaused}
              />
            )}
          </div>
        </section>

        <section className="surface-card roadmap-card">
          <div className="card-heading">
            <div>
              <span className="section-kicker">BUILT FOR RELIABILITY</span>
              <h2>What comes next</h2>
            </div>
            <span className="roadmap-badge">UP NEXT</span>
          </div>
          <ul className="roadmap-list">
            <li>
              <span className="roadmap-check">
                <Icon name="check" size={14} />
              </span>
              Pause, resume, and safe retries
            </li>
            <li>
              <span className="roadmap-check">
                <Icon name="check" size={14} />
              </span>
              FIFO queue and configurable concurrency
            </li>
            <li>
              <span className="roadmap-check is-pending">
                <Icon name="clock" size={14} />
              </span>
              Verified HTTP Range and multi-connection
            </li>
          </ul>
          <p className="roadmap-caption">
            Search, categories, and advanced transfer options are next.
          </p>
        </section>
      </div>
    </div>
  );
}

function MetricCard({
  icon,
  label,
  note,
  value,
}: {
  icon: IconName;
  label: string;
  note: string;
  value: string;
}) {
  return (
    <article className="metric-card">
      <div className="metric-topline">
        <span className="metric-icon">
          <Icon name={icon} size={17} />
        </span>
        <span className="metric-label">{label}</span>
      </div>
      <strong className="metric-value">{value}</strong>
      <span className="metric-note">{note}</span>
    </article>
  );
}

type DownloadPageId = Exclude<PageId, "dashboard" | "settings">;

function SettingsPage({
  downloadLimit,
  onDownloadLimitChange,
  theme,
  onThemeChange,
}: {
  downloadLimit: number;
  onDownloadLimitChange: (limit: number) => void;
  theme: Theme;
  onThemeChange: (theme: Theme) => void;
}) {
  return (
    <div className="settings-page">
      <section className="surface-card settings-card">
        <div className="settings-section-heading">
          <span className="section-kicker">APPEARANCE</span>
          <h2>Choose your theme</h2>
          <p>Your preference is saved on this device.</p>
        </div>
        <div aria-label="Color theme" className="theme-options" role="group">
          {(["dark", "light"] as const).map((option) => (
            <button
              aria-pressed={theme === option}
              className={`theme-option${theme === option ? " is-selected" : ""}`}
              key={option}
              onClick={() => onThemeChange(option)}
              type="button"
            >
              <span className={`theme-preview theme-preview-${option}`}>
                <span />
                <span />
                <span />
              </span>
              <span className="theme-option-copy">
                <strong>{option === "dark" ? "Dark" : "Light"}</strong>
                <small>
                  {option === "dark"
                    ? "Easy on the eyes"
                    : "Bright and focused"}
                </small>
              </span>
              {theme === option && <Icon name="check" size={17} />}
            </button>
          ))}
        </div>
      </section>

      <section className="surface-card settings-card">
        <div className="settings-section-heading">
          <span className="section-kicker">DOWNLOADS</span>
          <h2>Concurrent downloads</h2>
          <p>
            Choose how many transfers FluxGet can run at once. Changes apply
            without interrupting downloads already in progress.
          </p>
        </div>
        <label
          className="form-label download-limit-label"
          htmlFor="download-limit"
        >
          Maximum simultaneous transfers
        </label>
        <select
          className="text-input"
          id="download-limit"
          onChange={(event) =>
            onDownloadLimitChange(Number(event.currentTarget.value))
          }
          value={downloadLimit}
        >
          {Array.from({ length: 10 }, (_, index) => index + 1).map((limit) => (
            <option key={limit} value={limit}>
              {limit} {limit === 1 ? "download" : "downloads"}
            </option>
          ))}
        </select>
      </section>

      <section className="surface-card settings-card about-card">
        <span className="section-kicker">ABOUT</span>
        <h2>FluxGet foundation</h2>
        <p>
          HTTP and HTTPS transfers are available. Download history is saved
          locally. Queued tasks are session-only, and interrupted transfers are
          not resumed after the app closes.
        </p>
        <div className="about-version">
          <span>Version</span>
          <strong>0.1.0 · Foundation preview</strong>
        </div>
      </section>
    </div>
  );
}

export default App;
