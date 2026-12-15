mod download_store;
mod downloads;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let database_path = app.path().app_data_dir()?.join("fluxget.sqlite3");
            let store = download_store::DownloadStore::open(&database_path)
                .map_err(|error| std::io::Error::new(std::io::ErrorKind::Other, error))?;
            let manager = downloads::DownloadManager::new(store)
                .map_err(|error| std::io::Error::new(std::io::ErrorKind::Other, error))?;
            app.manage(manager);
            log::info!("FluxGet desktop application started");
            Ok(())
        });

    downloads::register_commands(builder)
        .run(tauri::generate_context!())
        .expect("failed to run FluxGet");
}
