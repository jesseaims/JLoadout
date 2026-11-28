//! Game definitions (games/*.json, embedded at build time) and the scan of the
//! settings files they describe. Rules are in docs/PLAN.md §4: known roots, paths
//! relative to their root with `/`, `{account}` as the only placeholder, file name
//! patterns with `*` and `?`, symbolic links and junctions never followed.
use crate::fsx;
use crate::roots::Roots;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

/// Path segment meaning "every subfolder is an account".
pub const ACCOUNT: &str = "{account}";
/// Roots the backend can resolve (roots.rs). A definition using another root fails
/// the tests until its resolution is implemented.
pub const ROOTS: [&str; 4] = ["appdata", "localappdata", "documents", "saved_games"];
/// Root of a game added by the user: the parent of the folder they chose
/// (`Game::folder`), so its files sit under one relative folder like every root.
pub const CUSTOM: &str = "custom";
/// Larger files are not settings: they are skipped by the scan.
pub const MAX_FILE: u64 = 16 * 1024 * 1024;

const SOURCES: &[(&str, &str)] = &[
    ("fortnite", include_str!("../../games/fortnite.json")),
    (
        "minecraft-java",
        include_str!("../../games/minecraft-java.json"),
    ),
    (
        "rainbow-six-siege",
        include_str!("../../games/rainbow-six-siege.json"),
    ),
];

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Game {
    pub id: String,
    pub name: String,
    pub verified: bool,
    pub process: Vec<String>,
    pub detect: Vec<Location>,
    pub files: Vec<FileSet>,
    pub exclude: Vec<String>,
    pub notes: Notes,
    /// Absolute settings folder of a game added by the user (root `custom`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Location {
    pub root: String,
    pub path: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FileSet {
    pub root: String,
    pub path: String,
    pub include: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Notes {
    pub it: String,
    pub en: String,
}

/// A settings file found on disk.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub root: String,
    /// Path relative to the root, with `/` and the real account folder name.
    pub path: String,
    pub abs: PathBuf,
}

fn parse(id: &str, source: &str) -> Result<Game, String> {
    let invalid = |detail: String| format!("Definizione del gioco non valida: {id} ({detail})");
    let game: Game = serde_json::from_str(source).map_err(|e| invalid(e.to_string()))?;
    validate(&game).map_err(invalid)?;
    if game.id != id {
        return Err(invalid("id".into()));
    }
    Ok(game)
}

/// Every embedded definition, parsed and checked once.
pub fn all() -> Result<&'static [Game], String> {
    static GAMES: OnceLock<Result<Vec<Game>, String>> = OnceLock::new();
    GAMES
        .get_or_init(|| SOURCES.iter().map(|(id, src)| parse(id, src)).collect())
        .as_deref()
        .map_err(Clone::clone)
}

pub fn find(id: &str) -> Result<&'static Game, String> {
    all()?
        .iter()
        .find(|g| g.id == id)
        .ok_or_else(|| format!("Gioco sconosciuto: {id}"))
}

/// Built-in games followed by the ones the user added.
pub fn catalog() -> Result<Vec<Game>, String> {
    let mut games = all()?.to_vec();
    games.extend(crate::custom::load_all()?);
    Ok(games)
}

/// A built-in game or one the user added.
pub fn lookup(id: &str) -> Result<Game, String> {
    if let Ok(game) = find(id) {
        return Ok(game.clone());
    }
    crate::custom::load_all()?
        .into_iter()
        .find(|g| g.id == id)
        .ok_or_else(|| format!("Gioco sconosciuto: {id}"))
}

/// Base folder of a root for `game`: a system root, or for `custom` the parent of
/// the folder the user chose.
pub fn base(game: &Game, roots: &Roots, root: &str) -> Option<PathBuf> {
    if root == CUSTOM {
        let folder = PathBuf::from(game.folder.as_deref()?);
        return folder.parent().map(PathBuf::from);
    }
    roots.get(root).map(PathBuf::from)
}

