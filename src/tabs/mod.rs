//! Tab views for the expanded hub (state 2), ported from the QML tabs in
//! `NotchXHeader.qml` / `shell.qml` tab order. All eighteen tabs are
//! implemented; no session-lock or lockscreen APIs are used.

pub mod apps;
pub mod audio;
pub mod bluetooth;
pub mod calendar;
pub mod clipboard;
pub mod home;
pub mod media;
pub mod monitor;
pub mod network;
pub mod notes;
pub mod notifs;
pub mod power;
pub mod settings;
pub mod shelf;
pub mod system;
pub mod timer;
pub mod wallpaper;
pub mod weather;

pub use apps::apps_tab;
pub use audio::audio_tab;
pub use bluetooth::bluetooth_tab;
pub use calendar::calendar_tab;
pub use clipboard::clipboard_tab;
pub use home::home_tab;
pub use media::media_tab;
pub use monitor::monitor_tab;

pub use network::network_tab;
pub use notes::notes_tab;
pub use notifs::notifs_tab;
pub use power::power_tab;
pub use settings::{default_hub_tab, load_config, settings_tab, visible_hub_tabs};
pub use shelf::shelf_tab;
pub use system::system_tab;
pub use timer::timer_tab;
pub use wallpaper::{restore_wallpaper, wallpaper_tab};
pub use weather::weather_tab;

use crate::icons::Icon;
use crate::theme::*;
use crate::ui::m3_icon_fn;
/// Shared styling/helpers for the ported tabs.
use crabshell::prelude::*;

#[allow(dead_code)]
pub(crate) fn card(width: f32, height: f32, radius: f32, theme: Memo<Theme>) -> Column {
    Column::new()
        .style(
            Style::new()
                .width(width)
                .height(height)
                .background(theme.get().palette.surface_alt)
                .border(1.0, theme.get().palette.border)
                .radius(radius),
        )
        .padding(CARD_PADDING_COMPACT as u32, CARD_PADDING_COMPACT as u32)
}

/// A subtle 20x20 icon button for crowded card headers.
pub(crate) fn small_icon_button(
    icon: Icon,
    on_click: impl Fn() + 'static + Clone,
    theme: Memo<Theme>,
) -> Button {
    Button::new(m3_icon_fn(
        move || icon,
        move || false,
        move || theme.get().palette.text_muted,
        10.0,
    ))
    .style(move || {
        Style::new()
            .width(20.0)
            .height(20.0)
            .radius(RADIUS_XS)
            .background(theme.get().surface_container_highest())
            .border(0.0, Color::rgba(0, 0, 0, 0))
            .color(theme.get().palette.text_muted)
    })
    .hover_style(
        Style::new()
            .background(theme.get().palette.surface_alt)
            .color(theme.get().palette.accent),
    )
    .cursor(CursorShape::Pointer)
    .on_click(move |_| on_click())
}

/// A subtle icon button (26x26) with hover feedback.
#[allow(dead_code)]
pub(crate) fn icon_button(
    icon: Icon,
    on_click: impl Fn() + 'static + Clone,
    theme: Memo<Theme>,
) -> Button {
    Button::new(m3_icon_fn(
        move || icon,
        move || false,
        move || theme.get().palette.text_muted,
        11.0,
    ))
    .style(move || {
        Style::new()
            .width(26.0)
            .height(26.0)
            .radius(RADIUS_SM)
            .background(theme.get().surface_container_highest())
            .border(0.0, Color::rgba(0, 0, 0, 0))
            .color(theme.get().palette.text_muted)
    })
    .hover_style(
        Style::new()
            .background(theme.get().palette.surface_alt)
            .color(theme.get().palette.accent),
    )
    .cursor(CursorShape::Pointer)
    .on_click(move |_| on_click())
}

