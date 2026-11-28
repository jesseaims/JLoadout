//! Games JLoadout does not know yet, noticed while they run, and the folders where
//! they probably keep their settings. Nothing is added without the user: the
//! interface proposes, the user confirms.
//!
//! - A running program is a game when its executable sits in a store library
//!   (`steamapps\common\<game>`, `Epic Games\<game>`, ...). Only the executable
//!   path is read, never the command line or the process memory.
//! - Settings folders are guessed by name in the usual places (Documents\My Games,
//!   AppData, LocalLow, Saved Games) and in the install folder. Only folder and
//!   file names, sizes and dates are read, never the contents.
use crate::games;
use crate::roots::Roots;
use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// Path segments after which the next segment is the game's folder. Lowercase.
const LIBRARIES: [&[&str]; 9] = [
    &["steamapps", "common"],
    &["epic games"],
    &["ea games"],
    &["origin games"],
    &["ubisoft game launcher", "games"],
    &["gog galaxy", "games"],
    &["gog games"],
    &["xboxgames"],
    &["riot games"],
];

/// Folders of a library that are tools, not games. Lowercase.
const NOT_GAMES: [&str; 12] = [
    "launcher",
    "epic online services",
    "directxredist",
    "steamworks shared",
    "steam controller configs",
    "steamvr",
    "riot client",
    "ea desktop",
    "ea app",
    "ubisoft connect",
    "gog galaxy",
    "_commonredist",
];

/// Programs next to a game that are not the game itself (lowercase substrings).
const NOT_GAME_PROGRAMS: [&str; 12] = [
    "crash",
    "report",
    "helper",
    "setup",
    "install",
    "update",
    "redist",
    "anticheat",
    "easyanticheat",
    "battleye",
    "overlay",
    "unins",
];

/// Folders that never hold settings (lowercase); not entered while searching.
const SKIP_DIRS: [&str; 11] = [
    "logs",
    "log",
    "temp",
    "tmp",
    "mods",
    "saves",
    "savegames",
    "paks",
    "movies",
    "videos",
    "demos",
];
/// Same, for folder names containing these (lowercase): crash reports, caches,
/// backups, replays, translations, anti-cheat and mod loaders.
const SKIP_PARTS: [&str; 15] = [
    "cache",
    "crash",
    "backup",
    "replay",
    "localiz",
    "locale",
    "battleye",
    "anticheat",
    "shader",
    "download",
    "screenshot",
    "melonloader",
    "redist",
    "dependencies",
    "webview",
];

fn skipped(dir: &str) -> bool {
    dir.starts_with('.') || SKIP_DIRS.contains(&dir) || SKIP_PARTS.iter().any(|p| dir.contains(p))
}

/// Top-level folders whose name matches too many games to mean anything.
const GENERIC: [&str; 16] = [
    "microsoft",
    "packages",
    "programs",
    "temp",
    "nvidia",
    "nvidia corporation",
    "unity",
    "steam",
    "epic games",
    "epicgameslauncher",
    "unrealengine",
    "electronic arts",
    "ubisoft",
    "riot games",
    "rockstar games",
    "my games",
];

/// Program names that say nothing about the game ("Game.exe", "Launcher.exe").
const COMMON_WORDS: [&str; 10] = [
    "game", "games", "start", "launcher", "client", "play", "main", "win64", "shipping", "binaries",
];

/// Extensions of files that are usually settings.
const SETTINGS_EXT: [&str; 10] = [
    "ini", "cfg", "conf", "config", "txt", "json", "xml", "yaml", "yml", "lua",
];
/// In an install folder only these count: text and JSON files there are game data.
const INSTALL_EXT: [&str; 2] = ["ini", "cfg"];

const MAX_DEPTH: usize = 4;
const MAX_DIRS: usize = 400;
const MAX_SUGGESTIONS: usize = 5;
/// A folder whose files are all small and few is copied whole.
const WHOLE_MAX_FILES: usize = 50;
const WHOLE_MAX_BYTES: u64 = 4 * 1024 * 1024;

/// A running game JLoadout does not know.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Candidate {
    /// The game's folder in its library, used as its name.
    pub name: String,
    /// Executable file name.
    pub process: String,
    /// Full path of the executable.
    pub path: String,
}

/// A folder that may hold the game's settings.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Suggestion {
    pub folder: String,
    /// Settings-like files directly in it.
    pub files: usize,
    /// Newest change of those files (ms since the epoch).
    pub modified: Option<u64>,
    /// File patterns to propose: empty for all files.
    pub include: String,
}

