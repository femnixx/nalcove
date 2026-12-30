//! The overlay panel: one per output, fixed-size with the animated notch
//! shape positioned inside via style offsets (never animating the window
//! dimensions, so the compositor is not flooded with configure events).
//! `mask_content(true)` restricts pointer input to the drawn notch bounds.
//!
//! Three states:
//!   0 = collapsed pill, 1 = hover peek, 2 = expanded hub.
//! Clicking the peeked notch body (or the expand button / `crabshell ipc
//! notch expand`) opens State 2. State 2 takes KeyboardFocus::OnDemand;
//! collapse restores KeyboardFocus::None.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use crate::globals::AppearanceGlobals;
use crate::header::header as header_widget;
use crate::peek::peek as peek_widget;
use crate::pill::pill;
use crate::shape::notch_shape;
use crate::shell::TabLayout;
use crate::tabs::load_config;
use crate::tabs::monitor_tab;
use crate::tabs::{
    apps_tab, audio_tab, bluetooth_tab, calendar_tab, clipboard_tab, home_tab, media_tab,
    network_tab, notes_tab, notifs_tab, power_tab, settings_tab, shelf_tab, system_tab, timer_tab,
    wallpaper_tab, weather_tab,
};
use crate::theme::*;
use crabshell::prelude::*;

fn log(m: &str) {
    eprintln!("[notch] {m}");
}

#[derive(Clone)]
pub struct BusySignals {
    pub typing: Signal<bool>,
    pub dragging: Signal<bool>,
    pub popups: Signal<bool>,
    pub inline_editor: Signal<bool>,
}

thread_local! {
    static BUSY: RefCell<Option<BusySignals>> = const { RefCell::new(None) };
    static LAUNCH_COLLAPSE: RefCell<Option<Rc<dyn Fn()>>> =
        const { RefCell::new(None) };
}

pub fn set_busy(signals: BusySignals) {
    BUSY.with(|busy| *busy.borrow_mut() = Some(signals));
}

pub fn busy() -> Option<BusySignals> {
    BUSY.with(|busy| busy.borrow().clone())
}

pub fn set_dragging(active: bool) {
    if let Some(busy) = busy() {
        busy.dragging.set(active);
    }
}

pub fn set_typing(active: bool) {
    if let Some(busy) = busy() {
        busy.typing.set(active);
    }
}

pub fn set_popups(active: bool) {
    if let Some(busy) = busy() {
        busy.popups.set(active);
    }
}

/// Keeps the hub open while a known text field is being edited. The UI has
/// no global focus signal, so text changes are the practical hook; a short
/// idle timer lets the shell collapse again after editing stops.
pub fn track_text(cx: &Cx, signal: Signal<String>) {
    if busy().is_none() {
        return;
    }
    let cx = cx.clone();
    let initial = signal.get_untracked();
    let last = Rc::new(RefCell::new(Some(initial)));
    let generation = cx.signal(0u32);
    cx.effect({
        let cx = cx.clone();
        let last = Rc::clone(&last);
        move || {
            let value = signal.get();
            let previous = last.borrow().clone();
            match previous {
                Some(previous) if previous == value => {}
                Some(_) => {
                    *last.borrow_mut() = Some(value.clone());
                    let generation_value = generation.get() + 1;
                    generation.set(generation_value);
                    set_typing(true);
                    let cx = cx.clone();
                    cx.after(Duration::from_millis(1500), move || {
                        if generation.get() == generation_value {
                            set_typing(false);
                        }
                    });
                }
                None => *last.borrow_mut() = Some(value),
            }
        }
    });
}

pub fn set_launch_collapse(callback: Rc<dyn Fn()>) {
    LAUNCH_COLLAPSE.with(|slot| *slot.borrow_mut() = Some(callback));
}

pub fn collapse_on_launch() {
    if let Some(callback) = LAUNCH_COLLAPSE.with(|slot| slot.borrow().clone()) {
        callback();
    }
}

#[allow(clippy::too_many_arguments)]
pub fn suppress_auto_close(
    smart: bool,
    peek_locked: bool,
    keep_typing: bool,
    typing: bool,
    keep_drag: bool,
    dragging: bool,
    popups: bool,
    inline_editor: bool,
) -> bool {
    peek_locked
        || (smart
            && ((keep_typing && (typing || popups || inline_editor)) || (keep_drag && dragging)))
}

