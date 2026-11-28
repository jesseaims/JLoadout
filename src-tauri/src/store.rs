//! Snapshot store in `<data>/snapshots`:
//! - `objects/<2 hex>/<sha256>`: file contents, stored once whatever the number of
//!   snapshots that contain them;
//! - `manifests/<game>/<id>.json`: one manifest per snapshot.
//!
//! Every write is atomic (fsx::write_atomic). Deleting a snapshot removes the
//! objects that no manifest uses any more.
use crate::fsx;
use crate::games::{self, Game};
use crate::roots::Roots;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

pub const FORMAT: u32 = 1;
pub const NAME_MAX: usize = 80;
const NOTE_MAX: usize = 1000;
/// A snapshot with more files is refused: the folder is not a settings folder.
pub const MAX_FILES: usize = 500;
/// "Before restore" snapshots kept per game; older ones are removed.
pub const KEEP_BACKUPS: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Manual,
    BeforeRestore,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub root: String,
    pub path: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    pub id: String,
    pub game: String,
    /// Milliseconds since the Unix epoch.
    pub created: u64,
    pub kind: Kind,
    pub name: Option<String>,
    pub note: Option<String>,
    pub files: Vec<Entry>,
}

pub struct Store {
    dir: PathBuf,
}

fn is_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn is_id(value: &str) -> bool {
    !value.is_empty() && value.len() <= 32 && value.bytes().all(|b| b.is_ascii_digit() || b == b'-')
}

pub fn clean(text: Option<String>, max: usize) -> Option<String> {
    let text = text?.trim().to_string();
    (!text.is_empty()).then(|| text.chars().take(max).collect())
}

fn store_error(e: impl std::fmt::Display) -> String {
    format!("Archivio degli snapshot non leggibile: {e}")
}

impl Store {
    pub fn open(dir: PathBuf) -> Self {
        Store { dir }
    }

    /// The store of this PC: `<data>/snapshots`.
    pub fn system() -> Result<Self, String> {
        Ok(Store::open(crate::config::data_dir()?.join("snapshots")))
    }

    fn object(&self, hash: &str) -> PathBuf {
        self.dir.join("objects").join(&hash[..2]).join(hash)
    }

    fn manifests(&self, game: &str) -> PathBuf {
        self.dir.join("manifests").join(game)
    }

    /// Stores a file content and returns its hash.
    pub fn put(&self, bytes: &[u8]) -> Result<String, String> {
        let hash = fsx::sha256(bytes);
        let path = self.object(&hash);
        if !path.exists() {
            fsx::write_atomic(&path, bytes).map_err(|e| format!("Snapshot non salvato: {e}"))?;
        }
        Ok(hash)
    }

    /// Reads a stored content, checking that it still has the expected hash.
    pub fn get(&self, entry: &Entry) -> Result<Vec<u8>, String> {
        let damaged = || format!("Snapshot danneggiato: {}", entry.path);
        if !is_hash(&entry.sha256) {
            return Err(damaged());
        }
        let bytes = fs::read(self.object(&entry.sha256)).map_err(|_| damaged())?;
        if bytes.len() as u64 != entry.size || fsx::sha256(&bytes) != entry.sha256 {
            return Err(damaged());
        }
        Ok(bytes)
    }

    pub fn save(&self, manifest: &Manifest) -> Result<(), String> {
        if !is_id(&manifest.id) {
            return Err("Snapshot non trovato".into());
        }
        let bytes = serde_json::to_vec_pretty(manifest)
            .map_err(|e| format!("Snapshot non salvato: {e}"))?;
        let path = self
            .manifests(&manifest.game)
            .join(format!("{}.json", manifest.id));
        fsx::write_atomic(&path, &bytes).map_err(|e| format!("Snapshot non salvato: {e}"))
    }

    fn read_manifest(path: &Path) -> Result<Manifest, String> {
        let bytes = fs::read(path).map_err(store_error)?;
        let manifest: Manifest = serde_json::from_slice(&bytes).map_err(store_error)?;
        if manifest.format != FORMAT {
            return Err(store_error("formato sconosciuto"));
        }
        Ok(manifest)
    }

