//! Games added by the user: one `<data>/games/<id>.json` per game, with the
//! settings folder they chose, the file patterns to copy and, optionally, the
//! game's process name. They become regular definitions (games::Game) with the
//! `custom` root, so scan, snapshot, restore and export treat them like the
//! built-in ones. Only the files directly inside the folder are copied.
use crate::fsx;
use crate::games::{self, FileSet, Game, Location, Notes, CUSTOM};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const PREFIX: &str = "custom-";
const FORMAT: u32 = 1;
const NAME_MAX: usize = 60;
/// Always left out of a game added by the user: names that suggest credentials,
/// programs and temporary files.
pub const EXCLUDE: [&str; 14] = [
    "*token*",
    "*credential*",
    "*password*",
    "*secret*",
    "*login*",
    "*auth*",
    "*cookie*",
    "loginusers.vdf",
    "config.vdf",
    "*.exe",
    "*.dll",
    "*.log",
    "*.tmp",
    "*.jloadout-tmp",
];

/// What the user chose; stored as is and turned into a Game when loaded.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Custom {
    pub format: u32,
    pub id: String,
    pub name: String,
    pub folder: String,
    pub include: Vec<String>,
    pub process: Vec<String>,
}

impl Custom {
    pub fn to_game(&self) -> Result<Game, String> {
        let folder = Path::new(&self.folder);
        let invalid = || format!("Cartella non valida: {}", self.folder);
        let leaf = folder
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(invalid)?;
        games::check_segment(leaf).map_err(|_| invalid())?;
        let game = Game {
            id: self.id.clone(),
            name: self.name.clone(),
            verified: false,
            process: self.process.clone(),
            detect: vec![Location {
                root: CUSTOM.into(),
                path: leaf.into(),
            }],
            files: vec![FileSet {
                root: CUSTOM.into(),
                path: leaf.into(),
                include: self.include.clone(),
            }],
            exclude: EXCLUDE.iter().map(|p| p.to_string()).collect(),
            // Shown as is: the interface adds its own translated label.
            notes: Notes {
                it: self.folder.clone(),
                en: self.folder.clone(),
            },
            folder: Some(self.folder.clone()),
        };
        games::validate(&game).map_err(|_| invalid())?;
        Ok(game)
    }
}

pub fn system_dir() -> Result<PathBuf, String> {
    Ok(crate::config::data_dir()?.join("games"))
}

/// Games added on this PC, sorted by name. Unreadable files are skipped.
pub fn load_all() -> Result<Vec<Game>, String> {
    load_in(&system_dir()?)
}

pub fn load_in(dir: &Path) -> Result<Vec<Game>, String> {
    Ok(read_all(dir)?
        .iter()
        .filter_map(|c| c.to_game().ok())
        .collect())
}

fn read_all(dir: &Path) -> Result<Vec<Custom>, String> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("Cartella non leggibile: {} ({e})", dir.display())),
    };
    let mut list: Vec<Custom> = entries
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().ends_with(".json"))
        .filter_map(|e| fs::read(e.path()).ok())
        .filter_map(|bytes| serde_json::from_slice::<Custom>(&bytes).ok())
        .filter(|c| c.format == FORMAT && c.id.starts_with(PREFIX))
        .collect();
    list.sort_by_key(|c| c.name.to_lowercase());
    Ok(list)
}

/// The stored choice of a game added by the user (for export).
pub fn get(id: &str) -> Result<Option<Custom>, String> {
    Ok(read_all(&system_dir()?)?.into_iter().find(|c| c.id == id))
}

/// `custom-` followed by the name in lowercase ASCII letters and digits.
pub fn slug(name: &str) -> String {
    let mut slug = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            slug.push(c);
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    let slug = slug.trim_end_matches('-');
    if slug.is_empty() {
        format!("{PREFIX}{}", fsx::now_ms())
    } else {
        format!("{PREFIX}{slug}")
    }
}

/// File patterns typed by the user, separated by commas or semicolons; all files
/// when empty.
pub fn patterns(text: &str) -> Vec<String> {
    let list: Vec<String> = text
        .split([',', ';'])
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect();
    if list.is_empty() {
        vec!["*".into()]
    } else {
        list
    }
}

/// Program name from a typed name or a full path: `Game.exe`.
fn process_name(text: &str) -> Result<Vec<String>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let name = Path::new(text)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(text)
        .to_string();
    let name = if name.to_ascii_lowercase().ends_with(".exe") {
        name
    } else {
        format!("{name}.exe")
    };
    games::check_segment(&name).map_err(|_| format!("Processo non valido: {name}"))?;
    Ok(vec![name])
}