/// A single folder or file name that is safe on Windows and cannot leave its parent.
pub fn check_segment(segment: &str) -> Result<(), String> {
    let bad = segment.is_empty()
        || segment == "."
        || segment == ".."
        || segment.ends_with('.')
        || segment.ends_with(' ')
        || segment
            .chars()
            .any(|c| c.is_control() || r#"<>:"/\|?*{}"#.contains(c));
    if bad {
        Err(format!("Percorso non sicuro: {segment}"))
    } else {
        Ok(())
    }
}

/// Splits a relative path into checked segments; `{account}` only if allowed.
pub fn split_path(path: &str, allow_account: bool) -> Result<Vec<&str>, String> {
    let segments: Vec<&str> = path.split('/').collect();
    for segment in &segments {
        if allow_account && *segment == ACCOUNT {
            continue;
        }
        check_segment(segment).map_err(|_| format!("Percorso non sicuro: {path}"))?;
    }
    Ok(segments)
}

fn check_pattern(pattern: &str) -> Result<(), String> {
    if pattern.is_empty() || pattern.contains(['/', '\\']) || pattern == ".." {
        return Err(format!("modello non valido: {pattern}"));
    }
    Ok(())
}

fn check_root(game: &Game, root: &str) -> Result<(), String> {
    if ROOTS.contains(&root) || (root == CUSTOM && game.folder.is_some()) {
        Ok(())
    } else {
        Err(format!("radice sconosciuta: {root}"))
    }
}

pub fn validate(game: &Game) -> Result<(), String> {
    let id_ok = !game.id.is_empty()
        && game.id.split('-').all(|p| {
            !p.is_empty()
                && p.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        });
    if !id_ok || game.name.trim().is_empty() {
        return Err("id o nome".into());
    }
    // A game added by the user may leave out its process name.
    if (game.process.is_empty() && game.folder.is_none())
        || game.detect.is_empty()
        || game.files.is_empty()
    {
        return Err("process, detect e files non possono essere vuoti".into());
    }
    if let Some(folder) = &game.folder {
        let path = std::path::Path::new(folder);
        if !path.is_absolute() || path.parent().is_none() {
            return Err("cartella non valida".into());
        }
    }
    if game.exclude.is_empty() {
        return Err("exclude è obbligatorio".into());
    }
    for exe in &game.process {
        check_segment(exe)?;
        if !exe.to_ascii_lowercase().ends_with(".exe") {
            return Err(format!("processo non valido: {exe}"));
        }
    }
    for location in &game.detect {
        check_root(game, &location.root)?;
        split_path(&location.path, false)?;
    }
    for set in &game.files {
        check_root(game, &set.root)?;
        split_path(&set.path, true)?;
        if set.include.is_empty() {
            return Err("include vuoto".into());
        }
        set.include.iter().try_for_each(|p| check_pattern(p))?;
    }
    game.exclude.iter().try_for_each(|p| check_pattern(p))?;
    if game.notes.it.trim().is_empty() || game.notes.en.trim().is_empty() {
        return Err("note mancanti".into());
    }
    Ok(())
}

/// Case-insensitive file name match with `*` (any run) and `?` (one character).
pub fn matches(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.to_lowercase().chars().collect();
    let n: Vec<char> = name.to_lowercase().chars().collect();
    let (mut pi, mut ni) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while ni < n.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == n[ni]) {
            pi += 1;
            ni += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some((pi, ni));
            pi += 1;
        } else if let Some((sp, sn)) = star {
            pi = sp + 1;
            ni = sn + 1;
            star = Some((sp, sn + 1));
        } else {
            return false;
        }
    }
    p[pi..].iter().all(|&c| c == '*')
}

fn wanted(game: &Game, set: &FileSet, name: &str) -> bool {
    set.include.iter().any(|p| matches(p, name)) && !game.exclude.iter().any(|p| matches(p, name))
}

/// True if any detection path exists on this PC.
pub fn detected(game: &Game, roots: &Roots) -> bool {
    game.detect.iter().any(|location| {
        base(game, roots, &location.root).is_some_and(|base| {
            split_path(&location.path, false)
                .map(|segments| segments.iter().fold(base, |p, s| p.join(s)).exists())
                .unwrap_or(false)
        })
    })
}

/// The folder that holds the game's settings on this PC: the deepest folder
/// containing every file found, or else the first detection path that exists.
pub fn location(game: &Game, roots: &Roots, found: &[Found]) -> Option<PathBuf> {
    let mut parents = found.iter().filter_map(|f| f.abs.parent());
    if let Some(first) = parents.next() {
        let mut common = first.to_path_buf();
        for parent in parents {
            while !parent.starts_with(&common) {
                if !common.pop() {
                    return None;
                }
            }
        }
        return Some(common);
    }
    game.detect.iter().find_map(|location| {
        let base = base(game, roots, &location.root)?;
        let segments = split_path(&location.path, false).ok()?;
        let path = segments.iter().fold(base, |p, s| p.join(s));
        path.is_dir().then_some(path)
    })
}

