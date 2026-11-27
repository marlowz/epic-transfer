use crate::manifests::{self, Manifest};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameStatus {
    Ok,
    Incomplete,
    MissingFolder,
}

#[derive(Debug, Clone)]
pub struct Game {
    pub guid: String,
    pub catalog_item_id: String,
    pub name: String,
    pub install_dir: PathBuf,
    pub folder_name: String,
    pub exe: String,
    pub size_bytes: u64,
    pub status: GameStatus,
}

pub fn scan_games(manifests_dir: &Path) -> Vec<Game> {
    let Ok(entries) = fs::read_dir(manifests_dir) else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    let mut games = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("item") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else { continue };
        let Ok(m) = manifests::parse(&text) else { continue };
        if m.app_name != m.main_game_app_name || !seen.insert(m.installation_guid.clone()) {
            continue;
        }
        games.push(to_game(m));
    }
    games
}

fn to_game(m: Manifest) -> Game {
    let install_dir = manifests::normalize_path(&m.install_location);
    let status = if m.bis_incomplete_install {
        GameStatus::Incomplete
    } else if !install_dir.is_dir() {
        GameStatus::MissingFolder
    } else {
        GameStatus::Ok
    };
    let size_bytes = if status == GameStatus::Ok { dir_size(&install_dir) } else { 0 };
    Game {
        guid: m.installation_guid,
        catalog_item_id: m.catalog_item_id,
        name: m.display_name,
        folder_name: m.mandatory_app_folder_name,
        exe: m.launch_executable,
        install_dir,
        size_bytes,
        status,
    }
}

pub fn dir_size(path: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(path) else { return 0 };
    entries
        .flatten()
        .map(|e| {
            let p = e.path();
            match e.file_type() {
                Ok(t) if t.is_dir() => dir_size(&p),
                Ok(t) if t.is_file() => e.metadata().map(|m| m.len()).unwrap_or(0),
                _ => 0,
            }
        })
        .sum()
}

#[derive(Debug, Clone)]
pub struct Drive {
    pub letter: char,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

pub fn list_fixed_drives() -> Vec<Drive> {
    use windows_sys::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives};
    const DRIVE_FIXED: u32 = 3;
    let mut out = Vec::new();
    let mask = unsafe { GetLogicalDrives() };
    for i in 0..26u32 {
        if mask & (1 << i) == 0 {
            continue;
        }
        let letter = (b'A' + i as u8) as char;
        let root: Vec<u16> = format!("{letter}:\\").encode_utf16().chain(Some(0)).collect();
        if unsafe { GetDriveTypeW(root.as_ptr()) } != DRIVE_FIXED {
            continue;
        }
        let (mut free_caller, mut total, mut free) = (0u64, 0u64, 0u64);
        let ok = unsafe {
            GetDiskFreeSpaceExW(root.as_ptr(), &mut free_caller, &mut total, &mut free)
        } != 0;
        if ok {
            out.push(Drive { letter, total_bytes: total, free_bytes: free_caller });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_drives_have_consistent_sizes() {
        for d in list_fixed_drives() {
            assert!(d.free_bytes <= d.total_bytes);
        }
    }

    fn item(app: &str, main: &str, guid: &str, loc: &str, incomplete: bool) -> String {
        format!(
            r#"{{"AppName":"{app}","MainGameAppName":"{main}","DisplayName":"{app}","InstallLocation":"{loc}","ManifestLocation":"{loc}/.egstore","StagingLocation":"{loc}/.egstore/bps","MandatoryAppFolderName":"{app}","LaunchExecutable":"g.exe","InstallationGuid":"{guid}","CatalogItemId":"c","CatalogNamespace":"n","bIsIncompleteInstall":{incomplete},"InstallSize":1}}"#
        )
    }

    #[test]
    fn skips_dlc_and_duplicates_and_pending() {
        let root = tempfile::tempdir().unwrap();
        let game_dir = root.path().join("GameA");
        fs::create_dir_all(&game_dir).unwrap();
        fs::write(game_dir.join("a.bin"), vec![0u8; 100]).unwrap();

        let manifests = root.path().join("Manifests");
        fs::create_dir_all(manifests.join("Pending")).unwrap();
        let loc = game_dir.to_string_lossy().replace('\\', "\\\\");
        fs::write(manifests.join("1.item"), item("GameA", "GameA", "G1", &loc, false)).unwrap();
        fs::write(manifests.join("2.item"), item("GameA-DLC", "GameA", "G2", &loc, false)).unwrap();
        fs::write(manifests.join("Pending").join("3.item"), item("GameA", "GameA", "G1", &loc, false)).unwrap();

        let games = scan_games(&manifests);
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].name, "GameA");
        assert_eq!(games[0].size_bytes, 100);
        assert_eq!(games[0].status, GameStatus::Ok);
    }

    #[test]
    fn marks_incomplete_and_missing_folder() {
        let root = tempfile::tempdir().unwrap();
        let manifests = root.path().join("Manifests");
        fs::create_dir_all(&manifests).unwrap();
        fs::write(manifests.join("1.item"), item("Broken", "Broken", "G9", r"D:\\nope\\Broken", true)).unwrap();
        fs::write(manifests.join("2.item"), item("Gone", "Gone", "G8", r"D:\\nope\\Gone", false)).unwrap();

        let mut games = scan_games(&manifests);
        games.sort_by(|a, b| a.name.cmp(&b.name));
        assert_eq!(games[0].status, GameStatus::Incomplete);
        assert_eq!(games[1].status, GameStatus::MissingFolder);
    }
}
