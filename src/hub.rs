//! Shared expanded-hub body rendering for the notch.

use crate::globals::AppearanceGlobals;
use crate::shell::TabLayout;
use crate::tabs::{
    apps_tab, audio_tab, bluetooth_tab, calendar_tab, clipboard_tab, home_tab, media_tab,
    monitor_tab, network_tab, notes_tab, notifs_tab, power_tab, settings_tab, shelf_tab,
    system_tab, timer_tab, wallpaper_tab, weather_tab,
};
use crate::theme::Theme;
use crate::ui::m3_tab_shell;
use crabshell::prelude::*;
use crabshell_reactive::Memo;

#[allow(dead_code)]
pub fn tab_body(
    cx: &Cx,
    tab: &str,
    globals: AppearanceGlobals,
    theme: Memo<Theme>,
    tab_layout: TabLayout,
    ocr_texts: crabshell_reactive::Signal<std::collections::HashMap<u64, String>>,
    on_select: impl Fn(&str) + 'static + Clone,
) -> Column {
    let content = match tab {
        "Home" => home_tab(cx, globals, theme, tab_layout, on_select),
        "Media" => Column::new().child(media_tab(cx, theme, tab_layout)),
        "Shelf" => Column::new().child(shelf_tab(cx, theme, tab_layout)),
        "Monitor" => Column::new().child(monitor_tab(cx, theme, tab_layout)),
        "Notes" => Column::new().child(notes_tab(cx, theme, tab_layout)),
        "Calendar" => Column::new().child(calendar_tab(cx, theme, tab_layout)),
        "Audio" => Column::new().child(audio_tab(cx, theme, tab_layout)),
        "Timer" => Column::new().child(timer_tab(cx, theme, tab_layout)),
        "Apps" => Column::new().child(apps_tab(cx, theme, tab_layout)),
        "Wallpaper" => Column::new().child(wallpaper_tab(cx, theme, tab_layout)),
        "System" => Column::new().child(system_tab(cx, theme, tab_layout)),
        "Clipboard" => Column::new().child(clipboard_tab(cx, ocr_texts, theme, tab_layout)),
        "Bluetooth" => Column::new().child(bluetooth_tab(cx, theme, tab_layout)),
        "Network" => Column::new().child(network_tab(cx, theme, tab_layout)),
        "Power" => Column::new().child(power_tab(cx, globals.signals.locked, theme, tab_layout)),
        "Notifs" => Column::new().child(notifs_tab(cx, theme, tab_layout)),
        "Weather" => Column::new().child(weather_tab(cx, theme, tab_layout)),
        "Settings" => Column::new().child(settings_tab(cx, globals, tab_layout)),
        _ => Column::new(),
    };

    // Clip the whole tab to the hub body budget so a widget that asks for a
    // wider/taller layout can never spill past the notch edges.
    m3_tab_shell(content, tab_layout.content_width, tab_layout.content_height)
}
