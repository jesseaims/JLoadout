mod config;
mod fsx;
mod games;
mod i18n;
mod process;
mod restore;
mod roots;
mod store;

use roots::Roots;
use serde::Serialize;
use std::sync::Mutex;
use store::{Kind, Manifest, Store};
use tauri::Manager;

/// Snapshot, restore and delete run one at a time.
static BUSY: Mutex<()> = Mutex::new(());

/// Runs blocking file work off the main thread, one operation at a time.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = BUSY.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        work()
    })
    .await
    .map_err(|_| "Errore interno".to_string())?
}

#[derive(Serialize)]
struct GameView {
    id: &'static str,
    name: &'static str,
    verified: bool,
    notes: &'static games::Notes,
    detected: bool,
    running: bool,
    /// Settings files found now.
    files: usize,
    snapshots: usize,
    /// Creation time of the newest snapshot (ms since the epoch).
    last: Option<u64>,
}

#[tauri::command]
async fn games_list() -> Result<Vec<GameView>, String> {
    blocking(|| {
        let roots = Roots::system();
        let store = Store::system()?;
        let running = process::running().unwrap_or_default();
        games::all()?
            .iter()
            .map(|game| {
                let snapshots = store.list(&game.id)?;
                Ok(GameView {
                    id: &game.id,
                    name: &game.name,
                    verified: game.verified,
                    notes: &game.notes,
                    detected: games::detected(game, &roots),
                    running: process::is_running(game, &running),
                    files: games::scan(game, &roots).map(|f| f.len()).unwrap_or(0),
                    snapshots: snapshots.len(),
                    last: snapshots.first().map(|m| m.created),
                })
            })
            .collect()
    })
    .await
}

#[tauri::command]
async fn snapshots_list(game: String) -> Result<Vec<Manifest>, String> {
    blocking(move || Store::system()?.list(&games::find(&game)?.id)).await
}

#[tauri::command]
async fn snapshot_create(game: String, name: Option<String>) -> Result<Manifest, String> {
    blocking(move || {
        let game = games::find(&game)?;
        Store::system()?.snapshot(game, &Roots::system(), Kind::Manual, name, None)
    })
    .await
}

#[tauri::command]
async fn snapshot_restore(game: String, id: String) -> Result<restore::Outcome, String> {
    blocking(move || {
        let game = games::find(&game)?;
        let running = process::running()?;
        restore::restore(&Store::system()?, game, &Roots::system(), &id, &running)
    })
    .await
}

#[tauri::command]
async fn snapshot_delete(game: String, id: String) -> Result<(), String> {
    blocking(move || Store::system()?.delete(&games::find(&game)?.id, &id)).await
}

pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            // A second launch brings the open window to the front instead.
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .invoke_handler(tauri::generate_handler![
            i18n::language_get,
            i18n::language_set,
            games_list,
            snapshots_list,
            snapshot_create,
            snapshot_restore,
            snapshot_delete
        ])
        .run(tauri::generate_context!());
    if let Err(err) = result {
        eprintln!("JLoadout: {err}");
        std::process::exit(1);
    }
}
