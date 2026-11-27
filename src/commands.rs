use crate::catalog;
use crate::checks::{self, ProcInfo};
use crate::manifest_update;
use crate::mover::{self, MoveError, MovePlan};
use crate::scan::{self, Game, GameStatus};
use serde::Serialize;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

const MANIFESTS_DIR: &str = r"C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests";
const LAUNCHER_PROCESSES: [&str; 2] = ["EpicGamesLauncher.exe", "EpicWebHelper.exe"];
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

fn check_not_running_now(game: &Game) -> Result<(), String> {
    let procs: Vec<ProcInfo> = checks::running_processes();
    checks::check_not_running(&procs, &LAUNCHER_PROCESSES, &game.exe, &game.install_dir)
        .map_err(|e| e.to_string())
}

fn running_launcher() -> Vec<String> {
    let mut names: Vec<String> = checks::running_processes()
        .into_iter()
        .map(|p| p.name)
        .filter(|n| LAUNCHER_PROCESSES.iter().any(|l| l.eq_ignore_ascii_case(n)))
        .collect();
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
        for name in LAUNCHER_PROCESSES {
            Command::new("taskkill")
                .args(["/IM", name])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .map_err(|e| e.to_string())?;
        }
        for _ in 0..50 {
            if running_launcher().is_empty() {
                return Ok(());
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
pub async fn start_move(
    app: AppHandle,
    guid: String,
    letter: String,
    folder_name: String,
) -> Result<ResultView, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let game = find_game(&guid)?;
        check_not_running_now(&game)?;
        let backup_dir = new_backup_dir();
        let plan = build_plan(&game, &letter, &folder_name, &backup_dir)?;
        let free = free_bytes_on(&plan.target_root);
        mover::preflight(&plan, free).map_err(|e| e.to_string())?;
        let outcome = mover::execute(&plan, &mut |copied| {
            let _ = app.emit("move-progress", copied);
        })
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
    fn folder_name_must_be_plain_name() {
        assert!(validate_folder_name("Brotato").is_ok());
        assert!(validate_folder_name("..\\evil").is_err());
        assert!(validate_folder_name("a/b").is_err());
        assert!(validate_folder_name("").is_err());
    }
}
