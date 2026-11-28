//! Resolution of the roots used by the game definitions. Each root can be moved
//! with `JLOADOUT_ROOT_<NAME>` (for example `JLOADOUT_ROOT_DOCUMENTS`), so demos and
//! manual tests can run on synthetic folders instead of the real game folders.
use crate::games::ROOTS;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct Roots(HashMap<String, PathBuf>);

impl Roots {
    /// Roots of this PC, with the environment overrides applied.
    pub fn system() -> Self {
        let mut map = HashMap::new();
        for name in ROOTS {
            let var = format!("JLOADOUT_ROOT_{}", name.to_ascii_uppercase());
            let path = std::env::var_os(var)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
                .or_else(|| system_path(name));
            if let Some(path) = path {
                map.insert(name.to_string(), path);
            }
        }
        Roots(map)
    }

    #[cfg(test)]
    pub fn with(map: HashMap<String, PathBuf>) -> Self {
        Roots(map)
    }

    pub fn get(&self, name: &str) -> Option<&Path> {
        self.0.get(name).map(PathBuf::as_path)
    }
}

fn env_path(var: &str) -> Option<PathBuf> {
    std::env::var_os(var)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

fn system_path(name: &str) -> Option<PathBuf> {
    match name {
        "appdata" => env_path("APPDATA"),
        "localappdata" => env_path("LOCALAPPDATA"),
        "documents" => known::documents(),
        "saved_games" => known::saved_games(),
        _ => None,
    }
}

/// Windows known folders: the real location even when OneDrive or the user moved
/// Documents elsewhere.
#[cfg(windows)]
mod known {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::path::PathBuf;
    use windows_sys::core::GUID;
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::UI::Shell::{
        FOLDERID_Documents, FOLDERID_SavedGames, SHGetKnownFolderPath,
    };

    fn get(id: &GUID) -> Option<PathBuf> {
        let mut raw: *mut u16 = std::ptr::null_mut();
        // SAFETY: valid GUID pointer and out pointer; the returned buffer is a
        // NUL-terminated UTF-16 string that must be freed with CoTaskMemFree.
        let hr = unsafe { SHGetKnownFolderPath(id, 0, std::ptr::null_mut(), &mut raw) };
        let path = if hr >= 0 && !raw.is_null() {
            // SAFETY: the buffer is NUL-terminated (see above).
            let wide = unsafe {
                let len = (0..).take_while(|&i| *raw.add(i) != 0).count();
                std::slice::from_raw_parts(raw, len)
            };
            Some(PathBuf::from(OsString::from_wide(wide)))
        } else {
            None
        };
        // SAFETY: CoTaskMemFree accepts null and the pointer returned above.
        unsafe { CoTaskMemFree(raw as *const _) };
        path.filter(|p| !p.as_os_str().is_empty())
    }

    pub fn documents() -> Option<PathBuf> {
        get(&FOLDERID_Documents)
    }

    pub fn saved_games() -> Option<PathBuf> {
        get(&FOLDERID_SavedGames)
    }
}

#[cfg(not(windows))]
mod known {
    use std::path::PathBuf;
    pub fn documents() -> Option<PathBuf> {
        None
    }
    pub fn saved_games() -> Option<PathBuf> {
        None
    }
}
