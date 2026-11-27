use crate::checks::{self, CheckError};
use crate::manifest_update::{self, ManifestError};
use crate::transfer::{self, TransferError, VerifyOutcome};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MoveError {
    #[error(transparent)]
    Check(#[from] CheckError),
    #[error(transparent)]
    Transfer(#[from] TransferError),
    #[error(transparent)]
    Manifest(#[from] ManifestError),
    #[error("ошибка ввода-вывода: {0}")]
    Io(#[from] std::io::Error),
    #[error("откат манифестов не удался, резервная копия: {}", .0.display())]
    RollbackFailed(PathBuf),
}

#[derive(Debug, Clone)]
pub struct MovePlan {
    pub source: PathBuf,
    pub target_root: PathBuf,
    pub target: PathBuf,
    pub staging: PathBuf,
    pub manifests_dir: PathBuf,
    pub installed_list: PathBuf,
    pub backup_dir: PathBuf,
    pub size_bytes: u64,
}

#[derive(Debug)]
pub struct MoveOutcome {
    pub leftover_source: Option<PathBuf>,
    pub verify_skipped: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum Progress {
    Copy(u64),
    Verify(u64),
}

pub fn make_plan(
    source: &Path,
    target_root: &Path,
    folder_name: &str,
    size_bytes: u64,
    manifests_dir: &Path,
    installed_list: &Path,
    backup_dir: &Path,
) -> MovePlan {
    MovePlan {
        source: source.to_path_buf(),
        target_root: target_root.to_path_buf(),
        target: target_root.join("epic games").join(folder_name),
        staging: transfer::staging_dir(target_root, folder_name),
        manifests_dir: manifests_dir.to_path_buf(),
        installed_list: installed_list.to_path_buf(),
        backup_dir: backup_dir.to_path_buf(),
        size_bytes,
    }
}

pub fn preflight(plan: &MovePlan, free_bytes: u64) -> Result<(), MoveError> {
    checks::check_paths(&plan.source, &plan.target)?;
    checks::check_space(free_bytes, plan.size_bytes)?;
    checks::check_writable(&plan.target_root)?;
    Ok(())
}

pub fn execute(
    plan: &MovePlan,
    progress: &mut dyn FnMut(Progress),
    cancelled: &dyn Fn() -> bool,
    skip_verify: &dyn Fn() -> bool,
) -> Result<MoveOutcome, MoveError> {
    let records = match transfer::copy_tree(&plan.source, &plan.staging, &mut |n| progress(Progress::Copy(n)), cancelled) {
        Ok(r) => r,
        Err(TransferError::Cancelled) => return Err(TransferError::Cancelled.into()),
        Err(e) => {
            remove_staging(plan);
            return Err(e.into());
        }
    };
    if cancelled() {
        return Err(TransferError::Cancelled.into());
    }
    let verify = match transfer::verify_tree(
        &plan.staging,
        &records,
        &mut |n| progress(Progress::Verify(n)),
        cancelled,
        skip_verify,
    ) {
        Ok(v) => v,
        Err(TransferError::Cancelled) => return Err(TransferError::Cancelled.into()),
        Err(e) => {
            remove_staging(plan);
            return Err(e.into());
        }
    };
    if let Err(e) = fs::rename(&plan.staging, &plan.target) {
        remove_staging(plan);
        return Err(e.into());
    }
    transfer::clear_journal(&plan.staging);
    if let Err(e) = switch_manifests(plan) {
        let _ = fs::remove_dir_all(&plan.target);
        return Err(e);
    }
    let verify_skipped = verify == VerifyOutcome::Skipped;
    let leftover_source = if verify_skipped {
        Some(plan.source.clone())
    } else {
        fs::remove_dir_all(&plan.source).err().map(|_| plan.source.clone())
    };
    Ok(MoveOutcome { leftover_source, verify_skipped })
}

fn switch_manifests(plan: &MovePlan) -> Result<(), MoveError> {
    let affected = manifest_update::find_affected(&plan.manifests_dir, &plan.source)?;
    let mut files = affected.clone();
    files.push(plan.installed_list.clone());
    let backups = manifest_update::backup_files(&files, &plan.backup_dir)?;
    for (i, f) in affected.iter().enumerate() {
        if let Err(e) = manifest_update::rewrite_file(f, &plan.source, &plan.target) {
            return rollback(&backups[..i], e.into(), plan);
        }
    }
    if let Err(e) = manifest_update::rewrite_installed(&plan.installed_list, &plan.source, &plan.target) {
        return rollback(&backups[..affected.len()], e.into(), plan);
    }
    Ok(())
}

fn rollback(backups: &[manifest_update::Backup], cause: MoveError, plan: &MovePlan) -> Result<(), MoveError> {
    match manifest_update::restore(backups) {
        Ok(()) => Err(cause),
        Err(_) => Err(MoveError::RollbackFailed(plan.backup_dir.clone())),
    }
}

pub fn remove_staging(plan: &MovePlan) {
    let _ = fs::remove_dir_all(&plan.staging);
    transfer::clear_journal(&plan.staging);
    if let Some(parent) = plan.staging.parent() {
        let _ = fs::remove_dir(parent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifests::normalize_path;

    fn item(install: &str, app: &str) -> String {
        serde_json::json!({
            "AppName": app,
            "MainGameAppName": "Game",
            "DisplayName": app,
            "InstallLocation": install,
            "ManifestLocation": format!("{install}\\.egstore"),
            "StagingLocation": format!("{install}\\.egstore\\bps"),
            "LaunchExecutable": "g.exe",
            "InstallationGuid": app,
            "bIsIncompleteInstall": false
        })
        .to_string()
    }

    struct Fixture {
        root: tempfile::TempDir,
    }

    impl Fixture {
        fn new() -> Self {
            let root = tempfile::tempdir().unwrap();
            let src = root.path().join("src").join("Game");
            fs::create_dir_all(src.join(".egstore").join("bps")).unwrap();
            fs::write(src.join("game.exe"), vec![1u8; 4096]).unwrap();
            fs::write(src.join(".egstore").join("bps").join("meta.bin"), b"meta").unwrap();
            let m = root.path().join("Manifests");
            fs::create_dir_all(&m).unwrap();
            fs::write(m.join("1.item"), item(&src.to_string_lossy().replace('\\', "\\\\"), "Game")).unwrap();
            fs::create_dir_all(root.path().join("dst")).unwrap();
            fs::write(
                root.path().join("LauncherInstalled.dat"),
                format!(r#"{{"InstallationList":[{{"InstallLocation":"{}","AppName":"Game"}}]}}"#, src.to_string_lossy().replace('\\', "\\\\")),
            )
            .unwrap();
            Fixture { root }
        }

        fn plan(&self) -> MovePlan {
            let src = self.root.path().join("src").join("Game");
            make_plan(
                &src,
                &self.root.path().join("dst"),
                "Game",
                4096 + 4,
                &self.root.path().join("Manifests"),
                &self.root.path().join("LauncherInstalled.dat"),
                &self.root.path().join("bk"),
            )
        }
    }

    #[test]
    fn full_move_copies_updates_manifest_and_removes_source() {
        let f = Fixture::new();
        let plan = f.plan();
        let outcome = execute(&plan, &mut |_| {}, &|| false, &|| false).unwrap();

        assert!(outcome.leftover_source.is_none());
        assert!(!plan.source.exists());
        assert!(!plan.staging.exists());
        assert!(!transfer::journal_path(&plan.staging).exists());
        assert_eq!(fs::read(plan.target.join("game.exe")).unwrap().len(), 4096);
        assert_eq!(
            fs::read(plan.target.join(".egstore").join("bps").join("meta.bin")).unwrap(),
            b"meta"
        );

        let v: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(f.root.path().join("Manifests").join("1.item")).unwrap(),
        )
        .unwrap();
        assert_eq!(normalize_path(v["InstallLocation"].as_str().unwrap()), plan.target);

        let installed: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(f.root.path().join("LauncherInstalled.dat")).unwrap(),
        )
        .unwrap();
        let loc = installed["InstallationList"][0]["InstallLocation"].as_str().unwrap();
        assert_eq!(normalize_path(loc), plan.target);
    }

    #[test]
    fn installed_list_failure_restores_manifests_too() {
        let f = Fixture::new();
        let plan = f.plan();
        let m = f.root.path().join("Manifests");
        let original_1 = fs::read_to_string(m.join("1.item")).unwrap();
        fs::create_dir_all(f.root.path().join("LauncherInstalled.dat.tmp")).unwrap();

        let err = execute(&plan, &mut |_| {}, &|| false, &|| false).unwrap_err();
        assert!(matches!(err, MoveError::Manifest(_)));
        assert_eq!(fs::read_to_string(m.join("1.item")).unwrap(), original_1);
        assert!(plan.source.join("game.exe").exists());
    }

    #[test]
    fn manifest_failure_restores_manifests_and_keeps_source() {
        let f = Fixture::new();
        let plan = f.plan();
        let m = f.root.path().join("Manifests");
        let original_1 = fs::read_to_string(m.join("1.item")).unwrap();
        fs::write(
            m.join("2.item"),
            item(&plan.source.to_string_lossy().replace('\\', "\\\\"), "Dlc"),
        )
        .unwrap();
        fs::create_dir_all(m.join("2.item.tmp")).unwrap();

        let err = execute(&plan, &mut |_| {}, &|| false, &|| false).unwrap_err();
        assert!(matches!(err, MoveError::Manifest(_)));
        assert_eq!(fs::read_to_string(m.join("1.item")).unwrap(), original_1);
        assert!(plan.source.join("game.exe").exists());
        assert!(!plan.target.exists());
        assert!(!plan.staging.exists());
    }

    #[test]
    fn preflight_rejects_existing_target() {
        let f = Fixture::new();
        let plan = f.plan();
        fs::create_dir_all(&plan.target).unwrap();
        let err = preflight(&plan, u64::MAX / 2).unwrap_err();
        assert!(matches!(err, MoveError::Check(CheckError::TargetExists(_))));
    }
}
