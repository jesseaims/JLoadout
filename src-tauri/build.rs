/// Every command registered in lib.rs (`generate_handler!`). Tauri creates an
/// `allow-<command>` permission for each, and a window may call only the ones its
/// capability file (capabilities/<window>.json) lists.
const COMMANDS: &[&str] = &["language_get", "language_set"];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("failed to run the Tauri build script");
}
