use std::{
    collections::{HashMap, VecDeque},
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use reqwest::{
    Client, StatusCode, Url,
    header::{CONTENT_RANGE, ETAG, HeaderName, HeaderValue, IF_RANGE, LAST_MODIFIED, RANGE},
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use tempfile::{Builder, TempPath};
use tokio::{fs::OpenOptions, io::AsyncWriteExt, sync::watch};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::download_store::DownloadStore;

const DOWNLOAD_UPDATE_EVENT: &str = "download://update";

#[derive(Clone)]
pub struct DownloadManager {
    client: Client,
    state: Arc<Mutex<DownloadState>>,
    store: DownloadStore,
}

struct DownloadState {
    active: HashMap<String, DownloadControl>,
    queued: VecDeque<QueuedDownload>,
    concurrency_limit: usize,
}

#[derive(Clone)]
struct DownloadControl {
    cancellation: CancellationToken,
    pause: watch::Sender<bool>,
}

#[derive(Clone)]
struct QueuedDownload {
    id: String,
    url: Url,
    destination: PathBuf,
    file_name: String,
}

struct RunningDownload {
    task: QueuedDownload,
    cancellation: CancellationToken,
    pause_updates: watch::Receiver<bool>,
}

impl DownloadManager {
    pub(crate) fn new(store: DownloadStore) -> Result<Self, String> {
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(30))
            .read_timeout(Duration::from_secs(60))
            .redirect(reqwest::redirect::Policy::limited(10))
            .build()
            .map_err(|error| error.without_url().to_string())?;

        Ok(Self {
            client,
            state: Arc::new(Mutex::new(DownloadState {
                active: HashMap::new(),
                queued: VecDeque::new(),
                concurrency_limit: 3,
            })),
            store,
        })
    }

    fn enqueue(&self, task: QueuedDownload) -> Result<Vec<RunningDownload>, String> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| "The download manager is unavailable.".to_string())?;
        state.queued.push_back(task);
        Ok(take_ready_downloads(&mut state))
    }

    fn set_concurrency_limit(&self, limit: usize) -> Result<Vec<RunningDownload>, String> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| "The download manager is unavailable.".to_string())?;
        state.concurrency_limit = limit;
        Ok(take_ready_downloads(&mut state))
    }

    fn remove_queued(&self, id: &str) -> Result<Option<QueuedDownload>, String> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| "The download manager is unavailable.".to_string())?;
        Ok(remove_queued_task(&mut state, id))
    }

    fn active_control(&self, id: &str) -> Result<DownloadControl, String> {
        self.state
            .lock()
            .map_err(|_| "The download manager is unavailable.".to_string())?
            .active
            .get(id)
            .cloned()
            .ok_or_else(|| "That download is no longer active.".to_string())
    }

    fn finish_task(&self, id: &str) -> Result<Vec<RunningDownload>, String> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| "The download manager is unavailable.".to_string())?;
        state.active.remove(id);
        Ok(take_ready_downloads(&mut state))
    }
}

fn take_ready_downloads(state: &mut DownloadState) -> Vec<RunningDownload> {
    let available_slots = state.concurrency_limit.saturating_sub(state.active.len());
    let mut ready = Vec::with_capacity(available_slots);

    for _ in 0..available_slots {
        let Some(task) = state.queued.pop_front() else {
            break;
        };
        let cancellation = CancellationToken::new();
        let (pause, pause_updates) = watch::channel(false);
        state.active.insert(
            task.id.clone(),
            DownloadControl {
                cancellation: cancellation.clone(),
                pause,
            },
        );
        ready.push(RunningDownload {
            task,
            cancellation,
            pause_updates,
        });
    }

    ready
}

