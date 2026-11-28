//! Names of the running processes, to refuse a restore while the game is open.
//! Only the executable names are read: no process memory, no other data.
use crate::games::Game;
use std::collections::HashSet;

/// Lowercase executable names of every running process.
#[cfg(windows)]
pub fn running() -> Result<HashSet<String>, String> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    // SAFETY: plain Win32 calls; the handle is closed below and the entry is a
    // zero-initialised POD struct with its size set as the API requires.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return Err("Elenco dei processi non disponibile".into());
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut names = HashSet::new();
        let mut more = Process32FirstW(snapshot, &mut entry) != 0;
        while more {
            let exe = &entry.szExeFile;
            let len = exe.iter().position(|&c| c == 0).unwrap_or(exe.len());
            names.insert(String::from_utf16_lossy(&exe[..len]).to_lowercase());
            more = Process32NextW(snapshot, &mut entry) != 0;
        }
        CloseHandle(snapshot);
        Ok(names)
    }
}

#[cfg(not(windows))]
pub fn running() -> Result<HashSet<String>, String> {
    Ok(HashSet::new())
}

pub fn is_running(game: &Game, names: &HashSet<String>) -> bool {
    game.process
        .iter()
        .any(|exe| names.contains(&exe.to_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_lists_this_test_process() {
        let names = running().expect("process list");
        if cfg!(windows) {
            let me = std::env::current_exe().expect("exe");
            let me = me
                .file_name()
                .expect("name")
                .to_string_lossy()
                .to_lowercase();
            assert!(names.contains(&me), "{me} not in the list");
        }
    }

    #[test]
    fn match_is_case_insensitive() {
        let game = crate::games::find("fortnite").expect("game");
        let names = HashSet::from(["fortniteclient-win64-shipping.exe".to_string()]);
        assert!(is_running(game, &names));
        assert!(!is_running(game, &HashSet::new()));
    }
}
