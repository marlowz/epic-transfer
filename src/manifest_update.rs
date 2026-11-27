use crate::manifests::{is_inside, normalize_path, rewrite_prefix};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

const LOCATION_KEYS: [&str; 3] = ["InstallLocation", "ManifestLocation", "StagingLocation"];

#[derive(Debug, Error)]
pub enum ManifestError {
    #[error("ошибка ввода-вывода: {0}")]
    Io(#[from] std::io::Error),
    #[error("ошибка JSON: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backup {
    pub original: PathBuf,
    pub copy: PathBuf,
}

pub fn backup_root() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default();
    base.join("epic-transfer").join("backups")
}

pub fn find_affected(manifests_dir: &Path, old_dir: &Path) -> Result<Vec<PathBuf>, ManifestError> {
    let mut out = Vec::new();
    for entry in fs::read_dir(manifests_dir)?.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("item") {
            continue;
        }
        let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path)?)?;
        let Some(loc) = v["InstallLocation"].as_str() else { continue };
        if is_inside(&normalize_path(loc), old_dir) {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

pub fn backup_files(files: &[PathBuf], backup_dir: &Path) -> Result<Vec<Backup>, ManifestError> {
    fs::create_dir_all(backup_dir)?;
    let mut out = Vec::with_capacity(files.len());
    for f in files {
        let name = f
            .file_name()
            .ok_or_else(|| std::io::Error::other("manifest without file name"))?;
        let copy = backup_dir.join(name);
        fs::copy(f, &copy)?;
        out.push(Backup { original: f.clone(), copy });
    }
    Ok(out)
}

pub fn rewrite_file(path: &Path, old_dir: &Path, new_dir: &Path) -> Result<(), ManifestError> {
    let mut v: serde_json::Value = serde_json::from_str(&fs::read_to_string(path)?)?;
    for key in LOCATION_KEYS {
        if let Some(old_val) = v[key].as_str() {
            if let Some(new_val) = rewrite_prefix(old_val, old_dir, new_dir) {
                v[key] = serde_json::Value::String(new_val);
            }
        }
    }
    write_json_atomic(path, &v)
}

pub fn rewrite_installed(path: &Path, old_dir: &Path, new_dir: &Path) -> Result<(), ManifestError> {
    let mut v: serde_json::Value = serde_json::from_str(&fs::read_to_string(path)?)?;
    if let Some(list) = v["InstallationList"].as_array_mut() {
        for entry in list {
            if let Some(old_val) = entry["InstallLocation"].as_str() {
                if let Some(new_val) = rewrite_prefix(old_val, old_dir, new_dir) {
                    entry["InstallLocation"] = serde_json::Value::String(new_val);
                }
            }
        }
    }
    write_json_atomic(path, &v)
}

fn write_json_atomic(path: &Path, v: &serde_json::Value) -> Result<(), ManifestError> {
    let tmp = path.with_file_name(format!(
        "{}.tmp",
        path.file_name().unwrap_or_default().to_string_lossy()
    ));
    fs::write(&tmp, serde_json::to_string(v)?)?;
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e.into());
    }
    Ok(())
}

pub fn prune_backups(root: &Path, keep: usize) -> std::io::Result<()> {
    let mut sets: Vec<(u64, PathBuf)> = fs::read_dir(root)?
        .flatten()
        .filter_map(|e| {
            let stamp = e.file_name().to_str()?.parse::<u64>().ok()?;
            Some((stamp, e.path()))
        })
        .collect();
    sets.sort();
    let excess = sets.len().saturating_sub(keep);
    for (_, path) in sets.into_iter().take(excess) {
        fs::remove_dir_all(path)?;
    }
    Ok(())
}

