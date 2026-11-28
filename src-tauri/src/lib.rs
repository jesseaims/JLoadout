mod config;
mod i18n;

use tauri::Manager;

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
            i18n::language_set
        ])
        .run(tauri::generate_context!());
    if let Err(err) = result {
        eprintln!("Jesse's Loadout: {err}");
        std::process::exit(1);
    }
}
