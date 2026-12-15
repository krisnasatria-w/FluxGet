# FluxGet

**Fast. Smart. Seamless.**

FluxGet is a Windows-first desktop download manager focused on reliability,
clear progress, and a polished everyday experience.

> **Project status:** early development. The current build supports basic
> single-connection HTTP/HTTPS downloads and stores download history locally.
> In-progress downloads are marked interrupted after an app restart; partial
> transfer recovery is not available.

## Approved technology

- **Desktop shell:** Tauri 2
- **Application core:** Rust
- **Frontend:** React, TypeScript, and Vite
- **Download transport:** Tokio + `reqwest` with Rustls

The transport and first download-engine slice are approved. SQLite is used for
local download history. See
[technical decisions](Dokumentasi%20AI/KEPUTUSAN.md).

## Current capabilities

- FluxGet desktop shell, dashboard, navigation, and settings
- Dark/light theme preference stored on the device
- Local logging integration configured; log-file output awaits verification
- Add direct HTTP/HTTPS URLs and choose a save location
- Stream downloads through a single connection with byte and speed progress
- Queue downloads in FIFO order and cancel tasks that are still waiting
- Configure 1–10 concurrent single-connection transfers (default: 3)
- Keep queued URLs and destinations in memory only; the queue is cleared when
  FluxGet closes
- Pause and resume while FluxGet is open; resume uses HTTP Range and validators
  when available, otherwise it safely restarts from the beginning
- Automatically retry transient network failures and HTTP 408, 429, and 5xx
  responses, with a bounded retry count
- Cancel transfers; temporary files are cleaned up on failure or cancellation
- Finalize downloads without overwriting an existing file
- Persist download history across app sessions without storing full URLs or
  destination paths
- Mark in-progress downloads as interrupted after an app restart; partial
  transfers are not resumed

## Planned capabilities

- Search, filtering, and file categorization
- Multi-connection transfers only after byte ranges and resource consistency
  are verified
- Bandwidth controls and scheduling
- Open destination folders, notifications, and optional clipboard/browser
  integration

See the [product handoff](Dokumentasi%20AI/PROJECT_HANDOFF.md),
[roadmap](Dokumentasi%20AI/ROADMAP.md), and
[architecture notes](Dokumentasi%20AI/docs/ARSITEKTUR.md). Planned capabilities
are not available until implemented and tested.

## Development setup

Install Node.js and the stable Rust toolchain. On Windows, Tauri also requires
Microsoft C++ Build Tools and WebView2 prerequisites.

```powershell
npm install
npm run tauri dev
```

Quality checks:

```powershell
npm run check:types
npm run lint
npm run format:check
npm test
npm run build
```

## Roadmap overview

1. Desktop foundation and UI
2. Reliable single-connection HTTP/HTTPS downloads
3. Queue, history, and download management
4. Verified HTTP Range and multi-connection transfers
5. Advanced features, packaging, and release readiness

## License

The project license has not been selected. No license is granted until the
project owner makes that decision.
