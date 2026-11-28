//! Safe restore of a snapshot (docs/PLAN.md §4, "Flusso del ripristino"):
//! 1. refused while the game is running;
//! 2. every file of the snapshot is checked (allowed by the definition, safe
//!    target path, content matching its hash) before anything is written;
//! 3. if nothing would change it stops there; otherwise the current state is
//!    saved as a "before restore" snapshot (the newest KEEP_BACKUPS are kept);
//! 4. files are written one by one, atomically; if one fails, the files already
//!    written go back to their previous content (or are removed if they were new).
//!
//! Files on disk that are not in the snapshot are left as they are. `undo` puts
//! back the state saved by the last restore and removes that backup.
use crate::fsx;
use crate::games::{self, Game};
use crate::process;
use crate::roots::Roots;
use crate::store::{Kind, Store, KEEP_BACKUPS};
use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize)]
pub struct Outcome {
    /// Files whose content changed (paths relative to their root).
    pub changed: Vec<String>,
    pub unchanged: usize,
    /// Id of the "before restore" snapshot, if there was anything to save.
    pub backup: Option<String>,
}

type Writer<'a> = &'a mut dyn FnMut(&Path, &[u8]) -> io::Result<()>;

pub fn restore(
    store: &Store,
    game: &Game,
    roots: &Roots,
    id: &str,
    running: &HashSet<String>,
) -> Result<Outcome, String> {
    restore_with(store, game, roots, id, running, true, &mut |path, bytes| {
        fsx::write_atomic(path, bytes)
    })
}

/// Undoes a restore: writes back its "before restore" snapshot without taking a
/// new one, then deletes it.
pub fn undo(
    store: &Store,
    game: &Game,
    roots: &Roots,
    backup: &str,
    running: &HashSet<String>,
) -> Result<Outcome, String> {
    if store.load(&game.id, backup)?.kind != Kind::BeforeRestore {
        return Err("Snapshot non trovato".into());
    }
    let outcome = restore_with(store, game, roots, backup, running, false, &mut |p, b| {
        fsx::write_atomic(p, b)
    })?;
    store.delete(&game.id, backup)?;
    Ok(outcome)
}

struct Planned {
    display: String,
    target: PathBuf,
    bytes: Vec<u8>,
    previous: Option<Vec<u8>>,
}