fn remove_queued_task(state: &mut DownloadState, id: &str) -> Option<QueuedDownload> {
    let index = state.queued.iter().position(|task| task.id == id)?;
    state.queued.remove(index)
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum DownloadStatus {
    Queued,
    Downloading,
    Paused,
    Retrying,
    Completed,
    Failed,
    Cancelled,
}

impl DownloadStatus {
    pub(crate) fn as_database_value(self) -> Option<&'static str> {
        match self {
            Self::Queued => None,
            Self::Downloading => Some("downloading"),
            Self::Paused => Some("paused"),
            Self::Retrying => Some("retrying"),
            Self::Completed => Some("completed"),
            Self::Failed => Some("failed"),
            Self::Cancelled => Some("cancelled"),
        }
    }

    pub(crate) fn from_database_value(value: &str) -> Option<Self> {
        match value {
            "downloading" => Some(Self::Downloading),
            "paused" => Some(Self::Paused),
            "retrying" => Some(Self::Retrying),
            "completed" => Some(Self::Completed),
            "failed" => Some(Self::Failed),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DownloadUpdate {
    pub(crate) id: String,
    pub(crate) file_name: String,
    pub(crate) status: DownloadStatus,
    pub(crate) bytes_received: u64,
    pub(crate) total_bytes: Option<u64>,
    pub(crate) bytes_per_second: u64,
    pub(crate) error: Option<String>,
}

#[derive(Debug)]
enum TransferOutcome {
    Completed {
        bytes_received: u64,
        total_bytes: Option<u64>,
    },
    Cancelled {
        bytes_received: u64,
        total_bytes: Option<u64>,
    },
}

#[derive(Debug)]
struct TransferError {
    message: String,
    bytes_received: u64,
    total_bytes: Option<u64>,
    retryable: bool,
}

impl TransferError {
    fn new(message: impl Into<String>, bytes_received: u64, total_bytes: Option<u64>) -> Self {
        Self {
            message: message.into(),
            bytes_received,
            total_bytes,
            retryable: false,
        }
    }

    fn with_retryable(mut self, retryable: bool) -> Self {
        self.retryable = retryable;
        self
    }
}

pub fn register_commands(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    builder.invoke_handler(tauri::generate_handler![
        start_download,
        list_downloads,
        set_download_limit,
        pause_download,
        resume_download,
        cancel_download
    ])
}

#[tauri::command]
async fn start_download(
    app: AppHandle,
    manager: State<'_, DownloadManager>,
    url: String,
    destination: String,
) -> Result<DownloadUpdate, String> {
    let url = parse_download_url(&url)?;
    let destination = PathBuf::from(destination);
    if !destination.is_absolute() {
        return Err("Choose an absolute path for the downloaded file.".into());
    }

    let file_name = destination
        .file_name()
        .filter(|name| !name.is_empty())
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or_else(|| "Choose a file name for the download.".to_string())?;
    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .ok_or_else(|| "Choose a valid destination folder.".to_string())?;

    let parent_metadata = tokio::fs::metadata(parent)
        .await
        .map_err(|_| "The selected destination folder cannot be accessed.".to_string())?;
    if !parent_metadata.is_dir() {
        return Err("The selected destination is not a folder.".into());
    }

    if tokio::fs::try_exists(&destination)
        .await
        .map_err(|_| "The selected destination cannot be checked.".to_string())?
    {
        return Err("A file with that name already exists. Choose another name.".into());
    }

    let id = Uuid::new_v4().to_string();
    let task = QueuedDownload {
        id: id.clone(),
        url,
        destination,
        file_name,
    };
    let mut update = DownloadUpdate {
        id,
        file_name: task.file_name.clone(),
        status: DownloadStatus::Queued,
        bytes_received: 0,
        total_bytes: None,
        bytes_per_second: 0,
        error: None,
    };
    let ready = manager.enqueue(task)?;
    let scheduled = ready
        .iter()
        .any(|download| download.task.id.as_str() == update.id.as_str());
    if scheduled {
        update.status = DownloadStatus::Downloading;
    } else {
        emit_update(&app, update.clone());
    }
    launch_ready_downloads(&app, manager.inner().clone(), ready);
    Ok(update)
}

fn launch_ready_downloads(
    app: &AppHandle,
    manager: DownloadManager,
    downloads: Vec<RunningDownload>,
) {
    for download in downloads {
        let app = app.clone();
        let manager = manager.clone();
        tauri::async_runtime::spawn(async move {
            run_download(app, manager, download).await;
        });
    }
}

async fn run_download(app: AppHandle, manager: DownloadManager, running: RunningDownload) {
    let task = running.task;
    let initial_update = DownloadUpdate {
        id: task.id.clone(),
        file_name: task.file_name.clone(),
        status: DownloadStatus::Downloading,
        bytes_received: 0,
        total_bytes: None,
        bytes_per_second: 0,
        error: None,
    };
    if let Err(error) = manager.store.save(initial_update.clone()).await {
        finish_download(
            &app,
            &manager,
            DownloadUpdate {
                status: DownloadStatus::Failed,
                error: Some(error),
                ..initial_update
            },
        )
        .await;
        return;
    }
    emit_update(&app, initial_update);

    let Some(parent) = task.destination.parent() else {
        finish_download(
            &app,
            &manager,
            failed_update(&task, "Choose a valid destination folder."),
        )
        .await;
        return;
    };
    match tokio::fs::try_exists(&task.destination).await {
        Ok(true) => {
            finish_download(
                &app,
                &manager,
                failed_update(
                    &task,
                    "A file with that name already exists. Choose another name.",
                ),
            )
            .await;
            return;
        }
        Err(_) => {
            finish_download(
                &app,
                &manager,
                failed_update(&task, "The selected destination cannot be checked."),
            )
            .await;
            return;
        }
        Ok(false) => {}
    }

    let temporary_path = match Builder::new()
        .prefix(".fluxget-")
        .suffix(".part")
        .tempfile_in(parent)
    {
        Ok(file) => file.into_temp_path(),
        Err(_) => {
            finish_download(
                &app,
                &manager,
                failed_update(
                    &task,
                    "A temporary file could not be created in that folder.",
                ),
            )
            .await;
            return;
        }
    };

    let progress_app = app.clone();
    let progress_id = task.id.clone();
    let progress_file_name = task.file_name.clone();
    let state_app = app.clone();
    let state_id = task.id.clone();
    let state_file_name = task.file_name.clone();
    let result = download_with_retries(
        &manager.client,
        task.url,
        &temporary_path,
        &running.cancellation,
        running.pause_updates,
        |bytes, total, speed| {
            emit_update(
                &progress_app,
                DownloadUpdate {
                    id: progress_id.clone(),
                    file_name: progress_file_name.clone(),
                    status: DownloadStatus::Downloading,
                    bytes_received: bytes,
                    total_bytes: total,
                    bytes_per_second: speed,
                    error: None,
                },
            );
        },
        |status, bytes, total| {
            emit_update(
                &state_app,
                DownloadUpdate {
                    id: state_id.clone(),
                    file_name: state_file_name.clone(),
                    status,
                    bytes_received: bytes,
                    total_bytes: total,
                    bytes_per_second: 0,
                    error: None,
                },
            );
        },
    )
    .await;

    let update = match result {
        Ok(TransferOutcome::Completed {
            bytes_received,
            total_bytes,
        }) => match persist_without_overwrite(temporary_path, &task.destination) {
            Ok(()) => DownloadUpdate {
                id: task.id.clone(),
                file_name: task.file_name.clone(),
                status: DownloadStatus::Completed,
                bytes_received,
                total_bytes,
                bytes_per_second: 0,
                error: None,
            },
            Err((kind, temporary_path)) => {
                let mut message = if kind == io::ErrorKind::AlreadyExists {
                    "A file with that name already exists. The download was not saved."
                } else {
                    "The downloaded file could not be saved."
                }
                .to_string();
                if cleanup_temporary_file(temporary_path).is_err() {
                    message.push_str(" Its temporary file could not be removed.");
                }
                DownloadUpdate {
                    id: task.id.clone(),
                    file_name: task.file_name.clone(),
                    status: DownloadStatus::Failed,
                    bytes_received,
                    total_bytes,
                    bytes_per_second: 0,
                    error: Some(message),
                }
            }
        },
        Ok(TransferOutcome::Cancelled {
            bytes_received,
            total_bytes,
        }) => {
            let cleanup_failed = cleanup_temporary_file(temporary_path).is_err();
            DownloadUpdate {
                id: task.id.clone(),
                file_name: task.file_name.clone(),
                status: if cleanup_failed {
                    DownloadStatus::Failed
                } else {
                    DownloadStatus::Cancelled
                },
                bytes_received,
                total_bytes,
                bytes_per_second: 0,
                error: cleanup_failed
                    .then(|| "The temporary download file could not be removed.".into()),
            }
        }
        Err(error) => {
            let mut message = error.message;
            if cleanup_temporary_file(temporary_path).is_err() {
                message.push_str(" The temporary download file could not be removed.");
            }
            DownloadUpdate {
                id: task.id.clone(),
                file_name: task.file_name.clone(),
                status: DownloadStatus::Failed,
                bytes_received: error.bytes_received,
                total_bytes: error.total_bytes,
                bytes_per_second: 0,
                error: Some(message),
            }
        }
    };

    finish_download(&app, &manager, update).await;
}

fn failed_update(task: &QueuedDownload, message: &str) -> DownloadUpdate {
    DownloadUpdate {
        id: task.id.clone(),
        file_name: task.file_name.clone(),
        status: DownloadStatus::Failed,
        bytes_received: 0,
        total_bytes: None,
        bytes_per_second: 0,
        error: Some(message.to_string()),
    }
}

async fn finish_download(app: &AppHandle, manager: &DownloadManager, update: DownloadUpdate) {
    if let Err(error) = manager.store.save(update.clone()).await {
        log::error!("Failed to persist the final download status: {error}");
    }
    emit_update(app, update.clone());
    match manager.finish_task(&update.id) {
        Ok(ready) => launch_ready_downloads(app, manager.clone(), ready),
        Err(error) => log::error!("Could not schedule the next download: {error}"),
    }
}

#[tauri::command]
async fn list_downloads(
    manager: State<'_, DownloadManager>,
) -> Result<Vec<DownloadUpdate>, String> {
    manager.store.list().await
}

#[tauri::command]
fn set_download_limit(
    app: AppHandle,
    manager: State<'_, DownloadManager>,
    limit: usize,
) -> Result<(), String> {
    if !(1..=10).contains(&limit) {
        return Err("The concurrent download limit must be between 1 and 10.".into());
    }
    let ready = manager.set_concurrency_limit(limit)?;
    launch_ready_downloads(&app, manager.inner().clone(), ready);
    Ok(())
}

#[tauri::command]
fn pause_download(manager: State<'_, DownloadManager>, id: String) -> Result<(), String> {
    let control = manager.active_control(&id)?;
    if *control.pause.borrow() {
        return Err("That download is already paused.".into());
    }

    control
        .pause
        .send(true)
        .map_err(|_| "That download is no longer active.".to_string())
}

#[tauri::command]
fn resume_download(manager: State<'_, DownloadManager>, id: String) -> Result<(), String> {
    let control = manager.active_control(&id)?;
    if !*control.pause.borrow() {
        return Err("That download is not paused.".into());
    }

    control
        .pause
        .send(false)
        .map_err(|_| "That download is no longer active.".to_string())
}

#[tauri::command]
async fn cancel_download(
    app: AppHandle,
    manager: State<'_, DownloadManager>,
    id: String,
) -> Result<(), String> {
    if let Some(task) = manager.remove_queued(&id)? {
        let update = DownloadUpdate {
            id,
            file_name: task.file_name,
            status: DownloadStatus::Cancelled,
            bytes_received: 0,
            total_bytes: None,
            bytes_per_second: 0,
            error: None,
        };
        emit_update(&app, update.clone());
        manager.store.save(update).await?;
        return Ok(());
    }

    let control = manager.active_control(&id)?;
    control.cancellation.cancel();
    Ok(())
}

fn parse_download_url(raw_url: &str) -> Result<Url, String> {
    let url =
        Url::parse(raw_url.trim()).map_err(|_| "Enter a valid HTTP or HTTPS URL.".to_string())?;

    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err("Only HTTP and HTTPS download links are supported.".into());
    }

    if !url.username().is_empty() || url.password().is_some() {
        return Err("Credentials embedded in URLs are not supported yet.".into());
    }

    Ok(url)
}

fn emit_update(app: &AppHandle, update: DownloadUpdate) {
    if let Err(error) = app.emit(DOWNLOAD_UPDATE_EVENT, update) {
        log::error!("Failed to send a download update to the UI: {error}");
    }
}

const MAX_DOWNLOAD_RETRIES: u8 = 3;

async fn download_with_retries(
    client: &Client,
    url: Url,
    temporary_path: &Path,
    cancellation: &CancellationToken,
    pause_updates: watch::Receiver<bool>,
    mut on_progress: impl FnMut(u64, Option<u64>, u64),
    mut on_state: impl FnMut(DownloadStatus, u64, Option<u64>),
) -> Result<TransferOutcome, TransferError> {
    let mut retries = 0;
    loop {
        let result = download_to_temp(
            client,
            url.clone(),
            temporary_path,
            cancellation,
            pause_updates.clone(),
            &mut on_progress,
            &mut on_state,
        )
        .await;

        match result {
            Err(error) if error.retryable && retries < MAX_DOWNLOAD_RETRIES => {
                retries += 1;
                let delay = Duration::from_millis(250_u64 << (retries - 1));
                on_state(
                    DownloadStatus::Retrying,
                    error.bytes_received,
                    error.total_bytes,
                );

                tokio::select! {
                    _ = cancellation.cancelled() => {
                        return Ok(TransferOutcome::Cancelled {
                            bytes_received: error.bytes_received,
                            total_bytes: error.total_bytes,
                        });
                    }
                    _ = tokio::time::sleep(delay) => {}
                }

                truncate_temporary_file(temporary_path).await.map_err(|_| {
                    TransferError::new(
                        "The partial download could not be reset before retrying.",
                        0,
                        None,
                    )
                })?;
                on_progress(0, None, 0);
                on_state(DownloadStatus::Downloading, 0, None);
            }
            other => return other,
        }
    }
}

fn is_retryable_http_status(status: StatusCode) -> bool {
    status == StatusCode::REQUEST_TIMEOUT
        || status == StatusCode::TOO_MANY_REQUESTS
        || status.is_server_error()
}

async fn truncate_temporary_file(path: &Path) -> io::Result<()> {
    let file = OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(path)
        .await?;
    file.sync_all().await
}

async fn download_to_temp(
    client: &Client,
    url: Url,
    temporary_path: &Path,
    cancellation: &CancellationToken,
    mut pause_updates: watch::Receiver<bool>,
    mut on_progress: impl FnMut(u64, Option<u64>, u64),
    mut on_state: impl FnMut(DownloadStatus, u64, Option<u64>),
) -> Result<TransferOutcome, TransferError> {
    let mut bytes_received = 0_u64;
    let mut total_bytes = None;
    let mut validator: Option<ResourceValidator> = None;
    let mut previous_bytes = 0_u64;
    let mut last_report = Instant::now();

    'request: loop {
        if cancellation.is_cancelled() {
            return Ok(TransferOutcome::Cancelled {
                bytes_received,
                total_bytes,
            });
        }

        if *pause_updates.borrow_and_update() {
            on_state(DownloadStatus::Paused, bytes_received, total_bytes);
            if !wait_until_resumed(&mut pause_updates, cancellation).await {
                return Ok(TransferOutcome::Cancelled {
                    bytes_received,
                    total_bytes,
                });
            }
            previous_bytes = bytes_received;
            last_report = Instant::now();
            on_state(DownloadStatus::Downloading, bytes_received, total_bytes);
        }

        let range_requested = bytes_received > 0 && validator.is_some();
        let mut request = client.get(url.clone());
        if range_requested {
            request = request.header(RANGE, format!("bytes={bytes_received}-"));
            if let Some(resource_validator) = &validator {
                request = request.header(IF_RANGE, resource_validator.value.clone());
            }
        }

        let mut response = tokio::select! {
            _ = cancellation.cancelled() => {
                return Ok(TransferOutcome::Cancelled {
                    bytes_received,
                    total_bytes,
                });
            }
            changed = pause_updates.changed() => {
                if changed.is_err() {
                    return Err(TransferError::new(
                        "Download controls are no longer available.",
                        bytes_received,
                        total_bytes,
                    ));
                }
                if *pause_updates.borrow_and_update() {
                    on_state(DownloadStatus::Paused, bytes_received, total_bytes);
                    if !wait_until_resumed(&mut pause_updates, cancellation).await {
                        return Ok(TransferOutcome::Cancelled {
                            bytes_received,
                            total_bytes,
                        });
                    }
                    previous_bytes = bytes_received;
                    last_report = Instant::now();
                    on_state(DownloadStatus::Downloading, bytes_received, total_bytes);
                }
                continue 'request;
            }
            result = request.send() => {
                result.map_err(|error| {
                    let retryable = error.is_timeout() || error.is_connect() || error.is_body();
                    TransferError::new(
                        error.without_url().to_string(),
                        bytes_received,
                        total_bytes,
                    )
                    .with_retryable(retryable)
                })?
            }
        };

        let status = response.status();
        let mut append = false;
        if range_requested {
            match status {
                StatusCode::PARTIAL_CONTENT => {
                    let range = response
                        .headers()
                        .get(CONTENT_RANGE)
                        .and_then(parse_content_range);
                    let range_is_valid = range.is_some_and(|(start, end, total)| {
                        start == bytes_received
                            && end >= start
                            && total.is_none_or(|total| end < total)
                            && total.is_none_or(|range_total| {
                                total_bytes.is_none_or(|expected| expected == range_total)
                            })
                            && validator.as_ref().is_none_or(|expected| {
                                validator_matches(response.headers(), expected)
                            })
                    });
                    if !range_is_valid {
                        on_progress(0, None, 0);
                        bytes_received = 0;
                        total_bytes = None;
                        validator = None;
                        continue 'request;
                    }
                    if let Some((_, _, range_total)) = range {
                        total_bytes = range_total.or(total_bytes);
                    }
                    append = true;
                }
                StatusCode::OK | StatusCode::RANGE_NOT_SATISFIABLE => {
                    total_bytes = None;
                    validator = None;
                    if status == StatusCode::RANGE_NOT_SATISFIABLE {
                        on_progress(0, None, 0);
                        bytes_received = 0;
                        continue 'request;
                    }
                }
                _ if !status.is_success() => {
                    return Err(TransferError::new(
                        format!("The server returned HTTP {}.", status.as_u16()),
                        bytes_received,
                        response.content_length(),
                    )
                    .with_retryable(is_retryable_http_status(status)));
                }
                _ => {
                    total_bytes = None;
                    validator = None;
                }
            }
        } else if !status.is_success() || status == StatusCode::PARTIAL_CONTENT {
            return Err(TransferError::new(
                format!("The server returned HTTP {}.", status.as_u16()),
                bytes_received,
                response.content_length(),
            )
            .with_retryable(is_retryable_http_status(status)));
        }

        if !append {
            let restarting = bytes_received > 0;
            bytes_received = 0;
            total_bytes = response.content_length();
            validator = get_resource_validator(response.headers());
            if restarting {
                on_progress(0, total_bytes, 0);
            }
        }

        let mut options = OpenOptions::new();
        if append {
            options.append(true);
        } else {
            options.write(true).truncate(true);
        }
        let mut file = options.open(temporary_path).await.map_err(|_| {
            TransferError::new(
                "The temporary download file could not be opened.",
                bytes_received,
                total_bytes,
            )
        })?;

        loop {
            let chunk = tokio::select! {
                _ = cancellation.cancelled() => {
                    return Ok(TransferOutcome::Cancelled {
                        bytes_received,
                        total_bytes,
                    });
                }
                changed = pause_updates.changed() => {
                    if changed.is_err() {
                        return Err(TransferError::new(
                            "Download controls are no longer available.",
                            bytes_received,
                            total_bytes,
                        ));
                    }
                    if *pause_updates.borrow_and_update() {
                        file.flush().await.map_err(|_| {
                            TransferError::new(
                                "The partial download could not be saved.",
                                bytes_received,
                                total_bytes,
                            )
                        })?;
                        file.sync_all().await.map_err(|_| {
                            TransferError::new(
                                "The partial download could not be saved.",
                                bytes_received,
                                total_bytes,
                            )
                        })?;
                        drop(file);
                        on_state(DownloadStatus::Paused, bytes_received, total_bytes);
                        if !wait_until_resumed(&mut pause_updates, cancellation).await {
                            return Ok(TransferOutcome::Cancelled {
                                bytes_received,
                                total_bytes,
                            });
                        }
                        previous_bytes = bytes_received;
                        last_report = Instant::now();
                        on_state(DownloadStatus::Downloading, bytes_received, total_bytes);
                        continue 'request;
                    }
                    continue;
                }
                result = response.chunk() => result.map_err(|error| {
                    TransferError::new(error.without_url().to_string(), bytes_received, total_bytes)
                        .with_retryable(true)
                })?,
            };

            let Some(chunk) = chunk else {
                break;
            };

            tokio::select! {
                _ = cancellation.cancelled() => {
                    return Ok(TransferOutcome::Cancelled {
                        bytes_received,
                        total_bytes,
                    });
                }
                result = file.write_all(&chunk) => {
                    result.map_err(|_| {
                        TransferError::new(
                            "The file could not be written to the selected folder.",
                            bytes_received,
                            total_bytes,
                        )
                    })?;
                }
            }

            bytes_received = bytes_received.saturating_add(chunk.len() as u64);
            let elapsed = last_report.elapsed();
            if elapsed >= Duration::from_millis(100) {
                let speed =
                    bytes_received.saturating_sub(previous_bytes) as f64 / elapsed.as_secs_f64();
                on_progress(bytes_received, total_bytes, speed as u64);
                previous_bytes = bytes_received;
                last_report = Instant::now();
            }
        }

        if total_bytes.is_some_and(|total| total != bytes_received) {
            return Err(TransferError::new(
                "The connection ended before the complete file was received.",
                bytes_received,
                total_bytes,
            )
            .with_retryable(true));
        }

        file.flush().await.map_err(|_| {
            TransferError::new(
                "The downloaded file could not be finalized.",
                bytes_received,
                total_bytes,
            )
        })?;
        file.sync_all().await.map_err(|_| {
            TransferError::new(
                "The downloaded file could not be finalized.",
                bytes_received,
                total_bytes,
            )
        })?;
        drop(file);

        return Ok(TransferOutcome::Completed {
            bytes_received,
            total_bytes,
        });
    }
}

async fn wait_until_resumed(
    pause_updates: &mut watch::Receiver<bool>,
    cancellation: &CancellationToken,
) -> bool {
    loop {
        if cancellation.is_cancelled() {
            return false;
        }
        if !*pause_updates.borrow_and_update() {
            return true;
        }

        tokio::select! {
            _ = cancellation.cancelled() => return false,
            changed = pause_updates.changed() => {
                if changed.is_err() {
                    return false;
                }
            }
        }
    }
}

#[derive(Clone)]
struct ResourceValidator {
    header: HeaderName,
    value: HeaderValue,
}

fn get_resource_validator(headers: &reqwest::header::HeaderMap) -> Option<ResourceValidator> {
    if let Some(value) = headers
        .get(ETAG)
        .filter(|value| !value.as_bytes().starts_with(b"W/"))
    {
        return Some(ResourceValidator {
            header: ETAG,
            value: value.clone(),
        });
    }

    headers.get(LAST_MODIFIED).map(|value| ResourceValidator {
        header: LAST_MODIFIED,
        value: value.clone(),
    })
}

fn validator_matches(headers: &reqwest::header::HeaderMap, expected: &ResourceValidator) -> bool {
    headers
        .get(&expected.header)
        .is_some_and(|value| value == &expected.value)
}

fn parse_content_range(value: &HeaderValue) -> Option<(u64, u64, Option<u64>)> {
    let value = value.to_str().ok()?;
    let (unit, range_and_total) = value.split_once(' ')?;
    if unit != "bytes" {
        return None;
    }
    let (range, total) = range_and_total.split_once('/')?;
    let (start, end) = range.split_once('-')?;
    let start = start.parse().ok()?;
    let end = end.parse().ok()?;
    let total = if total == "*" {
        None
    } else {
        Some(total.parse().ok()?)
    };

    Some((start, end, total))
}

fn persist_without_overwrite(
    temporary_path: TempPath,
    destination: &Path,
) -> Result<(), (io::ErrorKind, TempPath)> {
    temporary_path
        .persist_noclobber(destination)
        .map_err(|error| (error.error.kind(), error.path))
}

fn cleanup_temporary_file(temporary_path: TempPath) -> io::Result<()> {
    temporary_path.close()
}

#[cfg(test)]
mod tests {
    use std::{
        io::{Read, Write},
        net::{TcpListener, TcpStream},
        path::Path,
        sync::atomic::{AtomicUsize, Ordering},
        thread,
    };

    use super::*;

    #[test]
    fn scheduler_starts_downloads_fifo_up_to_the_concurrency_limit() {
        let task = |id: &str| QueuedDownload {
            id: id.to_string(),
            url: Url::parse("https://example.com/file.zip").unwrap(),
            destination: PathBuf::from(format!("C:\\downloads\\{id}.zip")),
            file_name: format!("{id}.zip"),
        };
        let mut state = DownloadState {
            active: HashMap::new(),
            queued: VecDeque::from([task("first"), task("second"), task("third")]),
            concurrency_limit: 2,
        };

        let first_batch = take_ready_downloads(&mut state);
        assert_eq!(
            first_batch
                .iter()
                .map(|download| download.task.id.as_str())
                .collect::<Vec<_>>(),
            ["first", "second"]
        );
        assert_eq!(state.active.len(), 2);
        assert_eq!(
            state
                .queued
                .front()
                .expect("one download should remain queued")
                .id,
            "third"
        );

        state.active.remove("first");
        let next_batch = take_ready_downloads(&mut state);
        assert_eq!(next_batch[0].task.id, "third");
        assert_eq!(state.active.len(), 2);
        assert!(state.queued.is_empty());
    }

    #[test]
    fn removing_a_queued_download_preserves_the_order_of_remaining_tasks() {
        let task = |id: &str| QueuedDownload {
            id: id.to_string(),
            url: Url::parse("https://example.com/file.zip").unwrap(),
            destination: PathBuf::from(format!("C:\\downloads\\{id}.zip")),
            file_name: format!("{id}.zip"),
        };
        let mut state = DownloadState {
            active: HashMap::new(),
            queued: VecDeque::from([task("first"), task("cancelled"), task("last")]),
            concurrency_limit: 1,
        };

        assert_eq!(
            remove_queued_task(&mut state, "cancelled")
                .expect("queued task should be found")
                .id,
            "cancelled"
        );
        assert_eq!(
            state
                .queued
                .iter()
                .map(|task| task.id.as_str())
                .collect::<Vec<_>>(),
            ["first", "last"]
        );
        assert!(remove_queued_task(&mut state, "missing").is_none());
    }

    #[test]
    fn accepts_only_http_and_https_urls_without_embedded_credentials() {
        assert!(parse_download_url("https://example.com/file.zip").is_ok());
        assert!(parse_download_url("http://127.0.0.1/file.zip").is_ok());
        assert!(parse_download_url("ftp://example.com/file.zip").is_err());
        assert!(parse_download_url("https://user:pass@example.com/file.zip").is_err());
    }

    #[test]
    fn requires_a_matching_validator_before_appending_a_range_response() {
        let mut initial_headers = reqwest::header::HeaderMap::new();
        initial_headers.insert(ETAG, HeaderValue::from_static("\"v1\""));
        let validator = get_resource_validator(&initial_headers)
            .expect("strong ETag should be selected as the resource validator");

        let mut matching_headers = reqwest::header::HeaderMap::new();
        matching_headers.insert(ETAG, HeaderValue::from_static("\"v1\""));
        assert!(validator_matches(&matching_headers, &validator));

        let mut changed_headers = reqwest::header::HeaderMap::new();
        changed_headers.insert(ETAG, HeaderValue::from_static("\"v2\""));
        assert!(!validator_matches(&changed_headers, &validator));
        assert!(!validator_matches(
            &reqwest::header::HeaderMap::new(),
            &validator
        ));
    }

    #[tokio::test]
    async fn streams_response_to_file_and_reports_final_size() {
        let body = b"fluxget";
        let url = serve_once(body);
        let directory = tempfile::tempdir().expect("temporary directory should be created");
        let temporary_path = create_temp_path(directory.path());
        let destination = directory.path().join("download.bin");
        let client = Client::builder()
            .no_proxy()
            .build()
            .expect("test HTTP client should be created");
        let (_pause_control, pause_updates) = watch::channel(false);

        let outcome = download_to_temp(
            &client,
            url,
            &temporary_path,
            &CancellationToken::new(),
            pause_updates,
            |_, _, _| {},
            |_, _, _| {},
        )
        .await
        .expect("local HTTP transfer should succeed");

        assert!(matches!(
            outcome,
            TransferOutcome::Completed {
                bytes_received: 7,
                total_bytes: Some(7)
            }
        ));
        persist_without_overwrite(temporary_path, &destination)
            .expect("completed file should be finalized");
        assert_eq!(
            std::fs::read(destination).expect("completed file should be readable"),
            body
        );
    }

    #[tokio::test]
    async fn rejects_http_error_responses() {
        let url = serve_with_status("404 Not Found", b"missing");
        let directory = tempfile::tempdir().expect("temporary directory should be created");
        let temporary_path = create_temp_path(directory.path());
        let client = Client::builder()
            .no_proxy()
            .build()
            .expect("test HTTP client should be created");
        let (_pause_control, pause_updates) = watch::channel(false);

        let error = download_to_temp(
            &client,
            url,
            &temporary_path,
            &CancellationToken::new(),
            pause_updates,
            |_, _, _| {},
            |_, _, _| {},
        )
        .await
        .expect_err("HTTP error response must fail the transfer");

        assert!(error.message.contains("HTTP 404"));
        assert!(!error.retryable);
        cleanup_temporary_file(temporary_path).expect("failed temporary file should be removed");
    }

    #[tokio::test]
    async fn retries_transient_http_errors_and_succeeds() {
        let (url, server) = serve_status_sequence(vec!["503 Service Unavailable", "200 OK"]);
        let directory = tempfile::tempdir().expect("temporary directory should be created");
        let temporary_path = create_temp_path(directory.path());
        let client = Client::builder()
            .no_proxy()
            .build()
            .expect("test HTTP client should be created");
        let cancellation = CancellationToken::new();
        let (_pause_control, pause_updates) = watch::channel(false);
        let retries = Arc::new(AtomicUsize::new(0));
        let retry_counter = Arc::clone(&retries);

        let outcome = download_with_retries(
            &client,
            url,
            &temporary_path,
            &cancellation,
            pause_updates,
            |_, _, _| {},
            move |status, _, _| {
                if matches!(status, DownloadStatus::Retrying) {
                    retry_counter.fetch_add(1, Ordering::Relaxed);
                }
            },
        )
        .await
        .expect("retry should recover from a temporary server error");

        assert!(matches!(
            outcome,
            TransferOutcome::Completed {
                bytes_received: 7,
                total_bytes: Some(7)
            }
        ));
        assert_eq!(retries.load(Ordering::Relaxed), 1);
        assert_eq!(
            server.join().expect("test server should finish"),
            2,
            "one retry should produce two total requests"
        );
        assert_eq!(
            std::fs::read(temporary_path.to_path_buf()).expect("retried file should be readable"),
            b"success"
        );
        cleanup_temporary_file(temporary_path).expect("temporary file should be removed");
    }

    #[tokio::test]
    async fn caps_retries_after_three_attempts() {
        let (url, server) = serve_status_sequence(vec![
            "503 Service Unavailable",
            "503 Service Unavailable",
            "503 Service Unavailable",
            "503 Service Unavailable",
        ]);
        let directory = tempfile::tempdir().expect("temporary directory should be created");
        let temporary_path = create_temp_path(directory.path());
        let client = Client::builder()
            .no_proxy()
            .build()
            .expect("test HTTP client should be created");
        let (_pause_control, pause_updates) = watch::channel(false);
        let retries = Arc::new(AtomicUsize::new(0));
        let retry_counter = Arc::clone(&retries);

        let error = download_with_retries(
            &client,
            url,
            &temporary_path,
            &CancellationToken::new(),
            pause_updates,
            |_, _, _| {},
            move |status, _, _| {
                if matches!(status, DownloadStatus::Retrying) {
                    retry_counter.fetch_add(1, Ordering::Relaxed);
                }
            },
        )
        .await
        .expect_err("retries should stop after the configured limit");

        assert!(error.message.contains("HTTP 503"));
        assert_eq!(retries.load(Ordering::Relaxed), 3);
        assert_eq!(
            server.join().expect("test server should finish"),
            4,
            "three retries means four total requests"
        );
        cleanup_temporary_file(temporary_path).expect("temporary file should be removed");
    }

    #[tokio::test]
    async fn cancelled_transfer_does_not_make_a_network_request() {
        let directory = tempfile::tempdir().expect("temporary directory should be created");
        let temporary_path = create_temp_path(directory.path());
        let client = Client::builder()
            .no_proxy()
            .build()
            .expect("test HTTP client should be created");
        let cancellation = CancellationToken::new();
        let (_pause_control, pause_updates) = watch::channel(false);
        cancellation.cancel();

        let outcome = download_to_temp(
            &client,
            Url::parse("http://127.0.0.1:1/file").expect("test URL should be valid"),
            &temporary_path,
            &cancellation,
            pause_updates,
            |_, _, _| {},
            |_, _, _| {},
        )
        .await
        .expect("pre-cancelled task should stop cleanly");

        assert!(matches!(outcome, TransferOutcome::Cancelled { .. }));
        cleanup_temporary_file(temporary_path).expect("cancelled temporary file should be removed");
    }

    #[tokio::test]
    async fn cancels_while_waiting_for_response_headers() {
        let listener =
            TcpListener::bind("127.0.0.1:0").expect("local test server should bind a port");
        let address = listener
            .local_addr()
            .expect("local test server should have an address");
        let (accepted_sender, accepted_receiver) = std::sync::mpsc::channel();
        let (release_sender, release_receiver) = std::sync::mpsc::channel();
        thread::spawn(move || {
            let (_stream, _) = listener
                .accept()
                .expect("local test server should accept the request");
            let _ = accepted_sender.send(());
            let _ = release_receiver.recv_timeout(Duration::from_secs(2));
        });

        let directory = tempfile::tempdir().expect("temporary directory should be created");
        let temporary_path = create_temp_path(directory.path());
        let client = Client::builder()
            .no_proxy()
            .build()
            .expect("test HTTP client should be created");
        let cancellation = CancellationToken::new();
        let (_pause_control, pause_updates) = watch::channel(false);
        let transfer_path = temporary_path.to_path_buf();
        let transfer_url = Url::parse(&format!("http://{address}/file"))
            .expect("local test server URL should be valid");
        let transfer_client = client.clone();
        let transfer_cancellation = cancellation.clone();
        let transfer = tokio::spawn(async move {
            download_to_temp(
                &transfer_client,
                transfer_url,
                &transfer_path,
                &transfer_cancellation,
                pause_updates,
                |_, _, _| {},
                |_, _, _| {},
            )
            .await
        });
        tokio::task::spawn_blocking(move || accepted_receiver.recv())
            .await
            .expect("server accept wait should complete")
            .expect("local test server should accept the request");

        cancellation.cancel();
        let outcome = transfer
            .await
            .expect("cancelled transfer task should complete")
            .expect("cancelled transfer should stop cleanly");
        assert!(matches!(outcome, TransferOutcome::Cancelled { .. }));
        let _ = release_sender.send(());
        cleanup_temporary_file(temporary_path).expect("cancelled temporary file should be removed");
    }

    #[tokio::test]
    async fn resumes_with_range_and_matching_validator() {
        let (outcome, file, request) = pause_and_resume(
            "ETag: \"v1\"\r\n",
            "HTTP/1.1 206 Partial Content\r\nContent-Length: 5\r\nContent-Range: bytes 5-9/10\r\nETag: \"v1\"\r\nConnection: close\r\n\r\n",
            b"world",
        )
        .await;

        assert!(matches!(
            outcome,
            TransferOutcome::Completed {
                bytes_received: 10,
                total_bytes: Some(10)
            }
        ));
        assert!(request.to_ascii_lowercase().contains("range: bytes=5-"));
        assert!(request.contains("if-range: \"v1\""));
        assert_eq!(file, b"helloworld");
    }

    #[tokio::test]
    async fn restarts_from_zero_when_server_cannot_safely_resume() {
        let (outcome, file, request) = pause_and_resume(
            "ETag: \"v1\"\r\n",
            "HTTP/1.1 200 OK\r\nContent-Length: 10\r\nETag: \"v2\"\r\nConnection: close\r\n\r\n",
            b"newcontent",
        )
        .await;

        assert!(matches!(
            outcome,
            TransferOutcome::Completed {
                bytes_received: 10,
                total_bytes: Some(10)
            }
        ));
        assert!(request.to_ascii_lowercase().contains("range: bytes=5-"));
        assert_eq!(file, b"newcontent");
    }

    #[tokio::test]
    async fn restarts_from_zero_when_source_has_no_validator() {
        let (outcome, file, request) = pause_and_resume(
            "",
            "HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\n",
            b"newcontent",
        )
        .await;

        assert!(matches!(
            outcome,
            TransferOutcome::Completed {
                bytes_received: 10,
                total_bytes: Some(10)
            }
        ));
        assert!(!request.to_ascii_lowercase().contains("range:"));
        assert_eq!(file, b"newcontent");
    }

    #[test]
    fn finalization_never_overwrites_an_existing_file() {
        let directory = tempfile::tempdir().expect("temporary directory should be created");
        let destination = directory.path().join("existing.bin");
        std::fs::write(&destination, b"keep").expect("existing file should be created");
        let temporary_path = create_temp_path(directory.path());

        let (kind, temporary_path) = persist_without_overwrite(temporary_path, &destination)
            .expect_err("existing destination must not be overwritten");

        assert_eq!(kind, io::ErrorKind::AlreadyExists);
        cleanup_temporary_file(temporary_path).expect("failed temporary file should be removed");
        assert_eq!(
            std::fs::read(destination).expect("existing file should remain"),
            b"keep"
        );
    }

    fn create_temp_path(directory: &Path) -> TempPath {
        Builder::new()
            .prefix(".fluxget-")
            .suffix(".part")
            .tempfile_in(directory)
            .expect("temporary download file should be created")
            .into_temp_path()
    }

    async fn pause_and_resume(
        initial_validator: &'static str,
        resumed_response: &'static str,
        resumed_body: &'static [u8],
    ) -> (TransferOutcome, Vec<u8>, String) {
        let listener =
            TcpListener::bind("127.0.0.1:0").expect("local test server should bind a port");
        let address = listener
            .local_addr()
            .expect("local test server should have an address");
        let (release_sender, release_receiver) = std::sync::mpsc::channel();
        let (request_sender, request_receiver) = std::sync::mpsc::channel();
        let server = thread::spawn(move || {
            let (mut first_stream, _) = listener
                .accept()
                .expect("local test server should accept the initial request");
            let _ = read_request(&mut first_stream);
            let initial_headers = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: 10\r\nAccept-Ranges: bytes\r\n{initial_validator}Connection: close\r\n\r\n"
            );
            first_stream
                .write_all(initial_headers.as_bytes())
                .expect("local test server should write initial headers");
            first_stream.flush().expect("headers should be flushed");
            thread::sleep(Duration::from_millis(250));
            first_stream
                .write_all(b"hello")
                .expect("local test server should write the first part");
            first_stream
                .flush()
                .expect("partial body should be flushed");
            let _ = release_receiver.recv_timeout(Duration::from_secs(5));
            drop(first_stream);

            let (mut resumed_stream, _) = listener
                .accept()
                .expect("local test server should accept the resumed request");
            let request = read_request(&mut resumed_stream);
            let _ = request_sender.send(request);
            resumed_stream
                .write_all(resumed_response.as_bytes())
                .expect("local test server should write resumed headers");
            resumed_stream
                .write_all(resumed_body)
                .expect("local test server should write resumed body");
        });

        let directory = tempfile::tempdir().expect("temporary directory should be created");
        let temporary_path = create_temp_path(directory.path());
        let transfer_path = temporary_path.to_path_buf();
        let client = Client::builder()
            .no_proxy()
            .build()
            .expect("test HTTP client should be created");
        let cancellation = CancellationToken::new();
        let (pause_control, pause_updates) = watch::channel(false);
        let (progress_sender, progress_receiver) = std::sync::mpsc::channel();
        let (state_sender, state_receiver) = std::sync::mpsc::channel();
        let transfer = tokio::spawn(async move {
            download_to_temp(
                &client,
                Url::parse(&format!("http://{address}/file"))
                    .expect("local test server URL should be valid"),
                &transfer_path,
                &cancellation,
                pause_updates,
                move |bytes, _, _| {
                    let _ = progress_sender.send(bytes);
                },
                move |status, _, _| {
                    let _ = state_sender.send(status);
                },
            )
            .await
        });

        tokio::task::spawn_blocking(move || progress_receiver.recv_timeout(Duration::from_secs(5)))
            .await
            .expect("progress wait should complete")
            .expect("partial download should report progress");
        pause_control
            .send(true)
            .expect("active download should accept a pause");
        let paused_status = tokio::task::spawn_blocking(move || {
            state_receiver.recv_timeout(Duration::from_secs(5))
        })
        .await
        .expect("pause status wait should complete")
        .expect("download should report its paused state");
        assert!(matches!(paused_status, DownloadStatus::Paused));

        let _ = release_sender.send(());
        pause_control
            .send(false)
            .expect("paused download should accept a resume");
        let request = tokio::task::spawn_blocking(move || {
            request_receiver.recv_timeout(Duration::from_secs(5))
        })
        .await
        .expect("resumed request wait should complete")
        .expect("server should receive the resumed request");
        let outcome = transfer
            .await
            .expect("download task should complete")
            .expect("download should complete successfully");
        let file = std::fs::read(temporary_path.to_path_buf())
            .expect("temporary file should contain the complete data");
        cleanup_temporary_file(temporary_path).expect("temporary file should be removed");
        server
            .join()
            .expect("local test server should finish normally");

        (outcome, file, request)
    }

    fn read_request(stream: &mut TcpStream) -> String {
        let mut request = Vec::new();
        let mut byte = [0_u8; 1];
        while !request.ends_with(b"\r\n\r\n") {
            if stream.read_exact(&mut byte).is_err() {
                break;
            }
            request.push(byte[0]);
        }
        String::from_utf8_lossy(&request).into_owned()
    }

    fn serve_once(body: &'static [u8]) -> Url {
        serve_with_status("200 OK", body)
    }

    fn serve_with_status(status: &'static str, body: &'static [u8]) -> Url {
        let listener =
            TcpListener::bind("127.0.0.1:0").expect("local test server should bind a port");
        let address = listener
            .local_addr()
            .expect("local test server should have an address");

        thread::spawn(move || {
            let (mut stream, _) = listener
                .accept()
                .expect("local test server should accept the request");
            let mut request = [0_u8; 1024];
            let _ = stream.read(&mut request);
            write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            )
            .expect("local test server should write response headers");
            stream
                .write_all(body)
                .expect("local test server should write response body");
        });

        Url::parse(&format!("http://{address}/file"))
            .expect("local test server URL should be valid")
    }

    fn serve_status_sequence(statuses: Vec<&'static str>) -> (Url, thread::JoinHandle<usize>) {
        let listener =
            TcpListener::bind("127.0.0.1:0").expect("local test server should bind a port");
        let address = listener
            .local_addr()
            .expect("local test server should have an address");
        let server = thread::spawn(move || {
            let mut requests = 0;
            for status in statuses {
                let (mut stream, _) = listener
                    .accept()
                    .expect("local test server should accept a request");
                let _ = read_request(&mut stream);
                let body = if status == "200 OK" {
                    b"success".as_slice()
                } else {
                    b"".as_slice()
                };
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                )
                .expect("test server should write response headers");
                stream
                    .write_all(body)
                    .expect("test server should write response body");
                requests += 1;
            }
            requests
        });

        (
            Url::parse(&format!("http://{address}/file"))
                .expect("local test server URL should be valid"),
            server,
        )
    }
}
