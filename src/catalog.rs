use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

const TALL_IMAGE_TYPES: [&str; 2] = ["DieselGameBoxTall", "OfferImageTall"];

#[derive(Deserialize)]
struct CatalogItem {
    id: String,
    #[serde(default, rename = "keyImages")]
    key_images: Vec<KeyImage>,
}

#[derive(Deserialize)]
struct KeyImage {
    #[serde(rename = "type")]
    kind: String,
    url: String,
}

pub fn tall_covers(catcache: &Path) -> HashMap<String, String> {
    let Ok(raw) = std::fs::read_to_string(catcache) else {
        return HashMap::new();
    };
    let compact: String = raw.split_whitespace().collect();
    let Ok(bytes) = STANDARD.decode(compact) else {
        return HashMap::new();
    };
    let Ok(items) = serde_json::from_slice::<Vec<serde_json::Value>>(&bytes) else {
        return HashMap::new();
    };
    items
        .into_iter()
        .filter_map(|v| serde_json::from_value::<CatalogItem>(v).ok())
        .filter_map(|item| tall_url(&item.key_images).map(|url| (item.id, url)))
        .collect()
}

fn tall_url(images: &[KeyImage]) -> Option<String> {
    TALL_IMAGE_TYPES
        .iter()
        .find_map(|want| images.iter().find(|k| k.kind == *want))
        .map(|k| k.url.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_tall_image_per_catalog_item() {
        let json = r#"[
            {"id":"A","keyImages":[{"type":"Thumbnail","url":"https://x/t.png"},{"type":"DieselGameBoxTall","url":"https://x/a.jpg"}]},
            {"id":"B","keyImages":[{"type":"DieselGameBox","url":"https://x/b.jpg"}]},
            {"keyImages":[]}
        ]"#;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("catcache.bin");
        std::fs::write(&path, STANDARD.encode(json)).unwrap();

        let covers = tall_covers(&path);
        assert_eq!(covers.len(), 1);
        assert_eq!(covers["A"], "https://x/a.jpg");
    }

    #[test]
    fn missing_or_invalid_cache_gives_no_covers() {
        let dir = tempfile::tempdir().unwrap();
        assert!(tall_covers(&dir.path().join("none.bin")).is_empty());
        let bad = dir.path().join("bad.bin");
        std::fs::write(&bad, "not base64!!").unwrap();
        assert!(tall_covers(&bad).is_empty());
    }
}
