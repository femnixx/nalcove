//! Shared, reference-only shelf model. Staged items are pure file-path
//! references persisted to a lightweight JSON manifest at
//! `~/.local/share/nalcove-shelf.json`. Both the Tray peek and the Shelf tab
//! read from / write to this single source of truth, so items stay in sync
//! without ever copying or deleting real files on disk.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Percent-decode a URI component (e.g. `%20` -> space). Invalid sequences
/// are left as-is.
fn percent_decode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hi = bytes[i + 1];
            let lo = bytes[i + 2];
            if let (Some(h), Some(l)) = (hex_byte(hi), hex_byte(lo)) {
                out.push((h << 4 | l) as char);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

fn hex_byte(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct ShelfItem {
    pub name: String,
    pub path: String,
    pub is_zip: bool,
    pub is_image: bool,
    pub size: String,
}

fn manifest_path() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    format!("{home}/.local/share/nalcove-shelf.json")
}

pub fn fmt_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

pub fn is_image_path(path: &str) -> bool {
    ["png", "jpg", "jpeg", "webp", "gif"]
        .iter()
        .any(|ext| path.to_lowercase().ends_with(&format!(".{ext}")))
}

pub fn load_shelf_items() -> Vec<ShelfItem> {
    let Ok(data) = std::fs::read_to_string(manifest_path()) else {
        return Vec::new();
    };
    let mut items: Vec<ShelfItem> = serde_json::from_str(&data).unwrap_or_default();
    // Automatically drop stale references if the user deleted the original file externally
    items.retain(|item| Path::new(&item.path).exists());
    items
}

fn save_shelf_items(items: &[ShelfItem]) {
    let path = manifest_path();
    if let Some(parent) = Path::new(&path).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(items) {
        let _ = std::fs::write(path, json);
    }
}

pub fn add_shelf_uris(uris: Vec<String>) -> Vec<ShelfItem> {
    let mut list = load_shelf_items();
    for raw in uris {
        // Wayland file managers may send newline-separated URIs.
        for line in raw.split(|c| c == '\n' || c == '\r') {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let decoded = percent_decode(line.strip_prefix("file://").unwrap_or(line));
            let path = decoded.trim();
            if path.is_empty() || list.iter().any(|item| item.path == path) {
                continue;
            }
            if !Path::new(path).exists() {
                continue;
            }
            let name = Path::new(path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if name.is_empty() || name.starts_with('.') {
                continue;
            }
            if let Ok(metadata) = std::fs::metadata(path) {
                let is_zip = name.to_lowercase().ends_with(".zip");
                let is_image = is_image_path(path);
                let size = fmt_bytes(metadata.len());
                list.push(ShelfItem {
                    name,
                    path: path.to_string(),
                    is_zip,
                    is_image,
                    size,
                });
            }
        }
    }
    save_shelf_items(&list);
    list
}

pub fn remove_shelf_path(target_path: &str) -> Vec<ShelfItem> {
    let mut list = load_shelf_items();
    list.retain(|item| item.path != target_path);
    save_shelf_items(&list);
    list
}

pub fn clear_shelf() -> Vec<ShelfItem> {
    save_shelf_items(&[]);
    Vec::new()
}