/// Full paths of the running programs.
#[cfg(windows)]
pub fn programs() -> Vec<PathBuf> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };

    let mut pids = Vec::new();
    // SAFETY: plain Win32 calls; the handle is closed below and the entry is a
    // zero-initialised POD struct with its size set as the API requires.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return Vec::new();
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(snapshot, &mut entry) != 0;
        while more {
            pids.push(entry.th32ProcessID);
            more = Process32NextW(snapshot, &mut entry) != 0;
        }
        CloseHandle(snapshot);
    }

    let mut seen = HashSet::new();
    let mut paths = Vec::new();
    for pid in pids.into_iter().filter(|&pid| pid != 0) {
        // SAFETY: the handle is checked and closed; the buffer length is passed in
        // and updated by the call to the number of characters written.
        let path = unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if handle.is_null() {
                continue;
            }
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok =
                QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len);
            CloseHandle(handle);
            if ok == 0 {
                continue;
            }
            String::from_utf16_lossy(&buf[..len as usize])
        };
        if seen.insert(path.to_lowercase()) {
            paths.push(PathBuf::from(path));
        }
    }
    paths
}

#[cfg(not(windows))]
pub fn programs() -> Vec<PathBuf> {
    Vec::new()
}

/// The game's folder in a store library, if the program sits in one.
pub fn library_game(path: &Path) -> Option<String> {
    let parts: Vec<String> = path
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let lower: Vec<String> = parts.iter().map(|p| p.to_lowercase()).collect();
    // The game folder must be followed by at least the executable.
    for start in 0..lower.len() {
        for marker in LIBRARIES {
            let end = start + marker.len();
            if end + 1 < lower.len() && lower[start..end].iter().eq(marker.iter()) {
                let name = &parts[end];
                if NOT_GAMES.contains(&lower[end].as_str()) {
                    return None;
                }
                return Some(name.clone());
            }
        }
    }
    None
}

fn is_game_program(file: &str) -> bool {
    let lower = file.to_lowercase();
    lower.ends_with(".exe") && !NOT_GAME_PROGRAMS.iter().any(|p| lower.contains(p))
}

/// Running games that are not in `known` (lowercase executable names of the
/// catalog), one per game, sorted by name.
pub fn candidates(programs: &[PathBuf], known: &HashSet<String>) -> Vec<Candidate> {
    let mut found: Vec<Candidate> = Vec::new();
    let mut known_games: HashSet<String> = HashSet::new();
    for path in programs {
        let (Some(name), Some(file)) = (
            library_game(path),
            path.file_name().map(|f| f.to_string_lossy().into_owned()),
        ) else {
            continue;
        };
        let key = name.to_lowercase();
        if known.contains(&file.to_lowercase()) {
            // A known game: its other programs (launcher, helper) are not new games.
            known_games.insert(key);
            continue;
        }
        if !is_game_program(&file) {
            continue;
        }
        let candidate = Candidate {
            name,
            process: file,
            path: path.to_string_lossy().into_owned(),
        };
        match found.iter_mut().find(|c| c.name.to_lowercase() == key) {
            // Prefer the game over its own launcher.
            Some(existing)
                if existing.process.to_lowercase().contains("launcher")
                    && !candidate.process.to_lowercase().contains("launcher") =>
            {
                *existing = candidate
            }
            Some(_) => {}
            None => found.push(candidate),
        }
    }
    found.retain(|c| !known_games.contains(&c.name.to_lowercase()));
    found.sort_by_key(|c| c.name.to_lowercase());
    found
}

