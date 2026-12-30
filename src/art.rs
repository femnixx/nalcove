//! MPRIS artwork resolution with a small on-disk cache.
//!
//! `mpris:artUrl` can be a `file://` path, an `http(s)://` URL, or empty.
//! Only file paths can be handed to `Image` directly, so remote artwork is
//! downloaded once into the cache keyed by track identity and URL. A failed
//! download is retried on the next resolution; the UI keeps the previous
//! thumbnail when the track identity does not change.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crabshell::prelude::{Cx, Memo, Signal};

static CACHE: Mutex<Option<HashMap<String, PathBuf>>> = Mutex::new(None);
static HTTP_ATTEMPTS: Mutex<Option<HashMap<String, (u32, Instant)>>> = Mutex::new(None);

const HTTP_DELAYS: [u64; 3] = [150, 400, 1000];

fn cache_dir() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("nalcove/art")
}

fn fnv1a(s: &str) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in s.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn extension(url: &str) -> &'static str {
    let lower = url.to_ascii_lowercase();
    if lower.contains(".png") {
        "png"
    } else if lower.contains(".jpg") || lower.contains(".jpeg") {
        "jpg"
    } else if lower.contains(".webp") {
        "webp"
    } else {
        "img"
    }
}

/// Resolve an MPRIS art URL to a local image path.
///
/// `file://` URLs are returned as-is when the file exists. HTTP(S) URLs are
/// downloaded into the user cache; the key includes the track identity and
/// URL so a changed track never reuses the previous artwork.
pub fn resolve(url: &str, identity: &str) -> Option<PathBuf> {
    let url = url.trim();
    if url.is_empty() {
        return None;
    }
    if let Some(path) = url.strip_prefix("file://") {
        let path = PathBuf::from(path);
        return path.exists().then_some(path);
    }
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return None;
    }

    let key = format!(
        "{:016x}-{}",
        fnv1a(&format!("{identity}\u{1f}{url}")),
        extension(url)
    );
    if let Some(map) = CACHE.lock().ok().as_ref().and_then(|m| m.as_ref()) {
        if let Some(path) = map.get(&key) {
            if path.exists() {
                return Some(path.clone());
            }
        }
    }

    let dir = cache_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return None;
    }
    let path = dir.join(format!("{key}.{}", extension(url)));
    let now = Instant::now();
    if let Ok(mut guard) = HTTP_ATTEMPTS.lock() {
        let attempts = guard.get_or_insert_with(HashMap::new);
        if let Some(&(attempt, last)) = attempts.get(&key) {
            let wait = if attempt == 0 {
                Duration::ZERO
            } else {
                Duration::from_millis(
                    HTTP_DELAYS[(attempt as usize - 1).min(HTTP_DELAYS.len() - 1)],
                )
            };
            if now.duration_since(last) < wait {
                return None;
            }
        }
    }
    let ok = std::process::Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            "5",
            "-o",
            path.to_str().unwrap_or_default(),
            url,
        ])
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false);
    if ok {
        if let Ok(mut cache) = CACHE.lock() {
            cache
                .get_or_insert_with(HashMap::new)
                .insert(key.clone(), path.clone());
        }
        if let Ok(mut guard) = HTTP_ATTEMPTS.lock() {
            if let Some(attempts) = guard.as_mut() {
                attempts.remove(&key);
            }
        }
        Some(path)
    } else {
        let _ = std::fs::remove_file(&path);
        if let Ok(mut guard) = HTTP_ATTEMPTS.lock() {
            let attempts = guard.get_or_insert_with(HashMap::new);
            let attempt = attempts.get(&key).map_or(0, |(attempt, _)| *attempt);
            let entry = attempts.entry(key).or_insert((0, now));
            entry.0 = attempt + 1;
            entry.1 = now;
        }
        None
    }
}

/// A reactive thumbnail that keeps the previous image when the same track
/// reports an empty or missing art URL, and clears only when the track
/// identity (title + artists) changes.
pub fn track(cx: &Cx, url: Memo<String>, identity: Memo<String>) -> Signal<Option<PathBuf>> {
    let current = cx.signal(Option::<PathBuf>::None);
    let seen = cx.signal(String::new());
    let url_effect = url.clone();
    let identity_effect = identity.clone();
    let current_effect = current.clone();
    let seen_effect = seen.clone();
    cx.effect(move || {
        let url = url_effect.get();
        let identity = identity_effect.get();
        if identity != seen_effect.get() {
            seen_effect.set(identity.clone());
            current_effect.set(if url.trim().is_empty() {
                None
            } else {
                resolve(&url, &identity)
            });
        } else if let Some(path) = resolve(&url, &identity) {
            current_effect.set(Some(path));
        }
    });
    current
}

/// Re-resolve a thumbnail and update `current`, used by the home tab's retry
/// timer. The HTTP backoff in [`resolve`] spaces attempts at 150/400/1000ms.
pub fn refresh(current: &Signal<Option<PathBuf>>, url: &str, identity: &str) {
    if let Some(path) = resolve(url, identity) {
        current.set(Some(path));
    }
}