pub fn restore(backups: &[Backup]) -> Result<(), ManifestError> {
    for b in backups {
        let tmp = b.original.with_file_name(format!(
            "{}.tmp",
            b.original.file_name().unwrap_or_default().to_string_lossy()
        ));
        fs::copy(&b.copy, &tmp)?;
        fs::rename(&tmp, &b.original)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item_json(app: &str, install: &str) -> String {
        serde_json::json!({
            "AppName": app,
            "MainGameAppName": "Main",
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

    #[test]
    fn finds_main_and_dlc_inside_old_dir_only() {
        let root = tempfile::tempdir().unwrap();
        let m = root.path().join("Manifests");
        fs::create_dir_all(m.join("Pending")).unwrap();
        fs::write(m.join("1.item"), item_json("Main", r"D:\\epic games\\Game")).unwrap();
        fs::write(m.join("2.item"), item_json("Dlc", r"D:\\epic games/Game")).unwrap();
        fs::write(m.join("3.item"), item_json("Other", r"D:\\epic games\\Other")).unwrap();
        fs::write(m.join("Pending").join("4.item"), item_json("Main", r"D:\\epic games\\Game")).unwrap();

        let found = find_affected(&m, Path::new(r"D:\epic games\Game")).unwrap();
        assert_eq!(found.len(), 2);
        assert!(found.iter().all(|p| p.parent() == Some(m.as_path())));
    }

    #[test]
    fn rewrite_updates_three_location_fields_and_keeps_others() {
        let root = tempfile::tempdir().unwrap();
        let f = root.path().join("1.item");
        fs::write(&f, item_json("Main", r"D:\\epic games\\Game")).unwrap();

        rewrite_file(&f, Path::new(r"D:\epic games\Game"), Path::new(r"E:\games\Game")).unwrap();

        let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["InstallLocation"], r"E:\games\Game");
        assert_eq!(v["ManifestLocation"], r"E:\games\Game\.egstore");
        assert_eq!(v["StagingLocation"], r"E:\games\Game\.egstore\bps");
        assert_eq!(v["DisplayName"], "Main");
        assert!(!root.path().join("1.item.tmp").exists());
    }

    #[test]
    fn rewrite_installed_moves_only_matching_entries() {
        let root = tempfile::tempdir().unwrap();
        let f = root.path().join("LauncherInstalled.dat");
        fs::write(
            &f,
            r#"{"InstallationList":[{"InstallLocation":"D:\\epic games/Game","AppName":"Game"},{"InstallLocation":"D:\\epic games\\Other","AppName":"Other"}]}"#,
        )
        .unwrap();

        rewrite_installed(&f, Path::new(r"D:\epic games\Game"), Path::new(r"E:\g\Game")).unwrap();

        let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(&f).unwrap()).unwrap();
        let list = v["InstallationList"].as_array().unwrap();
        assert_eq!(list[0]["InstallLocation"], r"E:\g\Game");
        assert_eq!(list[0]["AppName"], "Game");
        assert_eq!(list[1]["InstallLocation"], r"D:\epic games\Other");
    }

    #[test]
    fn prune_keeps_newest_backup_sets() {
        let root = tempfile::tempdir().unwrap();
        for stamp in 1..=7 {
            fs::create_dir_all(root.path().join(stamp.to_string())).unwrap();
        }
        prune_backups(root.path(), 5).unwrap();
        let mut left: Vec<String> = fs::read_dir(root.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        assert_eq!(left, ["3", "4", "5", "6", "7"]);
    }

    #[test]
    fn backup_then_restore_brings_back_original_bytes() {
        let root = tempfile::tempdir().unwrap();
        let f = root.path().join("1.item");
        let original = item_json("Main", r"D:\\epic games\\Game");
        fs::write(&f, &original).unwrap();

        let backup_dir = root.path().join("bk");
        let backups = backup_files(std::slice::from_ref(&f), &backup_dir).unwrap();
        rewrite_file(&f, Path::new(r"D:\epic games\Game"), Path::new(r"E:\g")).unwrap();
        assert_ne!(fs::read_to_string(&f).unwrap(), original);

        restore(&backups).unwrap();
        assert_eq!(fs::read_to_string(&f).unwrap(), original);
    }
}