/// Lowercase letters and digits only: "Tom Clancy's Rainbow Six" → "tomclancysrainbowsix".
fn squash(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Names the settings folder may have: the game's, the program's and the
/// program's first word ("FortniteClient-Win64-Shipping" → "fortniteclient").
fn keys(name: &str, process: &str) -> Vec<String> {
    let stem = if process.to_lowercase().ends_with(".exe") {
        &process[..process.len() - 4]
    } else {
        process
    };
    let first = stem.split(['-', '_', ' ', '.']).next().unwrap_or(stem);
    let mut keys: Vec<String> = Vec::new();
    for key in [squash(name), squash(stem), squash(first)] {
        if key.chars().count() >= 4 && !COMMON_WORDS.contains(&key.as_str()) && !keys.contains(&key)
        {
            keys.push(key);
        }
    }
    keys
}

/// 3 for the same name, 2 when one contains the other, 0 otherwise.
fn name_score(folder: &str, keys: &[String]) -> u32 {
    if GENERIC.contains(&folder.to_lowercase().as_str()) {
        return 0;
    }
    let folder = squash(folder);
    if folder.chars().count() < 4 {
        return 0;
    }
    keys.iter()
        .map(|key| {
            if *key == folder {
                3
            } else if (folder.chars().count() >= 5 && key.contains(&folder))
                || (key.chars().count() >= 5 && folder.contains(key.as_str()))
            {
                2
            } else {
                0
            }
        })
        .max()
        .unwrap_or(0)
}

fn subdirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut list: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .map(|e| e.path())
        .collect();
    list.sort();
    list
}

fn extension(name: &str) -> Option<String> {
    Path::new(name)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
}

/// Settings-like files directly in `dir`, or None if there are none. With
/// `whole`, a folder holding only a few small settings files is copied whole.
fn settings_in(dir: &Path, exts: &[&str], whole: bool) -> Option<Suggestion> {
    let entries = fs::read_dir(dir).ok()?;
    let mut files = 0;
    let mut others = false;
    let mut total = 0u64;
    let mut modified: Option<u64> = None;
    let mut types: Vec<String> = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let Ok(meta) = entry.metadata() else { continue };
        if !meta.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if crate::custom::EXCLUDE
            .iter()
            .any(|p| games::matches(p, &name))
        {
            continue;
        }
        let ext = extension(&name);
        match ext.as_deref() {
            Some(e) if exts.contains(&e) => {
                files += 1;
                total += meta.len();
                let time = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_millis() as u64);
                modified = modified.max(time);
                let pattern = format!("*.{e}");
                if !types.contains(&pattern) {
                    types.push(pattern);
                }
            }
            _ => others = true,
        }
    }
    if files == 0 {
        return None;
    }
    types.sort();
    let whole = whole && !others && files <= WHOLE_MAX_FILES && total <= WHOLE_MAX_BYTES;
    Some(Suggestion {
        folder: dir.to_string_lossy().into_owned(),
        files,
        modified,
        include: if whole {
            String::new()
        } else {
            types.join(", ")
        },
    })
}

