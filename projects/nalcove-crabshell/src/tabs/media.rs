//! Tab 2 — Media. Live MPRIS player: track title/artist when something
//! plays, otherwise the placeholder. Play/pause, previous, next.

use crabshell::prelude::*;
use crate::theme::*;

pub fn media_tab(cx: &Cx) -> Stack {
	let mpris = cx.mpris();
	let players = mpris.players();
	let active_player = cx.memo(move || {
		players.with(|list| {
			list.iter()
				.find(|p| p.status == PlaybackStatus::Playing)
				.or_else(|| list.first())
				.cloned()
		})
	});
	let has_player = cx.memo(move || active_player.with(|p| p.is_some()));
	let playing = cx.memo(move || {
		active_player.with(|p| p.as_ref().map_or(false, |p| p.status == PlaybackStatus::Playing))
	});
	let title = cx.memo(move || {
		active_player.with(|p| p.as_ref().map_or_else(|| "Nothing Playing".into(), |p| p.title.clone()))
	});
	let artist = cx.memo(move || {
		active_player.with(|p| {
			p.as_ref()
				.map_or_else(|| "No player".into(), |p| {
					if p.artists.is_empty() { "Unknown Artist".into() } else { p.artists.join(", ") }
				})
		})
	});

	let play_pause = {
		let mpris = mpris.clone();
		move |_cx: &Cx| {
			active_player.with(|p| {
				if let Some(p) = p.as_ref() {
					mpris.play_pause(&p.id);
				}
			});
		}
	};
	let previous = {
		let mpris = mpris.clone();
		move |_cx: &Cx| {
			active_player.with(|p| {
				if let Some(p) = p.as_ref() { mpris.previous(&p.id); }
			})
		}
	};
	let next = {
		let mpris = mpris.clone();
		move |_cx: &Cx| {
			active_player.with(|p| {
				if let Some(p) = p.as_ref() { mpris.next(&p.id); }
			})
		}
	};

	Stack::new()
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(
			Column::new()
				.padding(24, 40)
				.gap(16)
				.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
				.child(
					Row::new()
						.gap(18)
						.align(Align::Center)
						.justify(Justify::Center)
						.style(Style::new().height(120.0))
						.child(
							Column::new()
								.align(Align::Center)
								.justify(Justify::Center)
								.style(Style::new().width(110.0).height(110.0).radius(16.0).background(Color::hex("#151519")).border(1.0, RIM_LIGHT))
								.child(Text::glyph("\u{f001}").style(Style::new().font(icon(34.0)).line_height(0.85).color(ACCENT))),
						)
						.child(
							Column::new()
								.align(Align::Start)
								.gap(4)
								.style(Style::new().grow(1.0))
								.child(Text::new(move || title.get()).style(Style::new().color(TEXT).font(text_bold(17.0))))
								.child(Text::new(move || artist.get()).style(Style::new().color(TEXT_MUTED).font(text(12.0))))
								.child(
									Row::new().gap(6).align(Align::Start).child(
										Text::new(move || {
											if has_player.get() { "Now playing".to_string() } else { "No player".to_string() }
										}).style(Style::new().color(TEXT_DIM).font(text(10.0)).line_height(0.85)),
									),
								),
						),
				)
				.child(
					Row::new()
						.gap(24)
						.align(Align::Center)
						.justify(Justify::Center)
						.style(Style::new().height(40.0))
						.child(
							Button::new(Text::glyph("\u{f048}").style(Style::new().font(icon(15.0)).line_height(0.85).color(TEXT)))
								.style(Style::new().width(40.0).height(40.0).radius(20.0).background(SURFACE_LITE).border(1.0, RIM_LIGHT))
								.cursor(CursorShape::Pointer)
								.on_click(previous),
						)
						.child(
							Button::new(Text::new(move || {
								if playing.get() { "\u{f04c}" } else { "\u{f04b}" }.to_string()
							}).style(Style::new().font(icon(17.0)).line_height(0.85).color(TEXT)))
								.style(move || {
									let p = playing.get();
									Style::new().width(46.0).height(46.0).radius(23.0).background(if p { ACCENT } else { SURFACE_LITE }).border(1.0, if p { ACCENT } else { RIM_LIGHT }).color(if p { Color::hex("#050505") } else { TEXT })
								})
								.cursor(CursorShape::Pointer)
								.on_click(play_pause),
						)
						.child(
							Button::new(Text::glyph("\u{f051}").style(Style::new().font(icon(15.0)).line_height(0.85).color(TEXT)))
								.style(Style::new().width(40.0).height(40.0).radius(20.0).background(SURFACE_LITE).border(1.0, RIM_LIGHT))
								.cursor(CursorShape::Pointer)
								.on_click(next),
						),
				),
		)
}
