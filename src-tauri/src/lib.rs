mod config;
mod custom;
mod discover;
mod fsx;
mod games;
mod i18n;
mod process;
mod restore;
mod roots;
mod store;
mod transfer;

use roots::Roots;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Mutex;
use store::{Kind, Manifest, Store};
use tauri::{Manager, WebviewWindow};

/// Snapshot, restore, import and the other file operations run one at a time.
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

/// Shows a native dialog off the main thread, without holding the BUSY lock, so
/// the interface keeps refreshing while the dialog is open.
async fn dialog<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|_| "Errore interno".to_string())
}

fn file_dialog(window: &WebviewWindow) -> rfd::FileDialog {
    rfd::FileDialog::new().set_parent(window)
}

#[derive(Serialize)]
struct GameView {
    id: String,
    name: String,
    verified: bool,
    notes: games::Notes,
    /// Settings folder of a game added by the user.
    folder: Option<String>,
    /// Where the settings are on this PC (for every game), if found.
    location: Option<String>,
    detected: bool,
    running: bool,
    /// Settings files found now.
    files: usize,
    /// Presets (snapshots saved by the user).
    snapshots: usize,
    /// Creation time of the newest preset (ms since the epoch).
    last: Option<u64>,
}

#[tauri::command]
async fn games_list() -> Result<Vec<GameView>, String> {
    blocking(|| {
        let roots = Roots::system();
        let store = Store::system()?;
        let running = process::running().unwrap_or_default();
        games::catalog()?
            .into_iter()
            .map(|game| {
                let presets: Vec<Manifest> = store
                    .list(&game.id)?
                    .into_iter()
                    .filter(|m| m.kind == Kind::Manual)
                    .collect();
                let found = games::scan(&game, &roots).unwrap_or_default();
                Ok(GameView {
                    detected: games::detected(&game, &roots),
                    running: process::is_running(&game, &running),
                    files: found.len(),
                    location: games::location(&game, &roots, &found)
                        .map(|p| p.to_string_lossy().into_owned()),
                    snapshots: presets.len(),
                    last: presets.first().map(|m| m.created),
                    id: game.id,
                    name: game.name,
                    verified: game.verified,
                    notes: game.notes,
                    folder: game.folder,
                })
            })
            .collect()
    })
    .await
}

#[derive(Serialize)]
struct SnapshotView {
    #[serde(flatten)]
    manifest: Manifest,
    /// Every file of the snapshot is on disk with the same content.
    in_use: bool,
}

#[tauri::command]
async fn snapshots_list(game: String) -> Result<Vec<SnapshotView>, String> {
    blocking(move || {
        let game = games::lookup(&game)?;
        let current = store::current(&game, &Roots::system());
        Ok(Store::system()?
            .list(&game.id)?
            .into_iter()
            .map(|manifest| SnapshotView {
                in_use: store::in_use(&manifest, &current),
                manifest,
            })
            .collect())
    })
    .await
}

/// "Preset N" with the first N not used by another snapshot of the game.
fn next_name(existing: &[Manifest]) -> String {
    (1..)
        .map(|n| format!("Preset {n}"))
        .find(|name| !existing.iter().any(|m| m.name.as_deref() == Some(name)))
        .unwrap_or_else(|| "Preset".into())
}

#[tauri::command]
async fn snapshot_create(game: String, name: Option<String>) -> Result<Manifest, String> {
    blocking(move || {
        let game = games::lookup(&game)?;
        let store = Store::system()?;
        let name = match store::clean(name, store::NAME_MAX) {
            Some(name) => name,
            None => next_name(&store.list(&game.id)?),
        };
        store.snapshot(&game, &Roots::system(), Kind::Manual, Some(name), None)
    })
    .await
}

#[tauri::command]
async fn snapshot_rename(game: String, id: String, name: String) -> Result<Manifest, String> {
    blocking(move || Store::system()?.rename(&games::lookup(&game)?.id, &id, &name)).await
}

#[tauri::command]
async fn snapshot_restore(game: String, id: String) -> Result<restore::Outcome, String> {
    blocking(move || {
        let game = games::lookup(&game)?;
        let running = process::running()?;
        restore::restore(&Store::system()?, &game, &Roots::system(), &id, &running)
    })
    .await
}

#[tauri::command]
async fn snapshot_undo(game: String, backup: String) -> Result<restore::Outcome, String> {
    blocking(move || {
        let game = games::lookup(&game)?;
        let running = process::running()?;
        restore::undo(
            &Store::system()?,
            &game,
            &Roots::system(),
            &backup,
            &running,
        )
    })
    .await
}

#[tauri::command]
async fn snapshot_delete(game: String, id: String) -> Result<(), String> {
    blocking(move || Store::system()?.delete(&games::lookup(&game)?.id, &id)).await
}

#[tauri::command]
async fn game_add(
    name: String,
    folder: String,
    include: String,
    process: String,
) -> Result<String, String> {
    blocking(move || {
        let taken: Vec<String> = games::catalog()?.into_iter().map(|g| g.name).collect();
        let game = custom::add(
            &custom::system_dir()?,
            &taken,
            &name,
            &folder,
            &include,
            &process,
        )?;
        Ok(game.id)
    })
    .await
}

#[tauri::command]
async fn game_remove(id: String) -> Result<(), String> {
    blocking(move || {
        custom::remove(&custom::system_dir()?, &id)?;
        Store::system()?.remove_game(&id)
    })
    .await
}