/// Folders with settings under `top` (itself included), with their score.
fn walk(top: &Path, score: u32, exts: &[&str], whole: bool, out: &mut Vec<(u32, Suggestion)>) {
    let mut queue = vec![(top.to_path_buf(), 0usize)];
    let mut visited = 0;
    while let Some((dir, depth)) = queue.pop() {
        visited += 1;
        if visited > MAX_DIRS {
            break;
        }
        if let Some(found) = settings_in(&dir, exts, whole) {
            let name = dir
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            // Unreal keeps settings in Saved\Config\Windows (or WindowsClient).
            let bonus = u32::from(
                name.contains("config") || name.contains("setting") || name.starts_with("windows"),
            );
            out.push((score + bonus, found));
        }
        if depth < MAX_DEPTH {
            for sub in subdirs(&dir).into_iter().rev() {
                let lower = sub
                    .file_name()
                    .map(|n| n.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                if !skipped(&lower) {
                    queue.push((sub, depth + 1));
                }
            }
        }
    }
}

/// Places to look, with how deep the game's folder can be (2 for
/// `<company>\<game>`, as in Documents and LocalLow).
fn places(roots: &Roots) -> Vec<(PathBuf, usize)> {
    let mut places = Vec::new();
    if let Some(docs) = roots.get("documents") {
        places.push((docs.join("My Games"), 1));
        places.push((docs.to_path_buf(), 2));
    }
    if let Some(local) = roots.get("localappdata") {
        places.push((local.to_path_buf(), 1));
        if let Some(low) = local.parent().map(|p| p.join("LocalLow")) {
            places.push((low, 2));
        }
    }
    for root in ["appdata", "saved_games"] {
        if let Some(path) = roots.get(root) {
            places.push((path.to_path_buf(), 1));
        }
    }
    places
}

/// Folders that may hold the settings of the game `name` whose program is
/// `program` (full path), best first.
pub fn suggest(roots: &Roots, name: &str, program: &Path) -> Vec<Suggestion> {
    let process = program
        .file_name()
        .map(|f| f.to_string_lossy().into_owned())
        .unwrap_or_default();
    let keys = keys(name, &process);
    let mut found: Vec<(u32, Suggestion)> = Vec::new();
    let mut seen_tops: HashSet<PathBuf> = HashSet::new();
    for (place, depth) in places(roots) {
        let mut level = vec![place];
        for _ in 0..depth {
            let mut next = Vec::new();
            for dir in &level {
                for sub in subdirs(dir) {
                    let leaf = sub
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    let score = name_score(&leaf, &keys);
                    if score == 0 {
                        // Maybe a company folder: the game can be inside it.
                        next.push(sub);
                    } else if seen_tops.insert(sub.clone()) {
                        walk(&sub, score * 2, &SETTINGS_EXT, true, &mut found);
                    }
                }
            }
            level = next;
        }
    }
    // The install folder, after the user folders: some games keep an .ini there.
    if let Some(install) = install_dir(program, name) {
        walk(&install, 1, &INSTALL_EXT, false, &mut found);
    }
    found.sort_by(|(a, x), (b, y)| b.cmp(a).then(y.modified.cmp(&x.modified)));
    let mut out: Vec<Suggestion> = Vec::new();
    for (_, s) in found {
        if !out.iter().any(|o| o.folder == s.folder) {
            out.push(s);
        }
        if out.len() == MAX_SUGGESTIONS {
            break;
        }
    }
    out
}

/// The game's folder in its library: the ancestor of the program named `name`.
fn install_dir(program: &Path, name: &str) -> Option<PathBuf> {
    program
        .ancestors()
        .find(|a| a.file_name().is_some_and(|n| n.to_string_lossy() == name))
        .map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fsx::testutil::{put, TempDir};
    use std::collections::HashMap;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn library_programs_are_games_tools_are_not() {
        assert_eq!(
            library_game(&p(
                r"D:\SteamLibrary\steamapps\common\ELDEN RING\Game\eldenring.exe"
            )),
            Some("ELDEN RING".into())
        );
        assert_eq!(
            library_game(&p(
                r"C:\Program Files\Epic Games\GTAVEnhanced\GTA5_Enhanced.exe"
            )),
            Some("GTAVEnhanced".into())
        );
        assert_eq!(
            library_game(&p(
                r"C:\Program Files\Epic Games\Launcher\Portal\Binaries\Win64\EpicGamesLauncher.exe"
            )),
            None
        );
        assert_eq!(
            library_game(&p(
                r"C:\Program Files (x86)\Epic Games\Epic Online Services\EpicOnlineServicesUserHelper.exe"
            )),
            None
        );
        assert_eq!(
            library_game(&p(r"C:\Program Files (x86)\Steam\steam.exe")),
            None
        );
        assert_eq!(
            library_game(&p(r"C:\Riot Games\Riot Client\RiotClientServices.exe")),
            None
        );
        // The library folder alone is not a game.
        assert_eq!(
            library_game(&p(r"C:\Program Files\Epic Games\setup.exe")),
            None
        );
    }

    #[test]
    fn candidates_skip_known_games_tools_and_duplicates() {
        let running = [
            p(r"C:\Steam\steamapps\common\Rocket League\Binaries\Win64\RocketLeague.exe"),
            p(r"C:\Steam\steamapps\common\Rocket League\Binaries\Win64\CrashReportClient.exe"),
            p(
                r"C:\Program Files\Epic Games\Fortnite\FortniteGame\Binaries\Win64\FortniteClient-Win64-Shipping.exe",
            ),
            p(
                r"C:\Program Files\Epic Games\Fortnite\FortniteGame\Binaries\Win64\FortniteLauncher.exe",
            ),
            p(r"C:\Program Files\Epic Games\GTAVEnhanced\PlayGTAV-Launcher.exe"),
            p(r"C:\Program Files\Epic Games\GTAVEnhanced\GTA5_Enhanced.exe"),
            p(r"C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe"),
        ];
        let known = HashSet::from(["fortniteclient-win64-shipping.exe".to_string()]);
        let found = candidates(&running, &known);
        let names: Vec<_> = found
            .iter()
            .map(|c| (c.name.as_str(), c.process.as_str()))
            .collect();
        assert_eq!(
            names,
            [
                ("GTAVEnhanced", "GTA5_Enhanced.exe"),
                ("Rocket League", "RocketLeague.exe")
            ]
        );
    }

    #[test]
    fn keys_and_name_scores() {
        let k = keys("Tom Clancy's Rainbow Six Siege", "RainbowSix.exe");
        assert_eq!(k, ["tomclancysrainbowsixsiege", "rainbowsix"]);
        assert_eq!(name_score("Rainbow Six - Siege", &k), 2);
        assert_eq!(name_score("RainbowSix", &k), 3);
        assert_eq!(name_score("Steam", &keys("Steam Racer", "racer.exe")), 0);
        assert_eq!(name_score("Sun", &keys("Sun Haven", "SunHaven.exe")), 0);
        assert_eq!(name_score("Discord", &k), 0);
    }

    #[test]
    fn suggestions_find_the_settings_folder_first() {
        let dir = TempDir::new("discover");
        let home = dir.path().join("Users/me");
        let docs = home.join("Documents");
        let local = home.join("AppData/Local");
        let roaming = home.join("AppData/Roaming");
        // Unreal: LocalAppData\<Project>\Saved\Config\Windows.
        put(
            &local.join("RocketLeague/Saved/Config/Windows"),
            "GameUserSettings.ini",
            "[x]",
        );
        put(
            &local.join("RocketLeague/Saved/Logs"),
            "launch.ini",
            "not settings",
        );
        put(
            &local.join("RocketLeague/Saved/Config/Windows"),
            "auth_token.ini",
            "secret",
        );
        // A company folder in Documents.
        put(
            &docs.join("Psyonix/Rocket League/TAGame/Config"),
            "TASystemSettings.ini",
            "[y]",
        );
        // Unity: LocalLow\<Company>\<Game>.
        put(
            &home.join("AppData/LocalLow/Psyonix/RocketLeague"),
            "prefs.json",
            "{}",
        );
        // Unrelated folders.
        put(&roaming.join("Discord"), "settings.json", "{}");
        put(&local.join("Rocket Chat"), "config.json", "{}");
        // The install folder: only .ini and .cfg count there.
        let install = dir.path().join("Steam/steamapps/common/Rocket League");
        put(&install, "readme.txt", "x");
        put(&install.join("Binaries/Win64"), "RocketLeague.exe", "MZ");
        put(&install.join("Binaries/Win64"), "boot.ini", "[z]");

        let roots = Roots::with(HashMap::from([
            ("documents".to_string(), docs.clone()),
            ("localappdata".to_string(), local.clone()),
            ("appdata".to_string(), roaming.clone()),
        ]));
        let found = suggest(
            &roots,
            "Rocket League",
            &install.join("Binaries/Win64/RocketLeague.exe"),
        );
        let folders: Vec<String> = found
            .iter()
            .map(|s| {
                Path::new(&s.folder)
                    .strip_prefix(dir.path())
                    .expect("inside")
                    .to_string_lossy()
                    .replace('\\', "/")
            })
            .collect();
        // Config folders first (newest first among them), then the others.
        let mut top = folders[..2].to_vec();
        top.sort();
        assert_eq!(
            top,
            [
                "Users/me/AppData/Local/RocketLeague/Saved/Config/Windows",
                "Users/me/Documents/Psyonix/Rocket League/TAGame/Config",
            ]
        );
        assert_eq!(
            folders[2..],
            [
                "Users/me/AppData/LocalLow/Psyonix/RocketLeague",
                "Steam/steamapps/common/Rocket League/Binaries/Win64",
            ]
        );
        // Credentials are not counted; the install folder proposes only its .ini.
        let unreal = found
            .iter()
            .find(|s| s.folder.ends_with("Windows"))
            .expect("unreal");
        assert_eq!(unreal.files, 1);
        assert_eq!(unreal.include, "");
        assert_eq!(found[3].include, "*.ini");
        assert!(unreal.modified.is_some());
        assert_eq!(keys("Racer", "Game.exe"), ["racer"]);
    }

    #[test]
    fn folders_with_other_files_propose_patterns() {
        let dir = TempDir::new("discover-mixed");
        put(dir.path(), "video.ini", "[v]");
        put(dir.path(), "input.cfg", "jump");
        put(dir.path(), "progress.dat", "binary");
        let found = settings_in(dir.path(), &SETTINGS_EXT, true).expect("settings");
        assert_eq!(found.files, 2);
        assert_eq!(found.include, "*.cfg, *.ini");
        assert!(settings_in(&dir.path().join("missing"), &SETTINGS_EXT, true).is_none());
    }
}
