use serde::Deserialize;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Deserialize)]
pub struct Manifest {
    #[serde(rename = "AppName")]
    pub app_name: String,
    #[serde(rename = "MainGameAppName")]
    pub main_game_app_name: String,
    #[serde(rename = "DisplayName")]
    pub display_name: String,
    #[serde(rename = "InstallLocation")]
    pub install_location: String,
    #[serde(rename = "ManifestLocation")]
    pub manifest_location: String,
    #[serde(rename = "StagingLocation")]
    pub staging_location: String,
    #[serde(rename = "MandatoryAppFolderName")]
    pub mandatory_app_folder_name: String,
    #[serde(rename = "LaunchExecutable")]
    pub launch_executable: String,
    #[serde(rename = "InstallationGuid")]
    pub installation_guid: String,
    #[serde(rename = "CatalogItemId")]
    pub catalog_item_id: String,
    #[serde(rename = "CatalogNamespace")]
    pub catalog_namespace: String,
    #[serde(rename = "bIsIncompleteInstall")]
    pub bis_incomplete_install: bool,
    #[serde(rename = "InstallSize")]
    pub install_size: u64,
}

pub fn parse(json: &str) -> Result<Manifest, serde_json::Error> {
    serde_json::from_str(json)
}

pub fn normalize_path(raw: &str) -> PathBuf {
    raw.replace("\\\\", "\\").replace('/', "\\").into()
}

pub fn is_inside(path: &Path, folder: &Path) -> bool {
    let mut parts = path.components();
    folder.components().all(|f| {
        parts.next().is_some_and(|p| {
            p.as_os_str().to_string_lossy().eq_ignore_ascii_case(&f.as_os_str().to_string_lossy())
        })
    })
}

pub fn rewrite_prefix(path: &str, old: &Path, new: &Path) -> Option<String> {
    let p = normalize_path(path);
    if !is_inside(&p, old) {
        return None;
    }
    let rest = p.strip_prefix(old).ok()?;
    let mut out = new.to_path_buf();
    for c in rest.components() {
        if let Component::Normal(s) = c {
            out.push(s);
        }
    }
    Some(out.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const FIXTURE: &str = r#"{
  "FormatVersion": 0,
  "AppName": "Ginger",
  "MainGameAppName": "Ginger",
  "DisplayName": "Cyberpunk 2077",
  "InstallLocation": "D:\\epic games/Cyberpunk2077",
  "ManifestLocation": "D:\\epic games/Cyberpunk2077/.egstore",
  "StagingLocation": "D:\\epic games/Cyberpunk2077/.egstore/bps",
  "MandatoryAppFolderName": "Cyberpunk2077",
  "InstallSize": 71763387128,
  "bIsIncompleteInstall": false,
  "LaunchExecutable": "redprelauncher.exe",
  "InstallationGuid": "D58D5F8445B8F350D7FAD399497C0FD8",
  "CatalogItemId": "5beededaad9743df90e8f07d92df153f",
  "CatalogNamespace": "77f2b98e2cef40c8a7437518bf420e47"
}"#;

    #[test]
    fn parses_fixture() {
        let m = parse(FIXTURE).unwrap();
        assert_eq!(m.display_name, "Cyberpunk 2077");
        assert_eq!(m.app_name, m.main_game_app_name);
        assert!(!m.bis_incomplete_install);
    }

    #[test]
    fn normalizes_mixed_separators() {
        assert_eq!(
            normalize_path(r"D:\\epic games/Cyberpunk2077"),
            PathBuf::from(r"D:\epic games\Cyberpunk2077")
        );
    }

    #[test]
    fn rewrites_prefix_inside_folder() {
        let out = rewrite_prefix(
            r"D:\\epic games/Cyberpunk2077/.egstore/bps",
            Path::new(r"D:\epic games\Cyberpunk2077"),
            Path::new(r"E:\games\Cyberpunk2077"),
        );
        assert_eq!(out.as_deref(), Some(r"E:\games\Cyberpunk2077\.egstore\bps"));
    }

    #[test]
    fn rewrite_ignores_paths_outside_folder() {
        let out = rewrite_prefix(
            r"D:\epic games\Brotato",
            Path::new(r"D:\epic games\Cyberpunk2077"),
            Path::new(r"E:\games\Cyberpunk2077"),
        );
        assert_eq!(out, None);
    }

    #[test]
    fn is_inside_does_not_match_sibling_prefix() {
        assert!(!is_inside(
            Path::new(r"D:\epic games\Cyberpunk2077-old"),
            Path::new(r"D:\epic games\Cyberpunk2077")
        ));
    }
}
