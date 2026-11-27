use crate::catalog;
use crate::checks::{self, CheckError, ProcInfo};
use crate::manifest_update;
use crate::manifests::is_inside;
use crate::mover::{self, MoveError, MovePlan};
use crate::scan::{self, Game, GameStatus};
use serde::Serialize;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

static MOVE_CANCELLED: AtomicBool = AtomicBool::new(false);

const MANIFESTS_DIR: &str = r"C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests";
const EPIC_PROCESSES: [&str; 4] = [
    "EpicGamesLauncher.exe",
    "EpicWebHelper.exe",
    "UnrealCEFSubProcess.exe",
    "CrashReportClient.exe",
];
const EPIC_DIRS: [&str; 2] = [
    r"C:\Program Files (x86)\Epic Games\Launcher",
    r"C:\Program Files\Epic Games\Launcher",
];
const CATCACHE_PATH: &str = r"C:\ProgramData\Epic\EpicGamesLauncher\Data\Catalog\catcache.bin";
const INSTALLED_LIST_PATH: &str = r"C:\ProgramData\Epic\UnrealEngineLauncher\LauncherInstalled.dat";
const KEEP_BACKUPS: usize = 5;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameView {
    guid: String,
    name: String,
    size_bytes: u64,
    status: &'static str,
    install_dir: String,
    folder_name: String,
    cover_url: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveView {
    letter: String,
    total_bytes: u64,
    free_bytes: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanView {
    source_dir: String,
    target_dir: String,
    required_bytes: u64,
    free_bytes: u64,
    error: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultView {
    leftover_source: Option<String>,
    backup_dir: String,
}

pub fn status_str(s: &GameStatus) -> &'static str {
    match s {
        GameStatus::Ok => "ok",
        GameStatus::Incomplete => "incomplete",
        GameStatus::MissingFolder => "missingFolder",
    }
}

pub fn validate_folder_name(name: &str) -> Result<(), String> {
    let bad = name.is_empty() || name.contains(['\\', '/', ':']) || name == "." || name == "..";
    if bad {
        Err("Недопустимое имя папки".into())
    } else {
        Ok(())
    }
}

fn manifests_dir() -> PathBuf {
    PathBuf::from(MANIFESTS_DIR)
}

fn encode_query(value: &str) -> String {
    value.bytes().map(|b| match b {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
        _ => format!("%{b:02X}"),
    }).collect()
}

fn find_game(guid: &str) -> Result<Game, String> {
    scan::scan_games(&manifests_dir())
        .into_iter()
        .find(|g| g.guid == guid)
        .ok_or_else(|| "Игра не найдена".to_string())
}

fn target_root(letter: &str) -> Result<PathBuf, String> {
    let c = letter.chars().next().filter(|c| c.is_ascii_alphabetic() && letter.len() == 1);
    c.map(|c| PathBuf::from(format!("{}:\\", c.to_ascii_uppercase())))
        .ok_or_else(|| "Некорректный диск".into())
}

fn build_plan(game: &Game, letter: &str, folder_name: &str, backup_dir: &Path) -> Result<MovePlan, String> {
    validate_folder_name(folder_name)?;
    if game.status != GameStatus::Ok {
        return Err("Игра не готова к переносу".into());
    }
    let root = target_root(letter)?;
    Ok(mover::make_plan(
        &game.install_dir,
        &root,
        folder_name,
        game.size_bytes,
        &manifests_dir(),
        Path::new(INSTALLED_LIST_PATH),
        backup_dir,
    ))
}

fn new_backup_dir() -> PathBuf {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    manifest_update::backup_root().join(secs.to_string())
}

fn free_bytes_on(root: &Path) -> u64 {
    scan::list_fixed_drives()
        .into_iter()
        .find(|d| root.to_string_lossy().starts_with(d.letter))
        .map(|d| d.free_bytes)
        .unwrap_or(0)
}

fn is_epic(p: &ProcInfo) -> bool {
    EPIC_PROCESSES.iter().any(|n| n.eq_ignore_ascii_case(&p.name))
        || p.path.as_deref().is_some_and(|x| EPIC_DIRS.iter().any(|d| is_inside(x, Path::new(d))))
}

fn running_epic() -> Vec<ProcInfo> {
    checks::running_processes().into_iter().filter(is_epic).collect()
}

fn check_not_running_now(game: &Game) -> Result<(), String> {
    let procs = checks::running_processes();
    if let Some(p) = procs.iter().find(|p| is_epic(p)) {
        return Err(CheckError::LauncherRunning(p.name.clone()).to_string());
    }
    checks::check_not_running(&procs, &game.exe, &game.install_dir).map_err(|e| e.to_string())
}

fn running_launcher() -> Vec<String> {
    let mut names: Vec<String> = running_epic().into_iter().map(|p| p.name).collect();
    names.sort();
    names.dedup();
    names
}

#[tauri::command]
pub async fn epic_running() -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(running_launcher)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn close_epic() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(|| {
        for _ in 0..50 {
            let procs = running_epic();
            if procs.is_empty() {
                return Ok(());
            }
            for p in procs {
                let _ = Command::new("taskkill")
                    .args(["/F", "/T", "/PID", &p.pid.to_string()])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output();
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        Err("Epic Games не закрылся. Закройте его вручную и повторите.".to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn list_games() -> Result<Vec<GameView>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let covers = catalog::tall_covers(Path::new(CATCACHE_PATH));
        Ok(scan::scan_games(&manifests_dir())
            .into_iter()
            .map(|g| GameView {
                status: status_str(&g.status),
                cover_url: covers.get(&g.catalog_item_id).cloned(),
                guid: g.guid,
                name: g.name,
                size_bytes: g.size_bytes,
                install_dir: g.install_dir.to_string_lossy().into_owned(),
                folder_name: g.folder_name,
            })
            .collect())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn list_drives() -> Result<Vec<DriveView>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        Ok(scan::list_fixed_drives()
            .into_iter()
            .map(|d| DriveView {
                letter: d.letter.to_string(),
                total_bytes: d.total_bytes,
                free_bytes: d.free_bytes,
            })
            .collect())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn plan_move(guid: String, letter: String, folder_name: String) -> Result<PlanView, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let game = find_game(&guid)?;
        let plan = build_plan(&game, &letter, &folder_name, &new_backup_dir())?;
        let free = free_bytes_on(&plan.target_root);
        let error = mover::preflight(&plan, free)
            .err()
            .map(|e: MoveError| e.to_string());
        Ok(PlanView {
            source_dir: plan.source.to_string_lossy().into_owned(),
            target_dir: plan.target.to_string_lossy().into_owned(),
            required_bytes: checks::required_free_bytes(plan.size_bytes),
            free_bytes: free,
            error,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn cancel_move() -> Result<(), String> {
    MOVE_CANCELLED.store(true, Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
pub async fn open_progress(
    app: AppHandle,
    guid: String,
    letter: String,
    folder_name: String,
) -> Result<(), String> {
    let url = format!(
        "progress.html?guid={}&letter={}&folder={}",
        encode_query(&guid),
        encode_query(&letter),
        encode_query(&folder_name)
    );
    if let Some(window) = app.get_webview_window("progress") {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
        return Ok(());
    }
    WebviewWindowBuilder::new(&app, "progress", WebviewUrl::App(url.into()))
        .title("epic-transfer")
        .inner_size(700.0, 420.0)
        .resizable(false)
        .build()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn start_move(
    app: AppHandle,
    guid: String,
    letter: String,
    folder_name: String,
) -> Result<ResultView, String> {
    MOVE_CANCELLED.store(false, Ordering::SeqCst);
    tauri::async_runtime::spawn_blocking(move || {
        let game = find_game(&guid)?;
        check_not_running_now(&game)?;
        let backup_dir = new_backup_dir();
        let plan = build_plan(&game, &letter, &folder_name, &backup_dir)?;
        let free = free_bytes_on(&plan.target_root);
        mover::preflight(&plan, free).map_err(|e| e.to_string())?;
        let outcome = mover::execute(
            &plan,
            &mut |copied| {
                let _ = app.emit("move-progress", copied);
            },
            &|| MOVE_CANCELLED.load(Ordering::SeqCst),
        )
        .map_err(|e| e.to_string())?;
        let _ = manifest_update::prune_backups(&manifest_update::backup_root(), KEEP_BACKUPS);
        Ok(ResultView {
            leftover_source: outcome.leftover_source.map(|p| p.to_string_lossy().into_owned()),
            backup_dir: backup_dir.to_string_lossy().into_owned(),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_maps_to_js_strings() {
        assert_eq!(status_str(&GameStatus::Ok), "ok");
        assert_eq!(status_str(&GameStatus::Incomplete), "incomplete");
        assert_eq!(status_str(&GameStatus::MissingFolder), "missingFolder");
    }

    #[test]
    fn epic_matches_by_name_or_launcher_dir_only() {
        let by_name = ProcInfo { pid: 1, name: "epicwebhelper.EXE".into(), path: None };
        let by_dir = ProcInfo {
            pid: 2,
            name: "helper.exe".into(),
            path: Some(PathBuf::from(r"C:\Program Files (x86)\Epic Games\Launcher\Engine\h.exe")),
        };
        let game = ProcInfo {
            pid: 3,
            name: "game.exe".into(),
            path: Some(PathBuf::from(r"C:\Program Files (x86)\Epic Games\Fortnite\g.exe")),
        };
        assert!(is_epic(&by_name));
        assert!(is_epic(&by_dir));
        assert!(!is_epic(&game));
    }

    #[test]
    fn folder_name_must_be_plain_name() {
        assert!(validate_folder_name("Brotato").is_ok());
        assert!(validate_folder_name("..\\evil").is_err());
        assert!(validate_folder_name("a/b").is_err());
        assert!(validate_folder_name("").is_err());
    }
}
