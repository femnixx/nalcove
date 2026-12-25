# Shelf/Peek Card UI Plan

## Steps

1. `src/shelf_store.rs`: add `active_path: Signal<Option<String>>` support (or pass signals) and update `add_shelf_uris` to set active_path to newest dropped file.
2. `src/peek.rs` `tray_column`: remove header text when items present; framed 78x78 cards; drop on outer Column sets active_path.
3. `src/tabs/shelf.rs`: horizontal scrollable strip of 136x164 framed cards; active highlight; top-right remove badge; preview thumbnail/icon; filename + size.
4. Shared card visual helpers maybe in shelf_store or a new module.

## Validation
- cargo build
- manual visual check.
