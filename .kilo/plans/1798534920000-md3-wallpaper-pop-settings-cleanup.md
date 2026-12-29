# MD3 Spring Pop Animation + Settings Sidebar Cleanup

## Goal
Implement two focused MD3 UI updates in `nalcove-crabshell` with 0 compiler warnings:
1. Spring pop animation on wallpaper thumbnail selection (`src/tabs/wallpaper.rs`)
2. Borderless settings sidebar + rows using M3 tonal surfaces (`src/tabs/settings.rs`)

## Files to modify
- `src/tabs/wallpaper.rs` — add pop animation + primary selection ring
- `src/tabs/settings.rs` — remove borders, style active sidebar as secondary_container pill

## API references (verified in codebase)
- `Style::scale(f32)` — `crabshell-ui/src/style.rs:872`
- `cx.animation(target, transition)` → `Animation<T>.value(): ReadSignal<T>` — `animation.rs:1743`
- `Transition::spring(Spring::new(stiffness, damping))` — `animation.rs`
- `expressive_spring(reduced_motion)` — `src/ui.rs:19` (380/0.8 bouncy; 5000/1.0 instant for reduced motion)
- `fade(cx, on)` — `src/theme.rs:142` (has 70ms delay; not ideal for crisp ring)
- `RADIUS_PILL = 999.0` — `src/theme.rs:95` (equivalent of `Shape::Full`; no `Shape` enum exists)
- `m3_drawer_pill` — `src/ui.rs:266` (reference: `secondary_container` + `on_secondary_container` + `RADIUS_PILL`)
- `surface_card` — `src/ui.rs:213` (reference: borderless tonal surface)

## Task 1 — Spring Pop Animation (`src/tabs/wallpaper.rs`)

**Current:** `tile()` renders each thumbnail as a `Button`. Active state = 1.5px `palette.accent` border + glow. Click selects; double-click/"Apply" applies via `apply_with_anim`.

**Changes:**
1. Add `pop_scale` animation signal per tile, keyed on selection:
   - Target: `1.0` when this entry is selected, `0.0` otherwise
   - Transition: `Transition::spring(expressive_spring(theme.get().reduced_motion))`
   - Reads `reduced_motion` reactively → instant snap when enabled
2. Compute `scale_factor = 1.0 + 0.08 * pop_scale.get()`. Spring's natural overshoot on 0→1 produces ~1.0 → ~1.08 → ~0.98 → 1.0 (~240ms settle).
3. Add selection ring using `theme.palette.primary` (not `accent`), opacity animated with `cx.animation(..., Transition::new(120).easing(Easing::OutCubic))` bound to selection (crisp, no 70ms delay).
4. Apply `.scale(scale_factor)` and `.border(ring_width_px, primary)` to the button style.
5. No manual timer: animation reactively follows `selected` signal; spring settles on its own (clock stops at rest = 0% idle CPU).
6. Replace existing accent-border active indicator with primary ring.

## Task 2 — Settings Sidebar & Rows (`src/tabs/settings.rs`)

**`category_pill` (sidebar items — General, Appearance, Displays, Modules, Keybinds/Behavior, About):**
- Remove `.border(1.0, ...)` entirely (borderless both states).
- Active: `.background(t.secondary_container())`, `.radius(RADIUS_PILL)`, `.color(t.on_secondary_container())` for icon + label text.
- Inactive: transparent background, `text_muted` text/icon (unchanged).

**`setting_row_in` (setting toggle cards):**
- Remove `.border(1.0, palette.border)`. Keep `surface_alt` tonal background, `RADIUS_MD` radius, padding. Matches `surface_card` pattern.

**`row_shell` (setting control rows for custom controls):**
- Remove `.border(1.0, palette.border)`. Keep `surface_alt` tonal background, `RADIUS_MD` radius, padding.

## Validation
1. `cargo fmt --check` — must pass
2. `cargo check` — 0 warnings
3. `cargo test` — all tests pass (existing settings tests must not break; border removal is visual only)
4. Commit changes (user executes separately)

## Risks / Considerations
- No `Shape::Full` enum exists — use `RADIUS_PILL` (999.0) for pill shapes.
- `pop_scale` reads `theme.get().reduced_motion` inside transition closure; animation re-reads on theme change.
- When selection changes wallpaper, previous tile's `pop_scale` target → 0, springs back to 1.0 scale; clock stops at rest.
- `fade()` has 70ms delay — use `cx.animation` with `Transition::new(120)` for the crisp ring instead.
- Existing tests in settings.rs assert catalog structure and config roundtrips, not visual borders — should be unaffected.