pub fn window(
    cx: &Cx,
    o: &Output,
    peek: Signal<bool>,
    expanded: Signal<bool>,
    peek_locked: crate::globals::RwSignal<bool>,
    toggle_pin: Rc<dyn Fn()>,
    any_hovered: Signal<bool>,
    hovereds: Rc<RefCell<Vec<Signal<bool>>>>,
    ocr_texts: Signal<HashMap<u64, String>>,
    placement: WindowPlacement,
    globals: AppearanceGlobals,
) -> PanelWindow {
    let cx_owned = cx.clone();
    let hovered = cx.signal(false);
    // Track whether *any* output's notch is hovered. The peek/expanded state
    // is shared across outputs (one panel per output, one hover state), so
    // each output must not restart the grace collapse while a different
    // output is being hovered: that closed the shared peek in a loop.
    hovereds.borrow_mut().push(hovered);
    cx.effect(move || {
        let any = hovereds.borrow().iter().any(|s| s.get());
        if any != any_hovered.get_untracked() {
            any_hovered.set(any);
        }
    });
    // `peek_locked` and `toggle_pin` are shared across outputs (created in
    // `main`), so one output's pin state and config save are the same as
    // every other output's.
    let current_tab = cx.signal(crate::tabs::default_hub_tab());
    let pill_mode = cx.signal(crate::pill::PillMode::Media);
    let drag_over_notch = cx.signal(false);
    let cfg0 = load_config();
    // Follows the configured palette reactively via `placement.globals.current_theme`;
    // no local signal or polling needed — any appearance control updates it on the next frame.
    let notch_theme = globals.current_theme;
    let smart_auto_close = cx.signal(cfg0.general.smart_auto_close);
    let auto_close_delay_ms = cx.signal(cfg0.general.auto_close_delay_ms);
    let keep_open_while_typing = cx.signal(cfg0.general.keep_open_while_typing);
    let keep_open_during_drag = cx.signal(cfg0.general.keep_open_during_drag);
    let close_on_app_launch = cx.signal(cfg0.general.close_on_app_launch);
    let hover_trigger = cx.signal(cfg0.keybinds.hover_trigger.clone());
    let hover_delay_ms = cx.signal(cfg0.keybinds.hover_delay_ms);
    let hover_peek = cx.signal(cfg0.keybinds.hover_peek);
    let click_outside_collapse = cx.signal(cfg0.keybinds.click_outside_collapse);
    cx.interval(Duration::from_millis(5000), move || {
        let cfg = load_config();
        if cfg.general.smart_auto_close != smart_auto_close.get_untracked() {
            smart_auto_close.set(cfg.general.smart_auto_close);
        }
        if cfg.general.auto_close_delay_ms != auto_close_delay_ms.get_untracked() {
            auto_close_delay_ms.set(cfg.general.auto_close_delay_ms);
        }
        if cfg.general.keep_open_while_typing != keep_open_while_typing.get_untracked() {
            keep_open_while_typing.set(cfg.general.keep_open_while_typing);
        }
        if cfg.general.keep_open_during_drag != keep_open_during_drag.get_untracked() {
            keep_open_during_drag.set(cfg.general.keep_open_during_drag);
        }
        if cfg.general.close_on_app_launch != close_on_app_launch.get_untracked() {
            close_on_app_launch.set(cfg.general.close_on_app_launch);
        }
        if cfg.keybinds.hover_trigger != hover_trigger.get_untracked() {
            hover_trigger.set(cfg.keybinds.hover_trigger.clone());
        }
        if cfg.keybinds.hover_delay_ms != hover_delay_ms.get_untracked() {
            hover_delay_ms.set(cfg.keybinds.hover_delay_ms);
        }
        if cfg.keybinds.hover_peek != hover_peek.get_untracked() {
            hover_peek.set(cfg.keybinds.hover_peek);
        }
        if cfg.keybinds.click_outside_collapse != click_outside_collapse.get_untracked() {
            click_outside_collapse.set(cfg.keybinds.click_outside_collapse);
        }
    });
    let typing = cx.signal(false);
    let dragging = cx.signal(false);
    let popups = cx.signal(false);
    let inline_editor = cx.signal(false);
    set_busy(BusySignals {
        typing,
        dragging,
        popups,
        inline_editor,
    });
    let more_expanded = cx.signal(false);
    // Header height springs between the one-row and two-row budgets. The hub
    // height below uses the same spring and target so header + body stay in
    // lockstep while the More row expands, and reduced motion snaps instantly.
    let globals_for_header = globals.clone();
    let header_h_anim = cx.animation(
        move || {
            if more_expanded.get() {
                HEADER_H
            } else {
                HEADER_H_COLLAPSED
            }
        },
        move || Transition::spring(globals_for_header.spring()),
    );
    let header_h = header_h_anim.value();
    // Log hover transitions so a peek that "opens slightly and closes"
    // can be traced to whether it is a pointer leave vs a grace collapse.
    cx.effect(move || {
        if hovered.get() {
            log("hover IN");
        } else {
            log("hover OUT");
        }
    });
    // Guard that suppresses any auto-collapse triggered by the click that just
    // opened State 2 (prevents a click/focus/pointer-leave race from closing
    // the hub immediately after opening it). Manual actions (Escape, the
    // close button) always collapse.
    let just_expanded = cx.signal(false);
    let was_collapsing = cx.signal(false);
    // Suppresses the grace collapse briefly when peek opens (hover or pill
    // click), so the pill→peek size transition can't flicker `hovered` off and
    // immediately restart grace, which made the peek open-then-close and
    // forced a double-click/hover.
    let peek_guard = cx
        .after(Duration::from_millis(300), move || {
            just_expanded.set(false);
        })
        .stopped();
    let hover_open_slot: Rc<RefCell<Option<Timer>>> = Rc::new(RefCell::new(None));
    let slot_for_stop = Rc::clone(&hover_open_slot);
    let stop_hover_open = Rc::new(move || {
        if let Some(timer) = *slot_for_stop.borrow() {
            timer.stop();
        }
    });
    let grace_slot: Rc<RefCell<Option<Timer>>> = Rc::new(RefCell::new(None));
    let cx_for_hover = cx_owned.clone();
    let start_grace = {
        let slot = Rc::clone(&grace_slot);
        move || {
            if let Some(timer) = *slot.borrow() {
                timer.stop();
            }
            let busy = suppress_auto_close(
                smart_auto_close.get_untracked(),
                peek_locked.get_untracked(),
                keep_open_while_typing.get_untracked(),
                typing.get_untracked(),
                keep_open_during_drag.get_untracked(),
                dragging.get_untracked(),
                popups.get_untracked(),
                inline_editor.get_untracked(),
            );
            if busy {
                return;
            }
            let timer = cx_owned.after(
                Duration::from_millis(auto_close_delay_ms.get_untracked()),
                move || {
                    let still_busy = suppress_auto_close(
                        smart_auto_close.get_untracked(),
                        peek_locked.get_untracked(),
                        keep_open_while_typing.get_untracked(),
                        typing.get_untracked(),
                        keep_open_during_drag.get_untracked(),
                        dragging.get_untracked(),
                        popups.get_untracked(),
                        inline_editor.get_untracked(),
                    );
                    if !just_expanded.get_untracked()
                        && !any_hovered.get_untracked()
                        && !peek_locked.get_untracked()
                        && !expanded.get_untracked()
                        && !still_busy
                    {
                        log("grace fired -> peek=false (state 0 pill)");
                        peek.set(false);
                    }
                },
            );
            *slot.borrow_mut() = Some(timer);
        }
    };
    let stop_grace = Rc::new(move || {
        if let Some(timer) = *grace_slot.borrow() {
            timer.stop();
        }
    });

    let drag_over_for_effect = drag_over_notch;
    let expanded_for_drag = expanded;
    let peek_for_drag = peek;
    let current_tab_for_drag = current_tab;
    let stop_grace_for_drag = Rc::clone(&stop_grace);
    let just_expanded_for_drag = just_expanded;
    cx.effect(move || {
        if drag_over_for_effect.get() {
            stop_grace_for_drag();
            just_expanded_for_drag.set(true);
            peek_for_drag.set(false);
            expanded_for_drag.set(true);
            current_tab_for_drag.set("Shelf".to_string());
        }
    });
    let stop_grace_effect = Rc::clone(&stop_grace);

    let peek_on = move || peek.get();
    let expanded_on = move || expanded.get();
    let state = move || {
        if expanded_on() {
            2
        } else if peek_on() {
            1
        } else {
            0
        }
    };

    // Single effect for open + collapse. Keeping it in one effect (instead of
    // an "open on hover" effect and a "collapse on leave" effect) removes the
    // cross-effect dependency cycle that made the runtime run it 100x per flush
    // and disable it (the hover IN/OUT flicker loop).
    cx.effect(move || {
		let inline_now = busy().map(|busy| busy.inline_editor.get()).unwrap_or(false);
		let _delay_ms = auto_close_delay_ms.get();
		let busy = suppress_auto_close(
			smart_auto_close.get(),
			peek_locked.get(),
			keep_open_while_typing.get(),
			typing.get(),
			keep_open_during_drag.get(),
			dragging.get(),
			popups.get(),
			inline_now,
		);
		let hovering = hovered.get();
		let any = any_hovered.get();
		let expanded_signal = expanded;
		let peek_signal = peek;
		let expanded = expanded_signal.get();
		let peeked = peek_signal.get();
		let just = just_expanded.get();
		let peek_locked_now = peek_locked.get();
		let hover_trig = hover_trigger.get();
		let hover_dly = hover_delay_ms.get();
		let hover_on = hover_peek.get();

		// Open the peek on hover (unless expanded/just-expanded/already peeked,
		// or hover peek is disabled, or the trigger is click/off).
		let hover_allows_open = hover_on
			&& (hover_trig == "hover" || hover_trig == "auto")
			&& !peeked && !expanded && !just;
		if hovering && hover_allows_open {
			let slot = Rc::clone(&hover_open_slot);
			if let Some(timer) = *slot.borrow() {
				timer.stop();
			}
			let timer = cx_for_hover.clone().after(Duration::from_millis(hover_dly as u64), move || {
				let still_hovering = hovered.get();
				let still_not_peeked = !peek_signal.get();
				let still_not_expanded = !expanded_signal.get();
				let still_just = !just_expanded.get();
				let still_hover_on = hover_peek.get();
				let still_hover_trig = hover_trigger.get();
				let hover_allows = still_hover_on
					&& (still_hover_trig == "hover" || still_hover_trig == "auto")
					&& still_not_peeked && still_not_expanded && still_just;
				if still_hovering && hover_allows {
					log("hover -> peek (state 1)");
					just_expanded.set(true);
					peek_guard.restart();
					peek_signal.set(true);
				}
			});
			*slot.borrow_mut() = Some(timer);
		} else {
			stop_hover_open();
		}

		// Schedule/stop the grace collapse.
		// Don't collapse while *this* output is hovered even if the shared
		// any_hovered signal hasn't caught up in the same flush; otherwise the
		// peek would collapse and reopen in a loop (the IN/OUT flicker + lag).
		let collapsing = !any && !hovering && peeked && !expanded && !peek_locked_now && !just && !busy;
		let prev = was_collapsing.get_untracked();
		if collapsing {
			if !prev {
				log("leave peek -> grace restart (will collapse to pill if still not hovered/peek_locked)");
				start_grace();
			}
			was_collapsing.set(true);
		} else {
			was_collapsing.set(false);
			stop_grace_effect();
		}
	});

    let stop_grace_open = Rc::clone(&stop_grace);
    let open_state2 = move |_cx: &Cx| {
        log("open_state2 -> state 2 (expanded hub)");
        stop_grace_open();
        expanded.set(true);
        peek.set(false);
        just_expanded.set(true);
        let guard = just_expanded;
        _cx.after(Duration::from_millis(300), move || {
            guard.set(false);
        });
    };

    // Collapse everything back to the pill (state 0), unless the peek is
    // locked open: then just shrink the hub to the peek and keep it peek_locked.
    let stop_grace_close = Rc::clone(&stop_grace);
    let close = move |_cx: &Cx| {
        stop_grace_close();
        if peek_locked.get_untracked() {
            log("close -> state 1 (peek), stays peek_locked");
            expanded.set(false);
            peek.set(true);
            just_expanded.set(true);
            let guard = just_expanded;
            _cx.after(Duration::from_millis(300), move || guard.set(false));
        } else {
            log("close -> state 0 (pill), unpins");
            peek_locked.set(false);
            expanded.set(false);
            peek.set(false);
        }
    };

    let stop_grace_launch = Rc::clone(&stop_grace);
    let launch_collapse = Rc::new(move || {
        if close_on_app_launch.get_untracked() {
            stop_grace_launch();
            peek_locked.set(false);
            expanded.set(false);
            peek.set(false);
            just_expanded.set(true);
        }
    });
    set_launch_collapse(launch_collapse);

    // Collapse the hub to the hover peek (state 1) without closing the
    // notifier entirely.
    let make_collapse_to_peek = {
        let stop_grace = Rc::clone(&stop_grace);
        move || {
            let stop = Rc::clone(&stop_grace);
            move |cx: &Cx| {
                log(
                    "collapse_to_peek -> state 1 (preview); auto-collapses to pill if not peek_locked/hovered",
                );
                stop();
                expanded.set(false);
                peek.set(true);
                just_expanded.set(true);
                let guard = just_expanded;
                cx.after(Duration::from_millis(300), move || guard.set(false));
            }
        }
    };
    // Two independent clones of the shared pin toggle: one for the peek's
    // pin button, one for the expanded hub's header.
    let toggle_pin_for_peek = toggle_pin.clone();
    let toggle_pin_for_header = toggle_pin.clone();
    // Register the IPC handlers once with this window's live signals.
    let toggle_pin_ipc = toggle_pin.clone();
    crate::ipc::register(cx, peek, expanded, current_tab, move || toggle_pin_ipc());

    // Animated shape goals for the active state.
    let w = cx.spring(
        move || match state() {
            2 => HUB_W,
            1 => PEEK_W,
            _ => PILL_W,
        },
        globals.spring(),
    );
    let h = cx.spring(
        move || {
            match state() {
                // Targets the same header spring as `header_h`, so the body
                // keeps its height while the More row expands/collapses.
                2 => {
                    (if more_expanded.get() {
                        HEADER_H
                    } else {
                        HEADER_H_COLLAPSED
                    }) + HUB_BODY_H
                }
                1 => PEEK_H,
                _ => PILL_H,
            }
        },
        globals.spring(),
    );
    let r = cx.spring(
        move || {
            if state() == 0 {
                RADIUS_COLLAPSED
            } else {
                RADIUS_EXPANDED
            }
        },
        globals.spring(),
    );
    // Memoized live spring values: the style closures must track these the
    // same way `canvas_w` does, otherwise the peek height can stay stale at
    // the collapsed value while the content is already expanded.
    let h_now = cx.memo(move || h.value().get());
    let w_now = cx.memo(move || w.value().get());

    // Cross-fade the pill, peek, and expanded hub.
    let pill_a = fade(cx, move || state() == 0);
    let peek_a = fade(cx, move || state() == 1);
    let hub_a = fade(cx, move || state() == 2);

    // Output width, to center the notch within the full-width panel.
    let output_name = o.name();
    let output_name_string = o.name().to_owned();
    let show_notch = cx.signal(
        load_config()
            .general
            .notch_outputs
            .get(&output_name_string)
            .copied()
            .unwrap_or(true),
    );
    let show_notch_poll = show_notch;
    cx.interval(Duration::from_millis(5000), move || {
        let cfg = load_config();
        let show = cfg
            .general
            .notch_outputs
            .get(&output_name_string)
            .copied()
            .unwrap_or(true);
        if show_notch_poll.get_untracked() != show {
            show_notch_poll.set(show);
        }
    });
    let outputs = cx.outputs();
    let output_w = cx.memo(move || {
        outputs.with(|all| {
            all.iter()
                .find(|info| info.name == output_name)
                .map(|info| info.width as f32)
                .unwrap_or(WIN_W as f32)
        })
    });
    let canvas_w = cx.memo(move || w_now.get() + 2.0 * FLARE);
    let notch_left = cx.memo(move || (output_w.get() - canvas_w.get()) / 2.0);
    // Input restricted tightly to the notch *body* (pill/peek/hub box), not
    // the full-width canvas box whose ears flare to both screen edges.
    // `mask_content(true)` would claim the whole canvas as its input region
    // and swallow every click in the top strip; this tight mask lets clicks
    // outside the drawn notch pass through to windows underneath.
    let mask_r = cx.memo(move || r.value().get());
    let mask_region = cx.memo(move || {
        // The content box (pill/peek/hub) is inset by FLARE from the canvas
        // left edge: left = notch_left + FLARE, width = w_now. Using the
        // canvas left (notch_left) would shift the mask FLARE left and fall
        // FLARE short on the right, dropping the close button / right edge
        // outside the input region so the hub can't be closed.
        let x = (notch_left.get() + FLARE).round().max(0.0) as i32;
        let width = w_now.get().round().max(1.0) as u32;
        let height = h_now.get().round().max(1.0) as u32;
        let radius = mask_r.get().round().max(0.0);
        // When dropdown/popup overlays are open, extend the input mask below the
        // notch body so overlay menus extending past the card edge remain clickable.
        let extra = if popups.get() { 280u32 } else { 0u32 };
        Region::rect(x, 0, width, height + extra).radii(radius, radius, radius, radius)
    });

    let stop_grace_pill = Rc::clone(&stop_grace);
    let stop_grace_background = Rc::clone(&stop_grace);
    let window_layer = placement.window_layer;
    // When the concave bar owns the top strip, the collapsed pill steps aside
    // (the bar's center island anchors instead); the peek/hub surfaces still
    // open on demand, e.g. from the bar's overview tiles.
    let bar_on = placement.bar_on;
    let peek_visible = peek.clone();
    let expanded_visible = expanded.clone();
    let hide_on_fullscreen = placement.hide_on_fullscreen;
    let exclusive_zone = placement.exclusive_zone;
    let top_margin_px = placement.top_margin_px;
    let fullscreen = placement.fullscreen;
    let close_escape = Rc::new(close.clone());
    // "Blurry background" (theme.blur) deliberately does NOT ask the compositor
    // to blur. Niri blurs only the backdrop behind a layer surface — the
    // wallpaper — so a blur region reads as a flat grey slab that matches the
    // wallpaper and ignores the windows underneath, and any region big enough
    // to cover the hub also clips the top of whatever window is there. The
    // frosted look comes from native alpha instead: theme::shell_opacity lowers
    // the fill's alpha, and the compositor's own blending shows the real
    // desktop — wallpaper *and* windows — through the notch.
    PanelWindow::new(o)
        .anchors(Edge::Top | Edge::Left | Edge::Right)
        .height(move || (h_now.get() + MARGIN) as u32)
        .layer(move || {
            let base = match window_layer.get() {
                crate::tabs::settings::WindowLayer::Overlay => Layer::Overlay,
                crate::tabs::settings::WindowLayer::Top => Layer::Top,
                crate::tabs::settings::WindowLayer::Bottom => Layer::Bottom,
            };
            if hide_on_fullscreen.get() && fullscreen.get() && base == Layer::Overlay {
                Layer::Top
            } else {
                base
            }
        })
        .exclusive_zone(move || {
            if exclusive_zone.get() {
                PILL_H as i32
            } else {
                0
            }
        })
        .margins(move || Margins {
            top: top_margin_px.get(),
            ..Default::default()
        })
        .namespace("nalcove-notch")
        // No layer-shell blur hint / offscreen buffer: the surface is fully
        // transparent outside the drawn notch (rgba(0,0,0,0)) and all translucency
        // is native per-pixel alpha (see theme::notch_fill).
        .keyboard_focus(move || {
            if state() == 2 {
                KeyboardFocus::OnDemand
            } else {
                KeyboardFocus::None
            }
        })
        .mask(move || Some(mask_region.get()))
        .visible(move || {
            show_notch.get() && !(bar_on.get() && !peek_visible.get() && !expanded_visible.get())
        })
        .on_key(move |_cx, e| {
            if e.key == Key::Escape {
                // Collapse to the pill when unlocked, or keep the peek_locked peek
                // open when locked.
                (*close_escape)(_cx);
                true
            } else {
                false
            }
        })
        .style(TRANSPARENT)
        .child(
            Stack::new()
                .style(move || {
                    Style::new()
                        .width(output_w.get())
                        .height(h_now.get() + MARGIN as f32)
                })
                .child(
                    // The animated notch shape; nothing paints outside it.
                    notch_shape(w.value(), h.value(), r.value(), notch_theme).style(move || {
                        let left = notch_left.get();
                        let width = canvas_w.get();
                        let height = h_now.get();
                        Style::new().left(left).top(0.0).width(width).height(height)
                    }),
                )
                // Collapsed pill (state 0), cross-faded in.
                .child_when(
                    move || state() == 0 || pill_a.get() > 0.003,
                    move |cx| {
                        let content = pill(cx, notch_theme, pill_mode);
                        let stop_grace_pill_click = Rc::clone(&stop_grace_pill);
                        let drag_over_pill = drag_over_notch;
                        let pill_mode_for_scroll = pill_mode;
                        let pill_mode_for_right = pill_mode;
                        let last_pill_scroll =
                            std::rc::Rc::new(std::cell::Cell::new(None::<std::time::Instant>));
                        Button::new(content)
                            .hovered(hovered)
                            .cursor(CursorShape::Pointer)
                            .drop_hovered(drag_over_pill)
                            .on_drop_content(move |_cx, _content| {})
                            .on_scroll(move |_cx, delta| {
                                let now = std::time::Instant::now();
                                if let Some(t) = last_pill_scroll.get() {
                                    if now.duration_since(t).as_millis() < 120 {
                                        return;
                                    }
                                }
                                last_pill_scroll.set(Some(now));
                                if delta < 0 {
                                    let cur = pill_mode_for_scroll.get();
                                    pill_mode_for_scroll.set(cur.prev());
                                } else if delta > 0 {
                                    let cur = pill_mode_for_scroll.get();
                                    pill_mode_for_scroll.set(cur.next());
                                }
                            })
                            .on_right_click(move |_cx| {
                                let cur = pill_mode_for_right.get();
                                pill_mode_for_right.set(cur.next());
                            })
                            .on_click(move |_cx| {
                                stop_grace_pill_click();
                                just_expanded.set(true);
                                peek_guard.restart();
                                peek.set(true);
                            })
                            .style(move || {
                                let left = (output_w.get() - PILL_W) / 2.0;
                                let height = h_now.get();
                                Style::new()
                                    .left(left)
                                    .top(0.0)
                                    .width(PILL_W)
                                    .height(height)
                                    .opacity(pill_a.get() * globals.signals.opacity.get())
                            })
                            .visible(move || state() == 0 || pill_a.get() > 0.003)
                    },
                )
                // Hover peek (state 1), cross-faded in. The peek widget owns
                // background click-to-expand and its own action buttons (pin/expand).
                // Do not wrap the whole peek in another click handler, or it will
                // swallow the lock/expand button clicks.
                .child_when(
                    move || state() == 1 || peek_a.get() > 0.003,
                    move |cx| {
                        let expand = open_state2.clone();
                        let force_peek_fn = {
                            let peek_signal = peek;
                            let stop_grace = Rc::clone(&stop_grace);
                            move || {
                                stop_grace();
                                peek_signal.set(true);
                            }
                        };
                        let content = peek_widget(
                            cx,
                            peek_locked,
                            toggle_pin_for_peek.clone(),
                            expand,
                            force_peek_fn,
                            notch_theme,
                        );
                        Button::new(content)
                            .hovered(hovered)
                            .cursor(CursorShape::Default)
                            .drop_hovered(drag_over_notch)
                            .on_drop_content(move |_cx, _content| {})
                            .style(move || {
                                let left = (output_w.get() - PEEK_W) / 2.0;
                                let height = h_now.get();
                                Style::new()
                                    .left(left)
                                    .top(0.0)
                                    .width(PEEK_W)
                                    .height(height)
                                    .opacity(peek_a.get() * globals.signals.opacity.get())
                            })
                            .visible(move || state() == 1 || peek_a.get() > 0.003)
                    },
                )
                // Expanded hub (state 2): header + tab body below. The
                // background Canvas (notch_shape) and this content share the
                // exact same centered box (left, top, width, height springs)
                // so the hub is never transparent, never peek_locked to (0, 0),
                // and never misaligned. Content is clipped to the body.
                .child_when(
                    move || state() == 2 || hub_a.get() > 0.003,
                    move |cx| {
                        let on_select = move |label: &str| {
                            current_tab.set(label.to_string());
                        };
                        let theme = globals.current_theme;
                        let globals = globals.clone();
                        let opacity_signal = globals.signals.opacity;
                        // The expanded hub is a fixed HUB_W wide with a fixed body height
                        // (header_h + HUB_BODY_H), so its tab budget is stable
                        // while the shape springs open. Deriving it from the
                        // animated w_now/h_now made the first frames compact
                        // (<820px) and the keyed tab kept that stale layout
                        // until a tab switch rebuilt it.
                        let tab_layout = cx.memo(move || {
                            if state() == 2 {
                                TabLayout {
                                    content_width: HUB_W - 24.0,
                                    content_height: HUB_BODY_H - HUB_BODY_PAD_BOTTOM,
                                }
                            } else {
                                TabLayout {
                                    content_width: w_now.get() - 24.0,
                                    content_height: (h_now.get() - header_h.get()).max(0.0)
                                        - HUB_BODY_PAD_BOTTOM,
                                }
                            }
                        });
                        let collapse_to_peek_header = make_collapse_to_peek();
                        let toggle_pin_header = toggle_pin_for_header.clone();
                        let header = header_widget(
                            cx,
                            current_tab,
                            on_select,
                            peek_locked,
                            move || toggle_pin_header(),
                            collapse_to_peek_header,
                            close.clone(),
                            more_expanded,
                            move || header_h.get(),
                            theme,
                        );
                        let placeholder = move |_cx: &Cx, label: &str| {
                            Stack::new()
                                .style(Style::new().width(HUB_W).height(HUB_BODY_H))
                                .child(
                                    Column::new()
                                        .align(Align::Center)
                                        .justify(Justify::Center)
                                        .gap(8)
                                        .style(Style::new().grow(1.0))
                                        .child(Text::glyph("cpu").style(move || {
                                            let t = notch_theme.get();
                                            Style::new()
                                                .font(icon(30.0))
                                                .line_height(0.85)
                                                .color(t.palette.text_muted)
                                        }))
                                        .child(Text::new(label).style(move || {
                                            let t = notch_theme.get();
                                            Style::new()
                                                .color(t.palette.text_muted)
                                                .font(type_title_medium())
                                        }))
                                        .child(
                                            Text::new("Placeholder — coming in Phase 2 & 3").style(
                                                move || {
                                                    let t = notch_theme.get();
                                                    Style::new()
                                                        .color(t.palette.text_muted)
                                                        .font(type_body_small())
                                                        .line_height(0.85)
                                                },
                                            ),
                                        ),
                                )
                        };
                        let body = Column::new()
                            .style(move || {
                                Style::new()
                                    .width(w_now.get())
                                    .height((h_now.get() - header_h.get()).max(0.0))
                                    .padding(0, 12)
                                    .padding_bottom(HUB_BODY_PAD_BOTTOM as u32)
                            })
                            .children_keyed(
                                move || vec![(current_tab.get(), state() == 2)],
                                |(tab, expanded)| (tab.clone(), *expanded),
                                move |cx, item| {
                                    let (tab, _expanded) = item.get();
                                    let tab = tab.as_str();
                                    match tab {
                                        "Home" => home_tab(
                                            cx,
                                            globals.clone(),
                                            theme,
                                            tab_layout.get(),
                                            on_select.clone(),
                                        ),
                                        "Media" => Column::new().child(media_tab(
                                            cx,
                                            theme,
                                            tab_layout.get(),
                                        )),
                                        "Shelf" => Column::new().child(shelf_tab(
                                            cx,
                                            theme,
                                            tab_layout.get(),
                                        )),
                                        "Monitor" => Column::new().child(monitor_tab(
                                            cx,
                                            theme,
                                            tab_layout.get(),
                                        )),
                                        "Notes" => Column::new().child(notes_tab(
                                            cx,
                                            theme,
                                            tab_layout.get(),
                                        )),
                                        "Calendar" => Column::new().child(calendar_tab(
                                            cx,
                                            theme,
                                            tab_layout.get(),
                                        )),
                                        "Audio" => Column::new().child(audio_tab(
                                            cx,
                                            theme,
                                            tab_layout.get(),
                                        )),
                                        "Timer" => Column::new().child(timer_tab(
                                            cx,
                                            theme,
                                            tab_layout.get(),
                                        )),
                                        "Apps" => Column::new().child(apps_tab(
                                            cx,
                                            theme,
                                            tab_layout.get(),
                                        )),
                                        "Wallpaper" => Column::new().child(wallpaper_tab(
                                            cx,
                                            theme,
                                            tab_layout.get(),
                                        )),
                                        "System" => Column::new().child(system_tab(
                                            cx,
                                            theme,
                                            tab_layout.get(),
                                        )),
                                        "Clipboard" => Column::new().child(clipboard_tab(
                                            cx,
                                            ocr_texts,
                                            theme,
                                            tab_layout.get(),
                                        )),
                                        "Bluetooth" => Column::new().child(bluetooth_tab(
                                            cx,
                                            theme,
                                            tab_layout.get(),
                                        )),
                                        "Network" => Column::new().child(network_tab(
                                            cx,
                                            theme,
                                            tab_layout.get(),
                                        )),
                                        "Power" => Column::new().child(power_tab(
                                            cx,
                                            globals.signals.locked,
                                            theme,
                                            tab_layout.get(),
                                        )),
                                        "Notifs" => Column::new().child(notifs_tab(
                                            cx,
                                            theme,
                                            tab_layout.get(),
                                        )),
                                        "Weather" => Column::new().child(weather_tab(
                                            cx,
                                            theme,
                                            tab_layout.get(),
                                        )),
                                        "Settings" => Column::new().child(settings_tab(
                                            cx,
                                            globals.clone(),
                                            tab_layout.get(),
                                        )),
                                        _ => Column::new().child(placeholder(cx, tab)),
                                    }
                                },
                            );
                        let content = Column::new().child(header).child(body).style(move || {
                            Style::new()
                                .width(w_now.get())
                                .height(h_now.get())
                                .clip(true)
                                .opacity(hub_a.get() * opacity_signal.get())
                        });
                        let stop_grace_background_click = Rc::clone(&stop_grace_background);
                        let close_bg = Rc::new(close.clone());
                        let background =
                            Button::new(Spacer::new().style(Style::new().width(1.0).height(1.0)))
                                .hovered(hovered)
                                .cursor(CursorShape::Default)
                                .on_click(move |cx| {
                                    // Click on the hub background (not a tab/control)
                                    // collapses to the pill when unlocked, or keeps
                                    // the peek_locked peek open when locked.
                                    if !click_outside_collapse.get() {
                                        return;
                                    }
                                    log("hub background/outside click -> close");
                                    stop_grace_background_click();
                                    (*close_bg)(cx);
                                })
                                .style(move || {
                                    Style::new()
                                        .width(w_now.get())
                                        .height(h_now.get())
                                        .opacity(hub_a.get() * opacity_signal.get())
                                        .background(Color::rgba(0, 0, 0, 0))
                                        .border(0.0, Color::rgba(0, 0, 0, 0))
                                });
                        let hub = Stack::new()
                            .style(move || {
                                let left = notch_left.get() + FLARE;
                                let width = w_now.get();
                                let height = h_now.get();
                                Style::new()
                                    .left(left)
                                    .top(0.0)
                                    .width(width)
                                    .height(height)
                                    .opacity(hub_a.get() * opacity_signal.get())
                            })
                            .child(background)
                            .child(content);
                        hub.visible(move || state() == 2 || hub_a.get() > 0.003)
                    },
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smart_auto_close_suppression_rules() {
        assert!(suppress_auto_close(
            true, true, false, false, false, false, false, false
        ));
        assert!(!suppress_auto_close(
            false, false, true, true, true, true, true, true
        ));
        assert!(suppress_auto_close(
            true, false, true, true, false, false, false, false
        ));
        assert!(!suppress_auto_close(
            true, false, false, true, false, false, false, false
        ));
        assert!(suppress_auto_close(
            true, false, false, false, true, true, false, false
        ));
        assert!(!suppress_auto_close(
            true, false, false, false, false, true, false, false
        ));
        assert!(!suppress_auto_close(
            true, false, false, false, false, false, true, false
        ));
        assert!(!suppress_auto_close(
            true, false, false, false, false, false, false, true
        ));
        assert!(suppress_auto_close(
            true, false, true, false, false, false, true, false
        ));
        assert!(suppress_auto_close(
            true, false, true, false, false, false, false, true
        ));
    }

    #[test]
    fn hub_height_budget_matches_header_and_body() {
        // State 2's settled height equals header + body, and the tab layout
        // subtracts only the body's bottom padding so nothing clips.
        assert_eq!(HUB_H, HEADER_H + HUB_BODY_H);
        assert_eq!(
            HUB_H - HEADER_H - HUB_BODY_PAD_BOTTOM,
            HUB_BODY_H - HUB_BODY_PAD_BOTTOM
        );
        assert!(HEADER_H > HEADER_H_COLLAPSED);
        assert!(HUB_BODY_H > HUB_BODY_PAD_BOTTOM);
    }
}

pub use crate::shell::WindowPlacement;
