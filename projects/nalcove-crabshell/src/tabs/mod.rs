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
pub mod notifs;
pub mod notes;
pub mod power;
pub mod shelf;
pub mod settings;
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
pub use notifs::notifs_tab;
pub use notes::notes_tab;
pub use power::power_tab;
pub use shelf::shelf_tab;
pub use settings::settings_tab;
pub use system::system_tab;
pub use timer::timer_tab;
pub use wallpaper::wallpaper_tab;
pub use weather::weather_tab;

/// Shared styling/helpers for the ported tabs.

use crabshell::prelude::*;
use crate::theme::*;

#[allow(dead_code)]
pub(crate) fn card(width: f32, height: f32, radius: f32) -> Column {
	Column::new()
		.style(
			Style::new()
				.width(width)
				.height(height)
				.background(CARD_BG)
				.border(1.0, CARD_BORDER)
				.radius(radius),
		)
		.padding(CARD_PADDING_COMPACT as u32, CARD_PADDING_COMPACT as u32)
}

/// A subtle 20x20 icon button for crowded card headers.
pub(crate) fn small_icon_button(
	glyph: &'static str,
	on_click: impl Fn() + 'static + Clone,
) -> Button {
	Button::new(Text::new(glyph.to_string()).style(
		Style::new().font(icon(10.0)).line_height(0.85).color(TEXT_MUTED),
	))
	.style(move || {
		Style::new()
			.width(20.0)
			.height(20.0)
			.radius(RADIUS_XS)
			.background(Color::hex("#1C1C22"))
			.border(1.0, Color::hex("#2E2E37"))
			.color(TEXT_MUTED)
	})
	.hover_style(
		Style::new()
			.background(Color::hex("#2A2A32"))
			.color(ACCENT),
	)
	.cursor(CursorShape::Pointer)
	.on_click(move |_| on_click())
}

/// A subtle icon button (26x26) with hover feedback.
#[allow(dead_code)]
pub(crate) fn icon_button(
	glyph: &'static str,
	on_click: impl Fn() + 'static + Clone,
) -> Button {
	Button::new(Text::new(glyph.to_string()).style(
		Style::new().font(icon(11.0)).line_height(0.85).color(TEXT_MUTED),
	))
	.style(move || {
		Style::new()
			.width(26.0)
			.height(26.0)
			.radius(RADIUS_SM)
			.background(Color::hex("#1C1C22"))
			.border(1.0, Color::hex("#2E2E37"))
			.color(TEXT_MUTED)
	})
	.hover_style(
		Style::new()
			.background(Color::hex("#2A2A32"))
			.color(ACCENT),
	)
	.cursor(CursorShape::Pointer)
	.on_click(move |_| on_click())
}

/// An inline dropdown panel: a titled list of device entries. `items` is
/// re-read when its signals change and picking an entry runs `on_pick`.
/// Rendered inline (like the shelf converter) so clicking the trigger
/// toggles it instead of only opening a popup.
pub(crate) fn dropdown_panel(
	title: &str,
	items: impl Fn() -> Vec<(String, String)> + Clone + 'static,
	accent: Color,
	width: f32,
	on_pick: impl Fn(String) + Clone + 'static,
) -> Column {
	let items = items;
	let on_pick = on_pick.clone();
	Column::new()
		.gap(2)
		.padding(SPACE_XS as u32, SPACE_XS as u32)
		.style(
			Style::new()
				.width(width)
				.background(Color::hex("#14141A"))
				.border(1.0, accent)
				.radius(RADIUS_SM),
		)
		.child(Text::new(title).style(Style::new().color(TEXT_MUTED).font(type_label_small())))
		.children_keyed(
			move || items(),
			|(name, _)| name.clone(),
			move |_cx, item| {
				let (name, desc) = item.get();
				let on_pick = on_pick.clone();
				Button::new(
					Row::new()
						.gap(8)
						.align(Align::Center)
						.child(
							Text::new(desc)
								.elide(Elide::End)
								.style(Style::new().color(TEXT).font(type_body_small()).width(width - 24.0)),
						),
				)
				.style(
					Style::new()
						.width(width - 8.0)
						.height(26.0)
						.padding(0, 4)
						.radius(RADIUS_XS)
						.background(Color::rgba(0, 0, 0, 0))
						.border(0.0, Color::rgba(0, 0, 0, 0)),
				)
				.cursor(CursorShape::Pointer)
				.on_click(move |_| on_pick(name.clone()))
			},
		)
}

/// A lavender slider bound to `signal` (0..100).
pub(crate) fn slider(signal: Signal<f32>, fill: Color) -> Slider {
	Slider::new(signal)
		.range(0.0, 100.0)
		.style(
			Style::new()
				.height(4.0)
				.radius(2.0)
				.background(TRACK),
		)
		.fill_style(
			Style::new()
				.height(4.0)
				.radius(2.0)
				.background(fill),
		)
		.handle_style(
			Style::new()
				.width(12.0)
				.height(12.0)
				.radius(RADIUS_XS)
				.background(Color::hex("#FFFFFF")),
		)
}

/// A slider with a fixed track width (the Slider has no grow prop).
pub(crate) fn slider_w(
	signal: Signal<f32>,
	fill: Color,
	width: f32,
) -> Slider {
	slider(signal, fill).style(
		Style::new()
			.width(width)
			.height(4.0)
			.radius(2.0)
			.background(TRACK),
	)
}

/// Applies `apply(v)` whenever `signal` changes, skipping the initial value.
pub(crate) fn watch_change(
	cx: &Cx,
	signal: Signal<f32>,
	apply: impl Fn(u32) + 'static,
) {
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

/// The notes file shared by the Notes tab and the Home preview.
pub(crate) fn notes_path() -> std::path::PathBuf {
	std::env::home_dir()
		.unwrap_or_default()
		.join(".config/nalcove/notes.json")
}