/// A popup-styled device selector. The popup is anchored to its opener and
/// does not participate in panel layout, so it never pushes the notch taller.
#[allow(dead_code)]
pub(crate) fn dropdown_popup(
    title: &str,
    items: Vec<(String, String)>,
    accent: Color,
    width: f32,
    on_pick: impl Fn(String) + Clone + 'static,
    theme: Memo<Theme>,
) -> PopupWindow {
    let mut list = Column::new()
        .padding(SPACE_SM as u32, SPACE_SM as u32)
        .gap(SPACE_XS as u32)
        .style(Style::new().width(width))
        .child(
            Text::new(title).style(
                Style::new()
                    .color(theme.get().palette.text_muted)
                    .font(type_label_small()),
            ),
        );
    for (name, desc) in items {
        let on_pick = on_pick.clone();
        list = list.child(
            Button::new(
                Text::new(desc).elide(Elide::End).style(
                    Style::new()
                        .color(theme.get().palette.text)
                        .font(type_body_small()),
                ),
            )
            .style(
                Style::new()
                    .width(width - 16.0)
                    .height(28.0)
                    .radius(RADIUS_SM)
                    .background(Color::rgba(0, 0, 0, 0))
                    .border(0.0, Color::rgba(0, 0, 0, 0)),
            )
            .cursor(CursorShape::Pointer)
            .on_click(move |cx| {
                on_pick(name.clone());
                cx.close_popup();
            }),
        );
    }
    PopupWindow::new()
        .style(
            Style::new()
                .background(theme.get().palette.surface_alt)
                .border(1.0, accent)
                .radius(RADIUS_MD),
        )
        .child(list)
}

/// Applies `apply(v)` whenever `signal` changes, skipping the initial value.
pub(crate) fn watch_change(cx: &Cx, signal: Signal<f32>, apply: impl Fn(u32) + 'static) {
    let last = std::cell::Cell::new(None::<u32>);
    cx.effect(move || {
        let v = signal.get().round().clamp(0.0, 100.0) as u32;
        let previous = last.get();
        last.set(Some(v));
        if previous.is_none() {
            return;
        }
        if previous != Some(v) {
            apply(v);
        }
    });
}

/// Spawns a one-off command (no shell unless `program` is "sh").
pub(crate) fn run(program: &str, args: &[&str]) {
    let _ = std::process::Command::new(program).args(args).spawn();
}

pub(crate) fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// Builds a screenshot capture that writes the OSD trigger after `grim`
/// has saved `output`, then copies the image to the clipboard.
pub(crate) fn screenshot_capture_command(filename: &str, dir: &str, output: &str) -> String {
    let json = serde_json::json!({
        "type": "screenshot_saved",
        "filename": filename,
        "dir": dir,
    })
    .to_string();
    let output_dir = std::path::Path::new(output)
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let trigger = crate::osd::osd_trigger_path();
    let trigger_parent = trigger
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    format!(
        "mkdir -p {} {} && grim -g \"$(slurp)\" {} && printf '%s' {} > {} && wl-copy < {}",
        shell_quote(&output_dir),
        shell_quote(&trigger_parent),
        shell_quote(output),
        shell_quote(&json),
        shell_quote(&trigger.display().to_string()),
        shell_quote(output)
    )
}

/// The notes file shared by the Notes tab and the Home preview.
pub(crate) fn notes_path() -> std::path::PathBuf {
    std::env::home_dir()
        .unwrap_or_default()
        .join(".config/nalcove/notes.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screenshot_command_writes_trigger_after_grim() {
        let cmd = screenshot_capture_command("Shot.png", "~/Pictures", "/home/u/Pictures/Shot.png");
        assert!(cmd.contains("grim -g"));
        assert!(cmd.contains("screenshot_saved"));
        assert!(cmd.contains("wl-copy"));
        let grim = cmd.find("grim -g").expect("grim capture");
        let trigger = cmd.find("printf").expect("trigger write");
        assert!(grim < trigger, "trigger must be written after grim saves");
    }
}
