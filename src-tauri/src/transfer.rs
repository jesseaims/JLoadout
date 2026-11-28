//! Moving presets between PCs: a `.jloadout` file is a JSON document with the
//! game, its snapshots and the file contents (base64). On import every file is
//! checked like a restore would: allowed by the game's definition, within the size
//! limits, matching its hash. Paths keep their account folders as saved.
use crate::custom::{self, Custom};
use crate::games::{self, Game, CUSTOM, MAX_FILE};
use crate::store::{self, Entry, Kind, Store};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::{Deserialize, Serialize};

pub const EXTENSION: &str = "jloadout";
const FORMAT: u32 = 1;
const APP: &str = "jloadout";
/// Largest file accepted by an import.
pub const MAX_IMPORT: u64 = 64 * 1024 * 1024;
const MAX_SNAPSHOTS: usize = 200;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Package {
    format: u32,
    app: String,
    exported: u64,
    game: PackedGame,
    snapshots: Vec<PackedSnapshot>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PackedGame {
    id: String,
    name: String,
    /// What the user chose for a game they added, so the other PC can add it too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    custom: Option<Custom>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PackedSnapshot {
    name: Option<String>,
    created: u64,
    files: Vec<PackedFile>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PackedFile {
    root: String,
    path: String,
    size: u64,
    sha256: String,
    data: String,
}

#[derive(Debug, Serialize)]
pub struct Imported {
    pub game: String,
    pub name: String,
    /// Snapshots added.
    pub added: usize,
    /// Snapshots already present with the same name and contents.
    pub skipped: usize,
}

/// The snapshots `ids` of `game` (all its presets if empty) as a `.jloadout`.
pub fn export(
    store: &Store,
    game: &Game,
    custom: Option<Custom>,
    ids: &[String],
) -> Result<Vec<u8>, String> {
    let manifests: Vec<_> = if ids.is_empty() {
        store
            .list(&game.id)?
            .into_iter()
            .filter(|m| m.kind == Kind::Manual)
            .collect()
    } else {
        ids.iter()
            .map(|id| store.load(&game.id, id))
            .collect::<Result<_, _>>()?
    };
    if manifests.is_empty() {
        return Err("Nessun preset da esportare".into());
    }
    let mut snapshots = Vec::with_capacity(manifests.len());
    for manifest in manifests {
        let mut files = Vec::with_capacity(manifest.files.len());
        for entry in &manifest.files {
            let bytes = store.get(entry)?;
            files.push(PackedFile {
                root: entry.root.clone(),
                path: entry.path.clone(),
                size: entry.size,
                sha256: entry.sha256.clone(),
                data: STANDARD.encode(bytes),
            });
        }
        snapshots.push(PackedSnapshot {
            name: manifest.name,
            created: manifest.created,
            files,
        });
    }
    let package = Package {
        format: FORMAT,
        app: APP.into(),
        exported: crate::fsx::now_ms(),
        game: PackedGame {
            id: game.id.clone(),
            name: game.name.clone(),
            custom,
        },
        snapshots,
    };
    serde_json::to_vec_pretty(&package).map_err(|e| format!("Esportazione non riuscita: {e}"))
}

/// Finds the game of a package on this PC. A game added by the user on the other
/// PC is added here too when its folder exists at the same place.
fn resolve(game: &PackedGame, custom_dir: &std::path::Path) -> Result<Game, String> {
    let known = games::find(&game.id).cloned().or_else(|_| {
        custom::load_in(custom_dir)?
            .into_iter()
            .find(|g| g.id == game.id)
            .ok_or_else(String::new)
    });
    if let Ok(found) = known {
        return Ok(found);
    }
    let Some(spec) = &game.custom else {
        return Err(format!("Gioco sconosciuto: {}", game.id));
    };
    let missing = || {
        format!(
            "{} non è ancora su questo PC: aggiungilo scegliendo la sua cartella, poi importa di nuovo il file.",
            game.name
        )
    };
    if !spec.id.starts_with(custom::PREFIX) || !std::path::Path::new(&spec.folder).is_dir() {
        return Err(missing());
    }
    let taken: Vec<String> = games::all()?.iter().map(|g| g.name.clone()).collect();
    let added = custom::add(
        custom_dir,
        &taken,
        &spec.name,
        &spec.folder,
        &spec.include.join(", "),
        spec.process.first().map(String::as_str).unwrap_or(""),
    )
    .map_err(|_| missing())?;
    if added.id != game.id {
        return Err(missing());
    }
    Ok(added)
}

/// Adds the snapshots of a `.jloadout` to the store.
pub fn import(
    store: &Store,
    custom_dir: &std::path::Path,
    bytes: &[u8],
) -> Result<Imported, String> {
    let not_ours = || "Il file non è un'esportazione di JLoadout.".to_string();
    if bytes.len() as u64 > MAX_IMPORT {
        return Err("File troppo grande per un'importazione.".into());
    }
    let package: Package = serde_json::from_slice(bytes).map_err(|_| not_ours())?;
    if package.app != APP || package.format != FORMAT {
        return Err(not_ours());
    }
    if package.snapshots.is_empty() || package.snapshots.len() > MAX_SNAPSHOTS {
        return Err(not_ours());
    }
    let game = resolve(&package.game, custom_dir)?;
    // A game added by the user may use a folder with another name on this PC.
    let leaf = game
        .folder
        .as_deref()
        .and_then(|f| std::path::Path::new(f).file_name())
        .and_then(|n| n.to_str())
        .map(str::to_string);

    let existing = store.list(&game.id)?;
    let (mut added, mut skipped) = (0, 0);
    for snapshot in package.snapshots {
        if snapshot.files.is_empty() || snapshot.files.len() > store::MAX_FILES {
            return Err(not_ours());
        }
        let mut files = Vec::with_capacity(snapshot.files.len());
        for file in snapshot.files {
            let path = match (&leaf, file.root == CUSTOM) {
                (Some(leaf), true) => match file.path.split_once('/') {
                    Some((_, rest)) => format!("{leaf}/{rest}"),
                    None => file.path.clone(),
                },
                _ => file.path.clone(),
            };
            let invalid = || format!("Snapshot non valido: {path}");
            if !games::allowed(&game, &file.root, &path) || file.size > MAX_FILE {
                return Err(invalid());
            }
            let data = STANDARD.decode(&file.data).map_err(|_| invalid())?;
            if data.len() as u64 != file.size || crate::fsx::sha256(&data) != file.sha256 {
                return Err(invalid());
            }
            files.push((
                Entry {
                    root: file.root,
                    path,
                    sha256: file.sha256,
                    size: file.size,
                },
                data,
            ));
        }
        let name = store::clean(snapshot.name, store::NAME_MAX);
        let same = |m: &store::Manifest| {
            m.name == name
                && m.files.len() == files.len()
                && files.iter().all(|(e, _)| {
                    m.files
                        .iter()
                        .any(|f| f.root == e.root && f.path == e.path && f.sha256 == e.sha256)
                })
        };
        if existing.iter().any(same) {
            skipped += 1;
            continue;
        }
        store.add(&game.id, snapshot.created, name, files)?;
        added += 1;
    }
    Ok(Imported {
        game: game.id,
        name: game.name,
        added,
        skipped,
    })
}

/// File name offered when exporting: `<game> - <preset>.jloadout`.
pub fn file_name(game: &str, preset: Option<&str>) -> String {
    let raw = match preset {
        Some(preset) => format!("{game} - {preset}"),
        None => format!("{game} - preset"),
    };
    let safe: String = raw
        .chars()
        .map(|c| {
            if c.is_control() || r#"<>:"/\|?*"#.contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    format!("{}.{EXTENSION}", safe.trim().trim_end_matches('.'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fsx::testutil::{put, TempDir};
    use crate::games::{find, ROOTS};
    use crate::roots::Roots;
    use std::collections::HashMap;

    fn roots(dir: &std::path::Path) -> Roots {
        Roots::with(ROOTS.iter().map(|r| (r.to_string(), dir.join(r))).collect())
    }

    #[test]
    fn export_then_import_on_another_pc() {
        let a = TempDir::new("pc-a");
        let b = TempDir::new("pc-b");
        let game = find("minecraft-java").expect("game");
        put(
            &a.path().join("appdata/.minecraft"),
            "options.txt",
            "fov:90",
        );
        let store_a = Store::open(a.path().join("store"));
        let snap = store_a
            .snapshot(
                game,
                &roots(a.path()),
                Kind::Manual,
                Some("PvP".into()),
                None,
            )
            .expect("snap");
        let bytes = export(&store_a, game, None, &[]).expect("export");

        let store_b = Store::open(b.path().join("store"));
        let imported = import(&store_b, &b.path().join("games"), &bytes).expect("import");
        assert_eq!((imported.added, imported.skipped), (1, 0));
        let list = store_b.list(&game.id).expect("list");
        assert_eq!(list[0].name.as_deref(), Some("PvP"));
        assert_eq!(list[0].files[0].sha256, snap.files[0].sha256);
        assert_eq!(store_b.get(&list[0].files[0]).expect("get"), b"fov:90");

        let again = import(&store_b, &b.path().join("games"), &bytes).expect("again");
        assert_eq!((again.added, again.skipped), (0, 1), "same preset twice");
    }

    #[test]
    fn tampered_or_foreign_files_are_refused() {
        let a = TempDir::new("pc-tamper");
        let game = find("minecraft-java").expect("game");
        put(
            &a.path().join("appdata/.minecraft"),
            "options.txt",
            "fov:90",
        );
        let store = Store::open(a.path().join("store"));
        store
            .snapshot(game, &roots(a.path()), Kind::Manual, None, None)
            .expect("snap");
        let bytes = export(&store, game, None, &[]).expect("export");
        let dir = a.path().join("games");

        let text = String::from_utf8(bytes.clone()).expect("utf8");
        for (from, to) in [
            (".minecraft/options.txt", ".minecraft/../evil.txt"),
            (
                ".minecraft/options.txt",
                ".minecraft/launcher_accounts.json",
            ),
            ("\"appdata\"", "\"documents\""),
        ] {
            let bad = text.replace(from, to);
            let err = import(&store, &dir, bad.as_bytes()).unwrap_err();
            assert!(err.starts_with("Snapshot non valido"), "{to}: {err}");
        }
        let mut package: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
        package["snapshots"][0]["files"][0]["data"] = STANDARD.encode("fov:30").into();
        let err = import(&store, &dir, &serde_json::to_vec(&package).expect("vec")).unwrap_err();
        assert!(err.starts_with("Snapshot non valido"), "{err}");

        for junk in [&b"not json"[..], br#"{"format":1}"#] {
            assert_eq!(
                import(&store, &dir, junk).unwrap_err(),
                "Il file non è un'esportazione di JLoadout."
            );
        }
        let huge = vec![b' '; (MAX_IMPORT + 1) as usize];
        assert!(import(&store, &dir, &huge)
            .unwrap_err()
            .starts_with("File troppo grande"));
    }

    #[test]
    fn custom_game_travels_with_its_folder_name_remapped() {
        let a = TempDir::new("pc-custom-a");
        let b = TempDir::new("pc-custom-b");
        let folder_a = a.path().join("Racer/Settings");
        put(&folder_a, "video.ini", "fps=144");
        let game = custom::add(
            &a.path().join("games"),
            &[],
            "Racer",
            &folder_a.to_string_lossy(),
            "",
            "",
        )
        .expect("add");
        let store_a = Store::open(a.path().join("store"));
        store_a
            .snapshot(
                &game,
                &Roots::with(HashMap::new()),
                Kind::Manual,
                None,
                None,
            )
            .expect("snap");
        let spec = custom::load_in(&a.path().join("games")).expect("load");
        assert_eq!(spec.len(), 1);
        let custom_spec = Custom {
            format: 1,
            id: game.id.clone(),
            name: game.name.clone(),
            folder: game.folder.clone().expect("folder"),
            include: vec!["*".into()],
            process: Vec::new(),
        };
        let bytes = export(&store_a, &game, Some(custom_spec), &[]).expect("export");

        // On PC B the game is not there and the folder from PC A does not exist.
        std::fs::remove_dir_all(a.path().join("Racer")).expect("remove folder");
        let store_b = Store::open(b.path().join("store"));
        let games_b = b.path().join("games");
        let err = import(&store_b, &games_b, &bytes).unwrap_err();
        assert!(err.starts_with("Racer non è ancora su questo PC"), "{err}");

        // The user adds it with a folder of another name: the import maps it.
        let folder_b = b.path().join("Other/Config");
        put(&folder_b, "video.ini", "fps=60");
        custom::add(&games_b, &[], "Racer", &folder_b.to_string_lossy(), "", "").expect("add b");
        let imported = import(&store_b, &games_b, &bytes).expect("import");
        assert_eq!(imported.added, 1);
        let list = store_b.list("custom-racer").expect("list");
        assert_eq!(list[0].files[0].path, "Config/video.ini");
    }

    #[test]
    fn export_file_names_are_safe() {
        assert_eq!(
            file_name("Fortnite", Some("Comp: 1/2")),
            "Fortnite - Comp_ 1_2.jloadout"
        );
        assert_eq!(file_name("Fortnite", None), "Fortnite - preset.jloadout");
    }
}
