//! Regression guard: UI source must use the theme palette rather than legacy
//! globals or opaque hardcoded colors. `theme.rs` is excluded because it
//! defines the palette and its helpers.

use std::path::{Path, PathBuf};

const LEGACY_GLOBALS: &[&str] = &[
    "TEXT_MUTED",
    "TEXT_DIM",
    "SURFACE_LITE",
    "CARD_BORDER",
    "INPUT_BG",
    "OBSIDIAN",
    "CARD_BG",
    "CHIP_ACTIVE_BG",
    "CHIP_ACTIVE_BORDER",
    "INPUT_BORDER",
    "CARD_ELEVATED",
    "BUTTON_BG",
    "BUTTON_BORDER",
    "TEXT_SECONDARY",
    "RIM_LIGHT",
    "ACCENT_HOVER",
    "ACCENT_DEEP",
    "SURFACE_ELEVATED",
    "NOTCH_FILL",
    "NOTCH_BORDER",
];

fn contains_word(hay: &str, needle: &str) -> bool {
    let bytes = hay.as_bytes();
    let n = needle.as_bytes();
    let mut i = 0;
    while i + n.len() <= bytes.len() {
        if &bytes[i..i + n.len()] == n {
            let left_ok = i == 0 || (!bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_');
            let r = i + n.len();
            let right_ok =
                r == bytes.len() || (!bytes[r].is_ascii_alphanumeric() && bytes[r] != b'_');
            if left_ok && right_ok {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn is_numeric_args(inner: &str) -> bool {
    !inner.is_empty()
        && inner
            .chars()
            .all(|c| c.is_ascii_digit() || c == ',' || c == ' ' || c == '.')
}

fn check_file(path: &Path, problems: &mut Vec<String>) {
    let s = std::fs::read_to_string(path).unwrap_or_default();
    for name in LEGACY_GLOBALS {
        if contains_word(&s, name) {
            problems.push(format!(
                "{}: legacy global `{name}` referenced",
                path.display()
            ));
        }
    }
    // Color::hex with opaque (or non-transparent alpha) literals.
    let mut rest = s.as_str();
    while let Some(idx) = rest.find("Color::hex(\"") {
        let after = &rest[idx + "Color::hex(\"".len()..];
        let lit = after.split('"').next().unwrap_or("");
        let h = lit.trim_start_matches('#');
        let opaque = match h.len() {
            6 => true,
            8 => &h[6..8] != "00",
            _ => false,
        };
        if opaque {
            problems.push(format!(
                "{}: hardcoded opaque Color::hex({lit})",
                path.display()
            ));
        }
        rest = after;
    }
    // Color::rgb with numeric literals (palette math lives in theme.rs).
    let mut rest = s.as_str();
    while let Some(idx) = rest.find("Color::rgb(") {
        let after = &rest[idx + "Color::rgb(".len()..];
        if let Some(end) = after.find(')') {
            let inner = &after[..end];
            if is_numeric_args(inner) {
                problems.push(format!("{}: hardcoded Color::rgb({inner})", path.display()));
            }
        }
        rest = after;
    }
}

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                collect_rs(&p, out);
            } else if p.extension().map(|x| x == "rs").unwrap_or(false) {
                out.push(p);
            }
        }
    }
}

#[test]
fn ui_uses_theme_tokens_not_legacy_globals_or_hardcoded_colors() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_rs(&src, &mut files);
    let mut problems = Vec::new();
    for f in &files {
        if f.file_name().and_then(|x| x.to_str()) == Some("theme.rs") {
            continue;
        }
        check_file(&f, &mut problems);
    }
    assert!(
        problems.is_empty(),
        "theme/color debt found:\n{}",
        problems.join("\n")
    );
}
