use std::fs;
use std::path::{Component, Path, PathBuf};
use thiserror::Error;
use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};

const ONE_GIB: u64 = 1 << 30;

#[derive(Debug, Error)]
pub enum CheckError {
    #[error("папка игры не найдена: {}", .0.display())]
    SourceMissing(PathBuf),
    #[error("целевая папка находится внутри исходной")]
    TargetInsideSource,
    #[error("целевая папка уже существует: {}", .0.display())]
    TargetExists(PathBuf),
    #[error("исходная и целевая папки на одном диске")]
    SameVolume,
    #[error("недостаточно места: нужно {needed} байт, свободно {free}")]
    NotEnoughSpace { needed: u64, free: u64 },
    #[error("запущен Epic Games Launcher: {0}")]
    LauncherRunning(String),
    #[error("игра запущена: {0}")]
    GameRunning(String),
    #[error("нет записи в папку: {}", .0.display())]
    TargetNotWritable(PathBuf),
}

#[derive(Debug, Clone)]
pub struct ProcInfo {
    pub name: String,
    pub path: Option<PathBuf>,
}

pub fn required_free_bytes(source_bytes: u64) -> u64 {
    source_bytes * 105 / 100 + ONE_GIB
}

pub fn check_space(free: u64, source_bytes: u64) -> Result<(), CheckError> {
    let needed = required_free_bytes(source_bytes);
    if free < needed {
        return Err(CheckError::NotEnoughSpace { needed, free });
    }
    Ok(())
}

pub fn check_paths(source: &Path, target: &Path) -> Result<(), CheckError> {
    if !source.is_dir() {
        return Err(CheckError::SourceMissing(source.to_path_buf()));
    }
    if target.starts_with(source) {
        return Err(CheckError::TargetInsideSource);
    }
    if target.exists() {
        return Err(CheckError::TargetExists(target.to_path_buf()));
    }
    if same_volume(source, target) {
        return Err(CheckError::SameVolume);
    }
    Ok(())
}

pub fn same_volume(a: &Path, b: &Path) -> bool {
    volume_key(a) == volume_key(b)
}

fn volume_key(p: &Path) -> Option<String> {
    match p.components().next()? {
        Component::Prefix(prefix) => Some(
            prefix
                .as_os_str()
                .to_string_lossy()
                .trim_start_matches(r"\\?\")
                .to_uppercase(),
        ),
        _ => None,
    }
}

pub fn check_writable(dir: &Path) -> Result<(), CheckError> {
    let probe = dir.join(".epic-transfer-probe");
    let ok = fs::write(&probe, b"probe").is_ok() && fs::remove_file(&probe).is_ok();
    if ok {
        Ok(())
    } else {
        Err(CheckError::TargetNotWritable(dir.to_path_buf()))
    }
}

pub fn check_not_running(
    procs: &[ProcInfo],
    launcher_names: &[&str],
    game_exe: &str,
    install_dir: &Path,
) -> Result<(), CheckError> {
    for p in procs {
        if launcher_names.iter().any(|n| n.eq_ignore_ascii_case(&p.name)) {
            return Err(CheckError::LauncherRunning(p.name.clone()));
        }
        let by_name = p.name.eq_ignore_ascii_case(game_exe);
        let by_path = p.path.as_deref().is_some_and(|x| x.starts_with(install_dir));
        if by_name || by_path {
            return Err(CheckError::GameRunning(p.name.clone()));
        }
    }
    Ok(())
}

pub fn running_processes() -> Vec<ProcInfo> {
    let mut out = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return out;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let name = wide_to_string(&entry.szExeFile);
                let path = process_image_path(entry.th32ProcessID);
                out.push(ProcInfo { name, path });
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    out
}

fn process_image_path(pid: u32) -> Option<PathBuf> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) != 0;
        CloseHandle(h);
        ok.then(|| PathBuf::from(String::from_utf16_lossy(&buf[..len as usize])))
    }
}

fn wide_to_string(w: &[u16]) -> String {
    let end = w.iter().position(|&c| c == 0).unwrap_or(w.len());
    String::from_utf16_lossy(&w[..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_space_is_source_plus_five_percent_plus_one_gib() {
        assert_eq!(required_free_bytes(100), 105 + (1u64 << 30));
    }

    #[test]
    fn space_check_fails_when_free_is_short() {
        let need = required_free_bytes(1000);
        assert!(matches!(check_space(need - 1, 1000), Err(CheckError::NotEnoughSpace { .. })));
        assert!(check_space(need, 1000).is_ok());
    }

    #[test]
    fn target_inside_source_is_rejected() {
        let root = tempfile::tempdir().unwrap();
        let src = root.path().join("Game");
        fs::create_dir_all(&src).unwrap();
        let target = src.join("nested");
        assert!(matches!(check_paths(&src, &target), Err(CheckError::TargetInsideSource)));
    }

    #[test]
    fn existing_target_is_rejected() {
        let root = tempfile::tempdir().unwrap();
        let src = root.path().join("Game");
        let dst = root.path().join("Other");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&dst).unwrap();
        assert!(matches!(check_paths(&src, &dst), Err(CheckError::TargetExists(_))));
    }

    #[test]
    fn missing_source_is_rejected() {
        let root = tempfile::tempdir().unwrap();
        let src = root.path().join("Gone");
        let dst = root.path().join("New");
        assert!(matches!(check_paths(&src, &dst), Err(CheckError::SourceMissing(_))));
    }

    #[test]
    fn same_volume_compares_drive_letters() {
        assert!(same_volume(Path::new(r"D:\a"), Path::new(r"d:\b")));
        assert!(!same_volume(Path::new(r"D:\a"), Path::new(r"E:\b")));
    }

    #[test]
    fn running_game_matches_by_exe_name_case_insensitive() {
        let procs = vec![ProcInfo { name: "Brotato.EXE".into(), path: None }];
        let r = check_not_running(&procs, &[], "brotato.exe", Path::new(r"D:\games\Brotato"));
        assert!(matches!(r, Err(CheckError::GameRunning(_))));
    }

    #[test]
    fn process_inside_install_dir_blocks_move() {
        let procs = vec![ProcInfo {
            name: "helper.exe".into(),
            path: Some(PathBuf::from(r"D:\games\Brotato\bin\helper.exe")),
        }];
        let r = check_not_running(&procs, &[], "brotato.exe", Path::new(r"D:\games\Brotato"));
        assert!(matches!(r, Err(CheckError::GameRunning(_))));
    }

    #[test]
    fn launcher_running_blocks_move() {
        let procs = vec![ProcInfo { name: "EpicGamesLauncher.exe".into(), path: None }];
        let r = check_not_running(
            &procs,
            &["EpicGamesLauncher.exe", "EpicWebHelper.exe"],
            "x.exe",
            Path::new(r"D:\g"),
        );
        assert!(matches!(r, Err(CheckError::LauncherRunning(_))));
    }

    #[test]
    fn writable_dir_passes_and_leaves_no_probe_file() {
        let root = tempfile::tempdir().unwrap();
        check_writable(root.path()).unwrap();
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
    }
}