fn list_dir(dir: &std::path::Path) -> Result<Vec<String>, String> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("Cartella non leggibile: {} ({e})", dir.display())),
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry =
            entry.map_err(|e| format!("Cartella non leggibile: {} ({e})", dir.display()))?;
        // Names that are not valid Unicode cannot be stored in a manifest: skip them.
        if let Some(name) = entry.file_name().to_str() {
            if check_segment(name).is_ok() {
                names.push(name.to_string());
            }
        }
    }
    names.sort();
    Ok(names)
}

/// Settings files of `game` on this PC, sorted by root and path. Roots that are not
/// available, missing folders and files larger than MAX_FILE are skipped.
pub fn scan(game: &Game, roots: &Roots) -> Result<Vec<Found>, String> {
    let mut found = Vec::new();
    for set in &game.files {
        let Some(base) = base(game, roots, &set.root) else {
            continue;
        };
        // Folders reached so far, with their path relative to the root.
        let mut dirs: Vec<(PathBuf, Vec<String>)> = vec![(base, Vec::new())];
        for segment in split_path(&set.path, true)? {
            let mut next = Vec::new();
            for (dir, rel) in dirs {
                let children = if segment == ACCOUNT {
                    list_dir(&dir)?
                } else {
                    vec![segment.to_string()]
                };
                for child in children {
                    let path = dir.join(&child);
                    if fsx::is_real(&path, true) {
                        let mut rel = rel.clone();
                        rel.push(child);
                        next.push((path, rel));
                    }
                }
            }
            dirs = next;
        }
        for (dir, rel) in dirs {
            for name in list_dir(&dir)? {
                let abs = dir.join(&name);
                if !wanted(game, set, &name) || !fsx::is_real(&abs, false) {
                    continue;
                }
                if fs::metadata(&abs)
                    .map(|m| m.len() > MAX_FILE)
                    .unwrap_or(true)
                {
                    continue;
                }
                let mut path = rel.clone();
                path.push(name);
                found.push(Found {
                    root: set.root.clone(),
                    path: path.join("/"),
                    abs,
                });
            }
        }
    }
    found.sort_by(|a, b| (&a.root, &a.path).cmp(&(&b.root, &b.path)));
    found.dedup_by(|a, b| a.root == b.root && a.path == b.path);
    Ok(found)
}

/// True if a file (root + relative path) is one that `game` describes. Restore uses
/// it so a manifest can only write where the definition allows.
pub fn allowed(game: &Game, root: &str, path: &str) -> bool {
    let Ok(file) = split_path(path, false) else {
        return false;
    };
    game.files.iter().any(|set| {
        let Ok(dirs) = split_path(&set.path, true) else {
            return false;
        };
        set.root == root
            && file.len() == dirs.len() + 1
            && dirs
                .iter()
                .zip(&file)
                .all(|(d, f)| *d == ACCOUNT || d.eq_ignore_ascii_case(f))
            && file.last().is_some_and(|name| wanted(game, set, name))
    })
}

