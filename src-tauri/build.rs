/// Every command registered in lib.rs (`generate_handler!`). Tauri creates an
/// `allow-<command>` permission for each, and a window may call only the ones its
/// capability file (capabilities/<window>.json) lists.
const COMMANDS: &[&str] = &[
    "language_get",
    "language_set",
    "games_list",
    "snapshots_list",
    "snapshot_create",
    "snapshot_restore",
    "snapshot_delete",
    "game_add",
    "game_remove",
    "pick_folder",
    "pick_program",
    "snapshot_rename",
    "snapshot_undo",
    "export_presets",
    "import_pick",
    "import_file",
    "discover_running",
    "discover_folders",
    "open_folder",
];

fn main() {
    // The icon is embedded in the program: rebuild when it changes (cargo would
    // otherwise reuse the old one).
    println!("cargo:rerun-if-changed=icon.ico");
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("failed to run the Tauri build script");
}