    /// Snapshots of a game, newest first. Unreadable manifests are skipped.
    pub fn list(&self, game: &str) -> Result<Vec<Manifest>, String> {
        let dir = self.manifests(game);
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(store_error(e)),
        };
        let mut list: Vec<Manifest> = entries
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().ends_with(".json"))
            .filter_map(|e| Self::read_manifest(&e.path()).ok())
            .filter(|m| m.game == game)
            .collect();
        list.sort_by(|a, b| b.created.cmp(&a.created).then_with(|| b.id.cmp(&a.id)));
        Ok(list)
    }

    pub fn load(&self, game: &str, id: &str) -> Result<Manifest, String> {
        if !is_id(id) {
            return Err("Snapshot non trovato".into());
        }
        let path = self.manifests(game).join(format!("{id}.json"));
        if !path.exists() {
            return Err("Snapshot non trovato".into());
        }
        let manifest = Self::read_manifest(&path)?;
        if manifest.game != game || manifest.id != id {
            return Err("Snapshot non trovato".into());
        }
        Ok(manifest)
    }

    pub fn delete(&self, game: &str, id: &str) -> Result<(), String> {
        self.load(game, id)?;
        fs::remove_file(self.manifests(game).join(format!("{id}.json")))
            .map_err(|e| format!("Snapshot non eliminato: {e}"))?;
        self.collect_garbage();
        Ok(())
    }

    /// Removes the objects no manifest refers to. If any manifest cannot be read,
    /// nothing is removed: better some wasted space than a lost file.
    fn collect_garbage(&self) {
        let mut used = HashSet::new();
        let Ok(games) = fs::read_dir(self.dir.join("manifests")) else {
            return;
        };
        for game in games {
            let Ok(game) = game else { return };
            let Ok(manifests) = fs::read_dir(game.path()) else {
                return;
            };
            for manifest in manifests {
                let Ok(manifest) = manifest else { return };
                if manifest.file_name().to_string_lossy().ends_with(".json") {
                    match Self::read_manifest(&manifest.path()) {
                        Ok(m) => used.extend(m.files.into_iter().map(|f| f.sha256)),
                        Err(_) => return,
                    }
                }
            }
        }
        let Ok(prefixes) = fs::read_dir(self.dir.join("objects")) else {
            return;
        };
        for prefix in prefixes.filter_map(Result::ok) {
            let Ok(objects) = fs::read_dir(prefix.path()) else {
                continue;
            };
            for object in objects.filter_map(Result::ok) {
                let name = object.file_name().to_string_lossy().to_string();
                if is_hash(&name) && !used.contains(&name) {
                    let _ = fs::remove_file(object.path());
                }
            }
        }
    }

    /// Gives a snapshot a new name.
    pub fn rename(&self, game: &str, id: &str, name: &str) -> Result<Manifest, String> {
        let mut manifest = self.load(game, id)?;
        manifest.name =
            Some(clean(Some(name.to_string()), NAME_MAX).ok_or("Nome mancante".to_string())?);
        self.save(&manifest)?;
        Ok(manifest)
    }

    /// Keeps the newest `keep` snapshots of `kind`, removing the older ones.
    pub fn prune(&self, game: &str, kind: Kind, keep: usize) -> Result<(), String> {
        let old: Vec<Manifest> = self
            .list(game)?
            .into_iter()
            .filter(|m| m.kind == kind)
            .skip(keep)
            .collect();
        for manifest in &old {
            fs::remove_file(self.manifests(game).join(format!("{}.json", manifest.id)))
                .map_err(|e| format!("Snapshot non eliminato: {e}"))?;
        }
        if !old.is_empty() {
            self.collect_garbage();
        }
        Ok(())
    }

    /// Removes every snapshot of a game.
    pub fn remove_game(&self, game: &str) -> Result<(), String> {
        games::check_segment(game)?;
        match fs::remove_dir_all(self.manifests(game)) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(format!("Snapshot non eliminato: {e}")),
        }
        self.collect_garbage();
        Ok(())
    }

    /// Adds a snapshot whose contents are already in memory (import).
    pub fn add(
        &self,
        game: &str,
        created: u64,
        name: Option<String>,
        files: Vec<(Entry, Vec<u8>)>,
    ) -> Result<Manifest, String> {
        let mut entries = Vec::with_capacity(files.len());
        for (entry, bytes) in files {
            let sha256 = self.put(&bytes)?;
            entries.push(Entry { sha256, ..entry });
        }
        let manifest = Manifest {
            format: FORMAT,
            id: self.new_id(game, created),
            game: game.to_string(),
            created,
            kind: Kind::Manual,
            name: clean(name, NAME_MAX),
            note: None,
            files: entries,
        };
        self.save(&manifest)?;
        Ok(manifest)
    }

    fn new_id(&self, game: &str, created: u64) -> String {
        let base = created.to_string();
        let mut id = base.clone();
        let mut n = 1;
        while self.manifests(game).join(format!("{id}.json")).exists() {
            id = format!("{base}-{n}");
            n += 1;
        }
        id
    }

    /// Copies the current settings files of `game` into a new snapshot.
    pub fn snapshot(
        &self,
        game: &Game,
        roots: &Roots,
        kind: Kind,
        name: Option<String>,
        note: Option<String>,
    ) -> Result<Manifest, String> {
        let found = games::scan(game, roots)?;
        if found.is_empty() {
            return Err(format!(
                "Nessun file di impostazioni trovato per {}.",
                game.name
            ));
        }
        if found.len() > MAX_FILES {
            return Err(format!(
                "Troppi file nella cartella di {}: scegli la cartella delle sole impostazioni.",
                game.name
            ));
        }
        let mut files = Vec::with_capacity(found.len());
        for file in found {
            let bytes = fs::read(&file.abs)
                .map_err(|e| format!("File non leggibile: {} ({e})", file.path))?;
            let sha256 = self.put(&bytes)?;
            files.push(Entry {
                root: file.root,
                path: file.path,
                sha256,
                size: bytes.len() as u64,
            });
        }
        let created = fsx::now_ms();
        let manifest = Manifest {
            format: FORMAT,
            id: self.new_id(&game.id, created),
            game: game.id.clone(),
            created,
            kind,
            name: clean(name, NAME_MAX),
            note: clean(note, NOTE_MAX),
            files,
        };
        self.save(&manifest)?;
        Ok(manifest)
    }
}