/// Running games JLoadout does not know yet (store libraries only).
#[tauri::command]
async fn discover_running() -> Result<Vec<discover::Candidate>, String> {
    dialog(|| {
        let known = games::catalog()?
            .iter()
            .flat_map(|g| g.process.iter().map(|p| p.to_lowercase()))
            .collect();
        Ok(discover::candidates(&discover::programs(), &known))
    })
    .await?
}

/// Folders that may hold the settings of a running game found above.
#[tauri::command]
async fn discover_folders(name: String, path: String) -> Result<Vec<discover::Suggestion>, String> {
    dialog(move || {
        let program = PathBuf::from(&path);
        if discover::library_game(&program).as_deref() != Some(name.as_str()) {
            return Err(format!("Gioco sconosciuto: {name}"));
        }
        Ok(discover::suggest(&Roots::system(), &name, &program))
    })
    .await?
}

/// Opens the game's settings folder in Explorer. The folder is found here, never
/// taken from the interface.
#[tauri::command]
async fn open_folder(game: String) -> Result<(), String> {
    dialog(move || {
        let game = games::lookup(&game)?;
        let roots = Roots::system();
        let found = games::scan(&game, &roots).unwrap_or_default();
        let folder = games::location(&game, &roots, &found)
            .ok_or_else(|| format!("Cartella non trovata: {}", game.name))?;
        std::process::Command::new("explorer")
            .arg(&folder)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Cartella non aperta: {e}"))
    })
    .await?
}

#[tauri::command]
async fn pick_folder(window: WebviewWindow) -> Result<Option<String>, String> {
    dialog(move || {
        file_dialog(&window)
            .pick_folder()
            .map(|p| p.to_string_lossy().into_owned())
    })
    .await
}

/// The game's program: only its file name is kept (process check).
#[tauri::command]
async fn pick_program(window: WebviewWindow) -> Result<Option<String>, String> {
    dialog(move || {
        file_dialog(&window)
            .add_filter("exe", &["exe"])
            .pick_file()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
    })
    .await
}

/// Saves presets of a game to a `.jloadout` chosen by the user (all its presets if
/// `ids` is empty). Returns the file name, or nothing if the dialog was closed.
#[tauri::command]
async fn export_presets(
    window: WebviewWindow,
    game: String,
    ids: Vec<String>,
) -> Result<Option<String>, String> {
    let (bytes, suggested) = blocking(move || {
        let game = games::lookup(&game)?;
        let store = Store::system()?;
        let preset = match ids.as_slice() {
            [id] => store.load(&game.id, id)?.name,
            _ => None,
        };
        let custom = custom::get(&game.id)?;
        let bytes = transfer::export(&store, &game, custom, &ids)?;
        Ok((bytes, transfer::file_name(&game.name, preset.as_deref())))
    })
    .await?;
    let path = dialog(move || {
        file_dialog(&window)
            .set_file_name(suggested)
            .add_filter("JLoadout", &[transfer::EXTENSION])
            .save_file()
    })
    .await?;
    let Some(path) = path else { return Ok(None) };
    blocking(move || {
        fsx::write_atomic(&path, &bytes).map_err(|e| format!("Esportazione non riuscita: {e}"))?;
        Ok(path.file_name().map(|n| n.to_string_lossy().into_owned()))
    })
    .await
}

fn import_path(path: PathBuf) -> Result<transfer::Imported, String> {
    let ours = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(transfer::EXTENSION));
    if !ours {
        return Err("Il file non è un'esportazione di JLoadout.".into());
    }
    let size = std::fs::metadata(&path)
        .map_err(|e| format!("File non leggibile: {} ({e})", path.display()))?
        .len();
    if size > transfer::MAX_IMPORT {
        return Err("File troppo grande per un'importazione.".into());
    }
    let bytes = std::fs::read(&path)
        .map_err(|e| format!("File non leggibile: {} ({e})", path.display()))?;
    transfer::import(&Store::system()?, &custom::system_dir()?, &bytes)
}

#[tauri::command]
async fn import_pick(window: WebviewWindow) -> Result<Option<transfer::Imported>, String> {
    let path = dialog(move || {
        file_dialog(&window)
            .add_filter("JLoadout", &[transfer::EXTENSION])
            .pick_file()
    })
    .await?;
    let Some(path) = path else { return Ok(None) };
    blocking(move || import_path(path).map(Some)).await
}

/// A file dropped on the window.
#[tauri::command]
async fn import_file(path: String) -> Result<transfer::Imported, String> {
    blocking(move || import_path(PathBuf::from(path))).await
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
            snapshot_delete,
            game_add,
            game_remove,
            pick_folder,
            pick_program,
            snapshot_rename,
            snapshot_undo,
            export_presets,
            import_pick,
            import_file,
            discover_running,
            discover_folders,
            open_folder
        ])
        .run(tauri::generate_context!());
    if let Err(err) = result {
        eprintln!("JLoadout: {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str) -> Manifest {
        Manifest {
            format: store::FORMAT,
            id: "1".into(),
            game: "fortnite".into(),
            created: 1,
            kind: Kind::Manual,
            name: Some(name.into()),
            note: None,
            files: Vec::new(),
        }
    }

    #[test]
    fn default_names_skip_the_ones_in_use() {
        assert_eq!(next_name(&[]), "Preset 1");
        assert_eq!(
            next_name(&[named("Preset 1"), named("Preset 3")]),
            "Preset 2"
        );
    }
}
