import { useState, type FormEvent } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";
import { getSuggestedFileName, type DownloadUpdate } from "./types";

export function DownloadDialog({
  onClose,
  onStarted,
}: {
  onClose: () => void;
  onStarted: (download: DownloadUpdate) => void;
}) {
  const [url, setUrl] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [isStarting, setIsStarting] = useState(false);

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setError(null);

    const trimmedUrl = url.trim();
    let parsedUrl: URL;
    try {
      parsedUrl = new URL(trimmedUrl);
    } catch {
      setError("Enter a valid HTTP or HTTPS download link.");
      return;
    }

    if (!["http:", "https:"].includes(parsedUrl.protocol)) {
      setError("Only HTTP and HTTPS download links are supported.");
      return;
    }
    if (parsedUrl.username || parsedUrl.password) {
      setError("Credentials embedded in URLs are not supported yet.");
      return;
    }
    if (!isTauri()) {
      setError("Starting downloads requires the FluxGet Windows app.");
      return;
    }

    setIsStarting(true);
    try {
      const destination = await save({
        title: "Save download",
        defaultPath: getSuggestedFileName(trimmedUrl),
      });
      if (!destination) {
        return;
      }

      const download = await invoke<DownloadUpdate>("start_download", {
        url: trimmedUrl,
        destination,
      });
      onStarted(download);
      onClose();
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setIsStarting(false);
    }
  }

  return (
    <div
      className="dialog-backdrop"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget && !isStarting) {
          onClose();
        }
      }}
    >
      <section
        aria-labelledby="new-download-title"
        aria-modal="true"
        className="notice-dialog download-dialog"
        role="dialog"
      >
        <div className="dialog-icon" aria-hidden="true">
          ↓
        </div>
        <h2 id="new-download-title">Add a download</h2>
        <p>Paste a direct HTTP or HTTPS link. Choose where to save the file.</p>
        <form onSubmit={handleSubmit}>
          <label className="form-label" htmlFor="download-url">
            Download URL
          </label>
          <input
            autoFocus
            autoComplete="url"
            className="text-input"
            id="download-url"
            onChange={(event) => {
              setUrl(event.target.value);
              setError(null);
            }}
            placeholder="https://example.com/file.zip"
            spellCheck={false}
            type="url"
            value={url}
          />
          <p className="input-hint">HTTP and HTTPS links only.</p>
          {error && (
            <p className="form-error" role="alert">
              {error}
            </p>
          )}
          <div className="dialog-actions">
            <button
              className="button button-secondary"
              disabled={isStarting}
              onClick={onClose}
              type="button"
            >
              Cancel
            </button>
            <button
              className="button button-primary"
              disabled={isStarting || !url.trim()}
              type="submit"
            >
              {isStarting ? "Preparing…" : "Choose location"}
            </button>
          </div>
        </form>
      </section>
    </div>
  );
}