/// Absolute path of a file to restore. Folders already on disk must be real folders
/// (no links that could lead outside the root); missing ones are created later.
pub fn target(game: &Game, roots: &Roots, root: &str, path: &str) -> Result<PathBuf, String> {
    let unsafe_path = || format!("Percorso non sicuro: {path}");
    let mut abs = base(game, roots, root).ok_or_else(unsafe_path)?;
    for segment in split_path(path, false)? {
        abs.push(segment);
        if let Ok(meta) = fs::symlink_metadata(&abs) {
            if meta.file_type().is_symlink() {
                return Err(unsafe_path());
            }
        }
    }
    if abs.is_dir() {
        return Err(unsafe_path());
    }
    Ok(abs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fsx::testutil::{put, TempDir};

    fn roots(dir: &TempDir) -> Roots {
        Roots::with(
            ROOTS
                .iter()
                .map(|r| (r.to_string(), dir.path().join(r)))
                .collect(),
        )
    }

    #[test]
    fn every_definition_in_games_is_embedded_and_valid() {
        let games = all().expect("definitions");
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../games");
        let mut on_disk: Vec<String> = fs::read_dir(dir)
            .expect("games folder")
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter_map(|n| n.strip_suffix(".json").map(str::to_string))
            .collect();
        on_disk.sort();
        let mut embedded: Vec<String> = games.iter().map(|g| g.id.clone()).collect();
        embedded.sort();
        assert_eq!(embedded, on_disk);
    }

    #[test]
    fn patterns() {
        assert!(matches("*.ini", "GameSettings.INI"));
        assert!(matches("options*.txt", "optionsof.txt"));
        assert!(matches("a?c", "abc"));
        assert!(!matches("*.ini", "settings.ini.bak"));
        assert!(!matches("options.txt", "options.txt.old"));
        assert!(matches("*", ""));
    }

    #[test]
    fn unsafe_paths_are_rejected() {
        for bad in [
            "../x", "a/../b", "a//b", "C:/x", "a\\b", "a/{user}", "x/.", "a /b",
        ] {
            assert!(split_path(bad, true).is_err(), "{bad}");
        }
        assert!(split_path("a/{account}/b", true).is_ok());
        assert!(split_path("a/{account}/b", false).is_err());
    }

    #[test]
    fn scan_expands_accounts_and_applies_include_and_exclude() {
        let dir = TempDir::new("scan");
        let docs = dir.path().join("documents/My Games/Rainbow Six - Siege");
        put(&docs, "aaa/GameSettings.ini", "sens=10");
        put(&docs, "bbb/GameSettings.ini", "sens=20");
        put(&docs, "bbb/other.txt", "x");
        put(&docs, "GameSettings.ini", "not in an account folder");
        let game = find("rainbow-six-siege").expect("game");
        let found = scan(game, &roots(&dir)).expect("scan");
        let paths: Vec<_> = found.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            paths,
            vec![
                "My Games/Rainbow Six - Siege/aaa/GameSettings.ini",
                "My Games/Rainbow Six - Siege/bbb/GameSettings.ini"
            ]
        );
        assert!(detected(game, &roots(&dir)));
        // The folder shown to the user holds every account folder.
        assert_eq!(location(game, &roots(&dir), &found), Some(docs.clone()));
        // No settings yet: the detection folder.
        assert_eq!(location(game, &roots(&dir), &[]), Some(docs));
    }

    #[test]
    fn scan_skips_excluded_and_missing() {
        let dir = TempDir::new("exclude");
        let mc = dir.path().join("appdata/.minecraft");
        put(&mc, "options.txt", "fov:90");
        put(&mc, "launcher_accounts.json", "{\"token\":\"secret\"}");
        let game = find("minecraft-java").expect("game");
        let found = scan(game, &roots(&dir)).expect("scan");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path, ".minecraft/options.txt");

        // Horizon launcher: one options.txt per instance; launcher files stay out.
        let horizon = dir.path().join("appdata/horizon");
        put(&horizon, "instances/hypixel/options.txt", "fov:80");
        put(&horizon, "instances/hypixel/servers.dat", "x");
        put(&horizon, "instances/vanilla/options.txt", "fov:70");
        put(
            &dir.path().join("appdata/horizon-launcher"),
            "accounts.json",
            "{\"token\":\"secret\"}",
        );
        let found = scan(game, &roots(&dir)).expect("scan");
        let paths: Vec<_> = found.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                ".minecraft/options.txt",
                "horizon/instances/hypixel/options.txt",
                "horizon/instances/vanilla/options.txt"
            ]
        );

        let fortnite = find("fortnite").expect("game");
        assert!(scan(fortnite, &roots(&dir)).expect("scan").is_empty());
        assert!(!detected(fortnite, &roots(&dir)));
    }

    #[test]
    fn allowed_follows_the_definition() {
        let game = find("rainbow-six-siege").expect("game");
        let root = "documents";
        assert!(allowed(
            game,
            root,
            "My Games/Rainbow Six - Siege/abc/GameSettings.ini"
        ));
        assert!(!allowed(
            game,
            root,
            "My Games/Rainbow Six - Siege/GameSettings.ini"
        ));
        assert!(!allowed(
            game,
            root,
            "My Games/Rainbow Six - Siege/abc/evil.exe"
        ));
        assert!(!allowed(
            game,
            root,
            "My Games/Rainbow Six - Siege/../x/GameSettings.ini"
        ));
        assert!(!allowed(
            game,
            "appdata",
            "My Games/Rainbow Six - Siege/abc/GameSettings.ini"
        ));
    }

    #[cfg(windows)]
    #[test]
    fn scan_does_not_follow_junctions() {
        let dir = TempDir::new("junction");
        let outside = dir.path().join("outside");
        put(&outside, "GameSettings.ini", "outside the root");
        let siege = dir.path().join("documents/My Games/Rainbow Six - Siege");
        fs::create_dir_all(&siege).expect("mkdir");
        let link = siege.join("linked");
        let status = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(&outside)
            .output()
            .expect("mklink");
        assert!(status.status.success(), "mklink /J failed");
        let game = find("rainbow-six-siege").expect("game");
        assert!(scan(game, &roots(&dir)).expect("scan").is_empty());
        let rel = "My Games/Rainbow Six - Siege/linked/GameSettings.ini";
        assert!(target(game, &roots(&dir), "documents", rel).is_err());
    }
}