fn restore_with(
    store: &Store,
    game: &Game,
    roots: &Roots,
    id: &str,
    running: &HashSet<String>,
    take_backup: bool,
    write: Writer,
) -> Result<Outcome, String> {
    if process::is_running(game, running) {
        return Err(format!(
            "Chiudi {} prima di ripristinare le impostazioni.",
            game.name
        ));
    }
    let manifest = store.load(&game.id, id)?;

    let mut plan = Vec::with_capacity(manifest.files.len());
    for entry in &manifest.files {
        if !games::allowed(game, &entry.root, &entry.path) {
            return Err(format!("Snapshot non valido: {}", entry.path));
        }
        let target = games::target(game, roots, &entry.root, &entry.path)?;
        let bytes = store.get(entry)?;
        let previous = match fs::read(&target) {
            Ok(bytes) => Some(bytes),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("File non leggibile: {} ({e})", entry.path)),
        };
        plan.push(Planned {
            display: entry.path.clone(),
            target,
            bytes,
            previous,
        });
    }

    let unchanged = plan
        .iter()
        .filter(|f| f.previous.as_deref() == Some(&f.bytes[..]))
        .count();
    if unchanged == plan.len() {
        // Nothing to write: no backup either, it would duplicate the current state.
        return Ok(Outcome {
            changed: Vec::new(),
            unchanged,
            backup: None,
        });
    }

    let backup = if !take_backup || games::scan(game, roots)?.is_empty() {
        None
    } else {
        let id = store
            .snapshot(game, roots, Kind::BeforeRestore, None, None)?
            .id;
        store.prune(&game.id, Kind::BeforeRestore, KEEP_BACKUPS)?;
        Some(id)
    };

    let mut written: Vec<&Planned> = Vec::new();
    for file in &plan {
        if file.previous.as_deref() == Some(&file.bytes[..]) {
            continue;
        }
        if let Err(e) = write(&file.target, &file.bytes) {
            let rolled_back = written.iter().rev().all(|done| match &done.previous {
                Some(previous) => fsx::write_atomic(&done.target, previous).is_ok(),
                None => fs::remove_file(&done.target).is_ok(),
            });
            return Err(if rolled_back {
                format!(
                    "Ripristino annullato: {} non scritto ({e}). I file sono tornati com'erano.",
                    file.display
                )
            } else {
                format!(
                    "Ripristino interrotto: {} non scritto ({e}). Le impostazioni precedenti sono nello snapshot «Prima del ripristino».",
                    file.display
                )
            });
        }
        written.push(file);
    }

    Ok(Outcome {
        changed: written.iter().map(|f| f.display.clone()).collect(),
        unchanged,
        backup,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fsx::testutil::{put, TempDir};
    use crate::games::{find, ROOTS};
    use crate::store::Manifest;

    struct Fixture {
        dir: TempDir,
        store: Store,
        roots: Roots,
    }

    impl Fixture {
        fn new(name: &str) -> Self {
            let dir = TempDir::new(name);
            let store = Store::open(dir.path().join("store"));
            let roots = Roots::with(
                ROOTS
                    .iter()
                    .map(|r| (r.to_string(), dir.path().join("pc").join(r)))
                    .collect(),
            );
            Fixture { dir, store, roots }
        }

        fn siege(&self) -> PathBuf {
            self.dir
                .path()
                .join("pc/documents/My Games/Rainbow Six - Siege")
        }

        fn read(&self, rel: &str) -> Option<String> {
            fs::read_to_string(self.siege().join(rel)).ok()
        }
    }

    fn game() -> &'static Game {
        find("rainbow-six-siege").expect("game")
    }

    fn snap(f: &Fixture) -> Manifest {
        f.store
            .snapshot(game(), &f.roots, Kind::Manual, None, None)
            .expect("snapshot")
    }

    #[test]
    fn restore_brings_back_files_and_saves_the_current_state() {
        let f = Fixture::new("restore");
        put(&f.siege(), "a/GameSettings.ini", "sens=10");
        put(&f.siege(), "b/GameSettings.ini", "sens=20");
        let saved = snap(&f);
        put(&f.siege(), "a/GameSettings.ini", "sens=99");
        fs::remove_dir_all(f.siege().join("b")).expect("remove account");

        let outcome =
            restore(&f.store, game(), &f.roots, &saved.id, &HashSet::new()).expect("restore");
        assert_eq!(f.read("a/GameSettings.ini").as_deref(), Some("sens=10"));
        assert_eq!(f.read("b/GameSettings.ini").as_deref(), Some("sens=20"));
        assert_eq!(outcome.changed.len(), 2);
        assert_eq!(outcome.unchanged, 0);

        let backup = f
            .store
            .load(&game().id, outcome.backup.as_deref().expect("backup"))
            .expect("load");
        assert_eq!(backup.kind, Kind::BeforeRestore);
        assert_eq!(backup.files.len(), 1);
        assert_eq!(f.store.get(&backup.files[0]).expect("get"), b"sens=99");

        let again = restore(&f.store, game(), &f.roots, &saved.id, &HashSet::new()).expect("again");
        assert!(again.changed.is_empty());
        assert_eq!(again.unchanged, 2);
        assert_eq!(again.backup, None, "nothing changed, so no backup");
        assert_eq!(f.store.list(&game().id).expect("list").len(), 2);
    }

    #[test]
    fn refused_while_the_game_is_running() {
        let f = Fixture::new("running");
        put(&f.siege(), "a/GameSettings.ini", "sens=10");
        let saved = snap(&f);
        let running = HashSet::from(["rainbowsix.exe".to_string()]);
        let err = restore(&f.store, game(), &f.roots, &saved.id, &running).unwrap_err();
        assert!(err.starts_with("Chiudi Rainbow Six Siege"), "{err}");
        assert_eq!(
            f.store.list(&game().id).expect("list").len(),
            1,
            "no backup taken"
        );
    }

    #[test]
    fn failure_midway_rolls_back_written_files() {
        let f = Fixture::new("rollback");
        put(&f.siege(), "a/GameSettings.ini", "a-old");
        put(&f.siege(), "b/GameSettings.ini", "b-old");
        put(&f.siege(), "c/GameSettings.ini", "c-old");
        let saved = snap(&f);
        fs::remove_dir_all(f.siege().join("a")).expect("remove a");
        put(&f.siege(), "b/GameSettings.ini", "b-now");
        put(&f.siege(), "c/GameSettings.ini", "c-now");

        // Files go in path order: a (missing, created) and b are written, then c fails.
        let mut calls = 0;
        let mut writer = |path: &Path, bytes: &[u8]| {
            calls += 1;
            if path.parent().and_then(Path::file_name) == Some("c".as_ref()) {
                return Err(io::Error::other("disk full"));
            }
            fsx::write_atomic(path, bytes)
        };
        let err = restore_with(
            &f.store,
            game(),
            &f.roots,
            &saved.id,
            &HashSet::new(),
            true,
            &mut writer,
        )
        .unwrap_err();
        assert!(err.starts_with("Ripristino annullato:"), "{err}");
        assert_eq!(calls, 3);
        assert_eq!(f.read("a/GameSettings.ini"), None, "new file removed");
        assert_eq!(f.read("b/GameSettings.ini").as_deref(), Some("b-now"));
        assert_eq!(f.read("c/GameSettings.ini").as_deref(), Some("c-now"));
    }

    #[test]
    fn tampered_manifest_cannot_write_outside_the_definition() {
        let f = Fixture::new("tampered");
        put(&f.siege(), "a/GameSettings.ini", "x");
        let mut saved = snap(&f);
        for path in [
            "My Games/Rainbow Six - Siege/../../evil/GameSettings.ini",
            "My Games/Rainbow Six - Siege/a/evil.exe",
            "Startup/GameSettings.ini",
        ] {
            saved.files[0].path = path.to_string();
            f.store.save(&saved).expect("save");
            let err = restore(&f.store, game(), &f.roots, &saved.id, &HashSet::new()).unwrap_err();
            assert!(err.starts_with("Snapshot non valido"), "{path}: {err}");
        }
    }

    #[test]
    fn damaged_snapshot_writes_nothing() {
        let f = Fixture::new("damaged");
        put(&f.siege(), "a/GameSettings.ini", "saved");
        let saved = snap(&f);
        put(&f.siege(), "a/GameSettings.ini", "current");
        let object = f
            .dir
            .path()
            .join("store/objects")
            .join(&saved.files[0].sha256[..2])
            .join(&saved.files[0].sha256);
        fs::write(object, "garbage").expect("tamper");
        let err = restore(&f.store, game(), &f.roots, &saved.id, &HashSet::new()).unwrap_err();
        assert!(err.starts_with("Snapshot danneggiato"), "{err}");
        assert_eq!(f.read("a/GameSettings.ini").as_deref(), Some("current"));
    }

    #[test]
    fn undo_puts_back_the_previous_state_and_drops_the_backup() {
        let f = Fixture::new("undo");
        put(&f.siege(), "a/GameSettings.ini", "preset");
        let preset = snap(&f);
        put(&f.siege(), "a/GameSettings.ini", "mine");
        let outcome =
            restore(&f.store, game(), &f.roots, &preset.id, &HashSet::new()).expect("restore");
        let backup = outcome.backup.expect("backup");
        assert_eq!(f.read("a/GameSettings.ini").as_deref(), Some("preset"));

        let err = undo(&f.store, game(), &f.roots, &preset.id, &HashSet::new()).unwrap_err();
        assert_eq!(err, "Snapshot non trovato", "only a backup can be undone");
        undo(&f.store, game(), &f.roots, &backup, &HashSet::new()).expect("undo");
        assert_eq!(f.read("a/GameSettings.ini").as_deref(), Some("mine"));
        let list = f.store.list(&game().id).expect("list");
        assert_eq!(list.len(), 1, "no new backup, and the old one is gone");
        assert_eq!(list[0].id, preset.id);
    }

    #[test]
    fn backups_are_capped() {
        let f = Fixture::new("cap");
        put(&f.siege(), "a/GameSettings.ini", "0");
        let preset = snap(&f);
        for i in 1..=KEEP_BACKUPS + 2 {
            put(&f.siege(), "a/GameSettings.ini", &i.to_string());
            restore(&f.store, game(), &f.roots, &preset.id, &HashSet::new()).expect("restore");
        }
        let list = f.store.list(&game().id).expect("list");
        let backups = list
            .iter()
            .filter(|m| m.kind == Kind::BeforeRestore)
            .count();
        assert_eq!(backups, KEEP_BACKUPS);
    }
}
