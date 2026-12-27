# Design System Audit & Refactor Plan — nalcove-crabshell

Branch: `fix/layout-rehaul`. Working tree currently clean.

## Goal
Eliminate scattered magic numbers, hardcoded colors, and brittle fixed pixel widths by enforcing a unified Material Design 3 (4dp/8dp grid) + Concentric Radius design system, with container-relative flex (`grow(1.0)` + `min_width(0.0)`). Keep existing visual layouts and tab structures intact.

## Scope
- `src/theme.rs`, `src/ui.rs`, `src/main.rs`, `src/notch.rs`, `src/header.rs`, `src/pill.rs`, `src/peek.rs`, `src/dock.rs`, `src/osd.rs`
- All 18 modules in `src/tabs/*.rs` (apps, audio, bluetooth, calendar, clipboard, home, media, monitor, network, notes, notifs, power, settings, shelf, system, timer, wallpaper, weather)

## Phase 1 — Tokens & Typography (`src/theme.rs`)
1. Add spatial tokens: `SPACE_XXS=2.0`, `SPACE_XS=4.0`, `SPACE_SM=8.0`, `SPACE_MD=12.0`, `SPACE_LG=16.0`, `SPACE_XL=24.0`, `SPACE_XXL=32.0`; `TAB_MARGIN_X=24.0`, `TAB_MARGIN_TOP=6.0`, `TAB_MARGIN_BOTTOM=14.0`; `TAB_CONTENT_W = EXPANDED_W - TAB_MARGIN_X*2`; `TAB_CONTENT_H = EXPANDED_H - TAB_MARGIN_TOP - TAB_MARGIN_BOTTOM`.
2. Concentric shape scale: `RADIUS_XS=4.0`, `RADIUS_SM=8.0`, `RADIUS_MD=12.0`, `RADIUS_LG=16.0`, `RADIUS_XL=20.0`, `RADIUS_PILL=999.0`; `pub const fn concentric(outer, inset) -> f32`.
3. M3 type scale `Font` constructors: `type_display_large` (32 Bold), `type_headline_small` (20 Bold), `type_title_medium` (14 Bold), `type_title_small` (12 Bold), `type_body_medium` (12 Regular), `type_body_small` (11 Regular), `type_label_large` (12 Bold), `type_label_medium` (11 Bold), `type_label_small` (10 Bold). Icon constants `ICON_XS=10`, `ICON_SM=12`, `ICON_MD=14`, `ICON_LG=18`, `ICON_XL=24`.
4. Ensure `Theme` with `Theme::with_guards()` (WCAG >=4.5:1) is single source of truth for all colors: `notch_fill`, `notch_border`, `card_bg`, `card_lift`, `card_border`, `input_bg`, `input_border`, `chip_active_bg`, `chip_active_border`, `track`, `text`, `text_muted`, `text_dim`, `accent`, `accent_hover`, `accent_text`, `error`. Remove static `CARD_BG`/`ACCENT`/`TEXT` references.

## Phase 2 — Global Components (`src/ui.rs`)
1. `m3_tab_shell(theme, content)`: `EXPANDED_W` x `EXPANDED_H`, margins `TAB_MARGIN_*`, `.clip(true)` on `TAB_CONTENT_W` x `TAB_CONTENT_H`.
2. `m3_card(theme)`: `background(t.card_bg)`, `border(1.0, t.card_border)`, `radius(RADIUS_LG)`, `padding(SPACE_MD as u32, SPACE_LG as u32)`, `.clip(true)`.
3. `m3_well(theme)`: `background(t.card_lift)`, `border(1.0, t.card_border)`, `radius(concentric(RADIUS_LG, 4.0))` (=RADIUS_MD), `.clip(true)`.
4. `m3_slider(cx, theme, value, min, max, accent_override: Option<Color>, on_change)`: container-relative `grow(1.0)`, `min_width(60.0)`, `height(20.0)`; 6px rounded `t.track` bar `top(7.0)`; reactive accent fill `top(7.0)`; 14x14 circular thumb `top(3.0)`, `t.text` fill with 2px accent border; click-to-seek + pointer drag.
5. `m3_progress_bar(theme, ratio_fn, height, accent_override)`: capsule track `grow(1.0)`, `radius(RADIUS_PILL)`, `background(t.track)`; inner proportional fill `background(accent)`, `radius(RADIUS_PILL)`.
6. `m3_dropdown(cx, theme, is_open, label_fn, items_fn, on_select)`: `grow(1.0)` or explicit width, `height(30.0)`, `background(t.input_bg)`, `border(1.0, if open {t.accent} else {t.input_border})`, `radius(RADIUS_SM)`; trigger toggles `is_open` and chevron `\u{f078}`/`\u{f077}`; floating overlay card `t.card_lift`, `border(1.0, t.accent)`, `radius(RADIUS_SM)`, max height 140px `ScrollView`; auto-close on select/outside click.
7. `m3_switch(theme, signal, on_toggle)`: 40x22 pill `RADIUS_PILL`, reactive track + sliding thumb.
8. `m3_pill_button(...)`: `PILL_BTN_H=32.0`, `t.accent` + `t.accent_text`.
9. Semantic text helpers `m3_overline`, `m3_title`, `m3_row_title`, `m3_subtitle`, `m3_value`: M3 type scale, reactive `t.text`/`t.text_muted`/`t.accent`, `Elide::End`/`Elide::Middle`.

## Phase 3 — Migration
1. Grep all target files for `Color::hex`, raw `Font::new`, static `CARD_BG`/`ACCENT`/`TEXT`, ad-hoc sliders/progress bars/dropdowns/toggles. Replace with theme tokens and `src/ui.rs` components.
2. Convert brittle fixed widths to container-relative flex: replace `width(180.0)` progress bars / `width(153.0)` sliders with `.grow(1.0)` + `.min_width(0.0)` inside `Row`/`Column`. No `width(f32::MAX)`.
3. Keep each tab's overall column/row layout structure unchanged.

## Validation
- `cargo test`, `cargo build`, `cargo build --release` with zero warnings and zero test failures.
- Visual check consistent M3 styling across 18 tabs and shell surfaces.

## Risks
- Large mechanical migration; compile errors likely. Mitigate by phase order: tokens -> components -> per-file migration -> build.
- Dropdown overlay z-ordering must be verified in card contexts.
- Reactive theme guards must not regress contrast.

## Open questions
- Confirm `EXPANDED_W`/`EXPANDED_H` definitions location (likely `main.rs`/`notch.rs`).
- Confirm `PILL_BTN_H` not already defined elsewhere.