/// Adds a game. `taken` are the names already in the catalog.
pub fn add(
    dir: &Path,
    taken: &[String],
    name: &str,
    folder: &str,
    include: &str,
    process: &str,
) -> Result<Game, String> {
    let name: String = name.trim().chars().take(NAME_MAX).collect();
    if name.is_empty() {
        return Err("Nome del gioco mancante".into());
    }
    if taken.iter().any(|t| t.eq_ignore_ascii_case(&name)) {
        return Err(format!("Esiste già un gioco con questo nome: {name}"));
    }
    let path = PathBuf::from(folder.trim());
    if !fsx::is_real(&path, true) {
        return Err(format!("Cartella non trovata: {}", path.display()));
    }
    let custom = Custom {
        format: FORMAT,
        id: slug(&name),
        name,
        folder: path.to_string_lossy().into_owned(),
        include: patterns(include),
        process: process_name(process)?,
    };
    let game = custom.to_game()?;
    let bytes = serde_json::to_vec_pretty(&custom).map_err(|e| e.to_string())?;
    fsx::write_atomic(&dir.join(format!("{}.json", custom.id)), &bytes)
        .map_err(|e| format!("Gioco non salvato: {e}"))?;
    Ok(game)
}

/// Removes a game added by the user (its snapshots are removed by the caller).
pub fn remove(dir: &Path, id: &str) -> Result<(), String> {
    if !id.starts_with(PREFIX) || games::check_segment(id).is_err() {
        return Err(format!("Gioco sconosciuto: {id}"));
    }
    match fs::remove_file(dir.join(format!("{id}.json"))) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Err(format!("Gioco sconosciuto: {id}"))
        }
        Err(e) => Err(format!("Gioco non rimosso: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fsx::testutil::{put, TempDir};
    use crate::roots::Roots;
    use std::collections::HashMap;

    #[test]
    fn slug_and_patterns() {
        assert_eq!(slug("Counter-Strike 2!"), "custom-counter-strike-2");
        assert!(slug("原神").starts_with("custom-"));
        assert_eq!(patterns(""), vec!["*"]);
        assert_eq!(patterns(" *.ini, *.cfg ;"), vec!["*.ini", "*.cfg"]);
        assert_eq!(
            process_name("C:\\Games\\X\\game").unwrap(),
            vec!["game.exe"]
        );
        assert!(process_name("").unwrap().is_empty());
    }

    #[test]
    fn added_game_scans_only_its_folder_and_skips_credentials() {
        let dir = TempDir::new("custom");
        let folder = dir.path().join("pc/Games/Racer/Settings");
        put(&folder, "video.ini", "fps=144");
        put(&folder, "controls.cfg", "jump=space");
        put(&folder, "auth_token.json", "{\"token\":\"secret\"}");
        put(&folder, "launcher.exe", "MZ");
        put(&folder, "sub/deep.ini", "not copied");
        let store = dir.path().join("data/games");

        let game = add(
            &store,
            &["Fortnite".into()],
            "  Racer ",
            &folder.to_string_lossy(),
            "",
            "Racer",
        )
        .expect("add");
        assert_eq!(game.id, "custom-racer");
        assert_eq!(game.process, vec!["Racer.exe"]);

        let roots = Roots::with(HashMap::new());
        assert!(games::detected(&game, &roots));
        let found = games::scan(&game, &roots).expect("scan");
        let paths: Vec<_> = found.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["Settings/controls.cfg", "Settings/video.ini"]);
        assert!(games::allowed(&game, CUSTOM, "Settings/video.ini"));
        assert!(!games::allowed(&game, CUSTOM, "Settings/auth_token.json"));
        assert!(!games::allowed(&game, "documents", "Settings/video.ini"));

        let loaded = load_in(&store).expect("load");
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].folder, game.folder);

        let again = add(
            &store,
            &["racer".into()],
            "Racer",
            &folder.to_string_lossy(),
            "",
            "",
        );
        assert!(again.unwrap_err().starts_with("Esiste già"));
        remove(&store, "custom-racer").expect("remove");
        assert!(load_in(&store).expect("load").is_empty());
        assert!(remove(&store, "../config").is_err());
    }

    #[test]
    fn add_refuses_missing_folders_and_empty_names() {
        let dir = TempDir::new("custom-bad");
        let store = dir.path().join("games");
        let missing = dir.path().join("nope");
        assert!(add(&store, &[], "X", &missing.to_string_lossy(), "", "")
            .unwrap_err()
            .starts_with("Cartella non trovata"));
        assert_eq!(
            add(&store, &[], "  ", &dir.path().to_string_lossy(), "", "").unwrap_err(),
            "Nome del gioco mancante"
        );
    }
}