/// Hash of each settings file of `game` on disk now, by (root, path).
pub fn current(game: &Game, roots: &Roots) -> HashMap<(String, String), String> {
    games::scan(game, roots)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|f| {
            let bytes = fs::read(&f.abs).ok()?;
            Some(((f.root, f.path), fsx::sha256(&bytes)))
        })
        .collect()
}

/// True if every file of the snapshot is on disk with the same content: applying
/// it would change nothing.
pub fn in_use(manifest: &Manifest, current: &HashMap<(String, String), String>) -> bool {
    !manifest.files.is_empty()
        && manifest
            .files
            .iter()
            .all(|f| current.get(&(f.root.clone(), f.path.clone())) == Some(&f.sha256))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fsx::testutil::{put, TempDir};
    use crate::games::{find, ROOTS};

    pub fn roots(dir: &TempDir) -> Roots {
        Roots::with(
            ROOTS
                .iter()
                .map(|r| (r.to_string(), dir.path().join("pc").join(r)))
                .collect(),
        )
    }

    fn objects(dir: &TempDir) -> usize {
        fs::read_dir(dir.path().join("store/objects"))
            .map(|prefixes| {
                prefixes
                    .filter_map(Result::ok)
                    .map(|p| fs::read_dir(p.path()).map(|o| o.count()).unwrap_or(0))
                    .sum()
            })
            .unwrap_or(0)
    }

    #[test]
    fn snapshot_list_and_dedup() {
        let dir = TempDir::new("store");
        let store = Store::open(dir.path().join("store"));
        let roots = roots(&dir);
        let siege = dir.path().join("pc/documents/My Games/Rainbow Six - Siege");
        put(&siege, "a/GameSettings.ini", "same");
        put(&siege, "b/GameSettings.ini", "same");
        let game = find("rainbow-six-siege").expect("game");

        let first = store
            .snapshot(
                game,
                &roots,
                Kind::Manual,
                Some("  Torneo  ".into()),
                Some("".into()),
            )
            .expect("first");
        assert_eq!(first.files.len(), 2);
        assert_eq!(first.name.as_deref(), Some("Torneo"));
        assert_eq!(first.note, None);
        let second = store
            .snapshot(game, &roots, Kind::Manual, None, None)
            .expect("second");
        assert_ne!(first.id, second.id);
        assert_eq!(objects(&dir), 1, "identical contents are stored once");

        let list = store.list(&game.id).expect("list");
        assert_eq!(
            list.iter().map(|m| &m.id).collect::<Vec<_>>(),
            vec![&second.id, &first.id]
        );
        assert_eq!(store.load(&game.id, &first.id).expect("load"), first);
        for entry in &first.files {
            assert_eq!(store.get(entry).expect("get"), b"same");
        }
    }

    #[test]
    fn nothing_to_save_is_an_error() {
        let dir = TempDir::new("empty");
        let store = Store::open(dir.path().join("store"));
        let game = find("fortnite").expect("game");
        let err = store
            .snapshot(game, &roots(&dir), Kind::Manual, None, None)
            .unwrap_err();
        assert!(
            err.starts_with("Nessun file di impostazioni trovato"),
            "{err}"
        );
    }

    #[test]
    fn delete_removes_unused_objects_only() {
        let dir = TempDir::new("delete");
        let store = Store::open(dir.path().join("store"));
        let roots = roots(&dir);
        let mc = dir.path().join("pc/appdata/.minecraft");
        let game = find("minecraft-java").expect("game");
        put(&mc, "options.txt", "fov:70");
        let old = store
            .snapshot(game, &roots, Kind::Manual, None, None)
            .expect("old");
        put(&mc, "options.txt", "fov:90");
        let new = store
            .snapshot(game, &roots, Kind::Manual, None, None)
            .expect("new");
        assert_eq!(objects(&dir), 2);
        store.delete(&game.id, &old.id).expect("delete");
        assert_eq!(objects(&dir), 1);
        assert_eq!(store.get(&new.files[0]).expect("still there"), b"fov:90");
        assert_eq!(
            store.load(&game.id, &old.id).unwrap_err(),
            "Snapshot non trovato"
        );
    }

    #[test]
    fn damaged_object_and_bad_ids_are_rejected() {
        let dir = TempDir::new("damaged");
        let store = Store::open(dir.path().join("store"));
        let roots = roots(&dir);
        put(
            &dir.path().join("pc/appdata/.minecraft"),
            "options.txt",
            "fov:70",
        );
        let game = find("minecraft-java").expect("game");
        let snap = store
            .snapshot(game, &roots, Kind::Manual, None, None)
            .expect("snap");
        fs::write(store.object(&snap.files[0].sha256), "tampered").expect("tamper");
        assert!(store
            .get(&snap.files[0])
            .unwrap_err()
            .starts_with("Snapshot danneggiato"));
        for bad in ["../x", "", "a b", "..\\..\\x"] {
            assert!(store.load(&game.id, bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn rename_prune_in_use_and_remove_game() {
        let dir = TempDir::new("presets");
        let store = Store::open(dir.path().join("store"));
        let roots = roots(&dir);
        let mc = dir.path().join("pc/appdata/.minecraft");
        let game = find("minecraft-java").expect("game");
        put(&mc, "options.txt", "fov:70");
        let a = store
            .snapshot(game, &roots, Kind::Manual, Some("A".into()), None)
            .expect("a");

        let renamed = store
            .rename(&game.id, &a.id, "  Competitivo ")
            .expect("rename");
        assert_eq!(renamed.name.as_deref(), Some("Competitivo"));
        assert_eq!(store.load(&game.id, &a.id).expect("load"), renamed);
        assert_eq!(
            store.rename(&game.id, &a.id, "  ").unwrap_err(),
            "Nome mancante"
        );

        assert!(in_use(&a, &current(game, &roots)));
        put(&mc, "options.txt", "fov:90");
        assert!(!in_use(&a, &current(game, &roots)));

        for _ in 0..4 {
            store
                .snapshot(game, &roots, Kind::BeforeRestore, None, None)
                .expect("backup");
        }
        store
            .prune(&game.id, Kind::BeforeRestore, 2)
            .expect("prune");
        let list = store.list(&game.id).expect("list");
        let count = |kind| list.iter().filter(|m| m.kind == kind).count();
        assert_eq!(count(Kind::BeforeRestore), 2);
        assert_eq!(count(Kind::Manual), 1);

        store.remove_game(&game.id).expect("remove");
        assert!(store.list(&game.id).expect("list").is_empty());
        assert_eq!(objects(&dir), 0);
        assert!(store.remove_game("../x").is_err());
    }
}
