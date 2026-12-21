#include "app/shell.h"
#include <ui/palette.h>
#include <ui/style.h>
#include <ui/controls/box.h>
#include <ui/controls/label.h>
#include <ui/controls/button.h>
#include <ui/controls/slider.h>
#include <wayland-egl.h>
#include <poll.h>
#include <spdlog/spdlog.h>
#include <GLES2/gl2.h>
#include <unistd.h>
#include <scene/animation_manager.h>
#include <services/notification_server.h>
#include <services/bluetooth_service.h>
#include <services/audio_brightness_service.h>
#include <services/mpris_service.h>
#include <core/resource_paths.h>
#include <cstring>
#include <vector>
#include <array>

using namespace notch::ui;
using namespace notch::ui::controls;

namespace notch::shell {

Shell::Shell() : backend_{rc_.egl_display()} {}

Shell::~Shell() = default;

bool Shell::initialize() {
    if (!conn_.connect()) {
        spdlog::error("Wayland connect failed");
        return false;
    }
    sw_.after_connect(&conn_);

    if (!sw_.compositor()) {
        spdlog::error("no wl_compositor available");
        return false;
    }

    if (!rc_.initialize(conn_.display())) {
        spdlog::error("EGL init failed");
        return false;
    }

    // Create the scene root early so the configure callback can safely update it.
    root_ = std::make_shared<scene::Node>();
    root_->set_visible(true);
    root_->set_size((float)width_, (float)height_);
    dispatcher_.set_root(root_);

    // Create layer-shell surface anchored TOP, unanchored left/right so the
    // compositor centers it, with exclusive_zone = -1 so it floats over windows.
    bar_surface_ = std::make_unique<LayerSurface>(&sw_);
    bar_surface_->set_configure_cb([this](uint32_t w, uint32_t h) {
        width_ = (int)w;
        height_ = (int)h;
        if (!rc_.egl_surface()) {
            if (!rc_.create_window_surface(bar_surface_->surface(), width_, height_)) {
                spdlog::error("failed to create EGL window surface");
            }
        } else {
            rc_.resize_window_surface(width_, height_);
        }
        root_->set_size((float)width_, (float)height_);
        bar_ready_ = true;  // configure acked; safe to present frames
        spdlog::info("layer surface configured {}x{}", width_, height_);
    });
    // Configure with the primary output, sized to the expanded notch, so the
    // layer surface is exactly the notch (not full-screen black).
    bar_surface_->configure(sw_.primary_output(), Layer::Top, "notch",
                           (uint32_t)geom.expandedW, (uint32_t)(header_h() + geom.expandedH),
                           false, false, true, false,
                           -1, 0, 0, 0, 0);
    bar_surface_->commit();
    wl_display_flush(conn_.display());  // send commit so compositor replies with configure

    // Blocking dispatch to reliably receive + ack the initial configure (creates
    // the EGL surface and enables rendering). Safe because root_ exists above.
    wl_display_dispatch(conn_.display());
    last_bar_h_ = (float)height_;

    notifications_ = std::make_unique<services::NotificationServer>();
    notifications_->start();

    bluetooth_ = std::make_unique<services::BluetoothService>();
    bluetooth_->start();

    audio_brightness_ = std::make_unique<services::AudioBrightnessService>();
    audio_brightness_->start();

    ipc_server_ = std::make_unique<IpcServer>(this);
    ipc_server_->start();

    config_service_ = std::make_unique<config::ConfigService>();
    config_service_->load(notch::core::ResourcePaths::config_file("notch.toml"));
    config_service_->start_watch();

    mpris_service_ = std::make_unique<services::MprisService>();
    mpris_service_->start();

    spdlog::info("shell initialized {}x{}", width_, height_);
    return true;
}

void Shell::set_state(NotchState s) {
    if (state_ == s) return;
    state_ = s;
}

void Shell::set_current_tab(const std::string& tab) {
    current_tab_ = tab;
}

void Shell::peek() {
    if (state_ == NotchState::Expanded) return;
    set_state(NotchState::Peek);
}

void Shell::open() {
    set_state(NotchState::Expanded);
}

void Shell::collapse() {
    set_state(NotchState::Collapsed);
}

void Shell::quit() {
    running_ = false;
}

void Shell::select_tab(const std::string& tab) {
    set_current_tab(tab);
    set_state(NotchState::Expanded);
}

// Draw the notch body: black fill (#050505), 1px rimLight border, bottom radius,
// plus concave flare "ears" at the top corners (NotchShape.qml).
void Shell::draw_notch_body(float x, float y, float w, float h, float radius) {
    float flare = 12.0f;
    // body: black, bottom corners rounded, top square
    controls::Box body;
    body.x = x; body.y = y; body.w = w; body.h = h;
    body.radius = radius;
    body.fill = hex_color(0x050505); // #050505
    body.border = hex_color(0x3A3A42); // #3A3A42
    body.border_width = 1.0f;
    body.render(&backend_);

    // flare ears (curved quarter-disc fills at the top corners, NotchShape.qml)
    backend_.draw_quarter_disc(x, y, flare, true, 0.02f, 0.02f, 0.02f, 1.0f);   // top-left
    backend_.draw_quarter_disc(x + w, y, flare, false, 0.02f, 0.02f, 0.02f, 1.0f); // top-right
}

void Shell::ensure_bar_size() {
    float target_h = (state_ == NotchState::Collapsed) ? geom.pillH :
                  (state_ == NotchState::Peek) ? geom.peekH : (header_h() + geom.expandedH);
    float notch_w = (state_ == NotchState::Collapsed) ? geom.pillW :
                  (state_ == NotchState::Peek) ? geom.peekW : geom.expandedW;
    if (!bar_surface_ || !rc_.egl_surface()) return;
    if (target_h == last_bar_h_) return;

    // Resize the existing layer surface + EGL window to match the current notch
    // (no recreate, so no swap disruption). The compositor will re-apply size.
    bar_surface_->set_size((uint32_t)notch_w, (uint32_t)target_h);
    rc_.resize_window_surface((int)notch_w, (int)target_h);
    width_ = (int)notch_w;
    height_ = (int)target_h;
    root_->set_size((float)width_, (float)height_);
    last_bar_h_ = target_h;
}

void Shell::render_bar() {
    float w = (float)width_;
    // (Background is cleared transparent in render(); only the notch body is drawn.)

    float target_h = (state_ == NotchState::Collapsed) ? geom.pillH :
                     (state_ == NotchState::Peek) ? geom.peekH : (header_h() + geom.expandedH);
    // Animated body height: a single persistent spring (cached, not re-added each
    // frame) drives bar_h_ toward the target so the body actually renders at the
    // full height and animates on expand/collapse. (A local cur_h reset to 0 each
    // frame with a fresh spring always pointed at a doomed stack value -> body was 0-height.)
    if (!bar_spring_) {
        bar_spring_ = &scene::AnimationManager::instance().add_spring(
            &bar_h_, target_h, geom.spring, geom.damping, geom.mass);
    } else {
        bar_spring_->target = target_h;
    }
    float cur_h = bar_h_;

    float notch_w = (state_ == NotchState::Collapsed) ? geom.pillW :
                  (state_ == NotchState::Peek) ? geom.peekW : geom.expandedW;
    float nx = (w - notch_w) / 2;

    float radius = (state_ == NotchState::Collapsed) ? geom.pillH / 2 :
                  (state_ == NotchState::Peek) ? 20 : geom.radiusExpanded;

// Draw the notch body (black + ears)
    draw_notch_body(nx, 0, notch_w, cur_h, radius);

    if (state_ == NotchState::Collapsed || state_ == NotchState::Peek) {
        // Collapsed live pill content (LivePill.qml): badge + clock + date
        // (or media thumbnail + marquee + visualizer)
        float content_x = nx + 16;
        float content_y = (cur_h - 20) / 2; // center a 20px-tall row

        // Workspace badge (22x22, radius 10, #1A1A1E, #3A3A42 border, accent number)
        controls::Box badge;
        badge.x = content_x; badge.y = content_y - 1;
        badge.w = 22; badge.h = 20;
        badge.radius = 10;
        badge.fill = hex_color(0x1A1A1E); // #1A1A1E
        badge.border = hex_color(0x3A3A42); // #3A3A42
        badge.border_width = 1;
        badge.render(&backend_);

        controls::Label ws;
        ws.text = "1";
        ws.pixel_size = 11;
        ws.bold = true;
        ws.color = theme.accent;
        ws.font_family = fonts.uiFont;
        float tw, th; ws.measure(tw, th);
        ws.x = badge.x + (badge.w - tw) / 2;
        ws.y = badge.y + (badge.h - th) / 2 - 1;
        ws.render(&backend_, nullptr);

        // Clock (HH:mm, bold 13px, white)
        controls::Label clock;
        clock.text = "12:00";
        clock.pixel_size = 13;
        clock.bold = true;
        clock.color = theme.text;
        clock.font_family = fonts.uiFont;
        clock.x = content_x + 30;
        clock.y = content_y - 1;
        clock.render(&backend_, nullptr);

        // Date (ddd d, muted 11px)
        controls::Label date;
        date.text = "Mon 21";
        date.pixel_size = 11;
        date.color = theme.textMuted;
        date.font_family = fonts.uiFont;
        float cw2, ch2; date.measure(cw2, ch2);
        date.x = content_x + 30 + 44; // after clock
        date.y = content_y - 1;
        date.render(&backend_, nullptr);
    } else {
        // Expanded: draw the header (NotchXHeader.qml) over the body
        render_header(nx, cur_h, notch_w);
    }
}

// Read system battery (capacity %, charging) from sysfs, like NotchXHeader.
static void read_system_battery(int& pct, bool& charging) {
    pct = -1; charging = false;
    FILE* f = fopen("/sys/class/power_supply/BAT0/capacity", "r");
    if (f) { if (fscanf(f, "%d", &pct) != 1) pct = -1; fclose(f); }
    if (pct < 0) {
        f = fopen("/sys/class/power_supply/BAT1/capacity", "r");
        if (f) { if (fscanf(f, "%d", &pct) != 1) pct = -1; fclose(f); }
    }
    if (pct >= 0) {
        f = fopen("/sys/class/power_supply/BAT0/status", "r");
        if (!f) f = fopen("/sys/class/power_supply/BAT1/status", "r");
        if (f) { char s[32]; if (fscanf(f, "%31s", s) == 1) charging = (strcmp(s, "Charging") == 0); fclose(f); }
    }
}

void Shell::render_header(float nx, float hdr_h, float notch_w) {
    (void)hdr_h;
    const float pad = 16;
    const float row_y = 6;
    const float row_h = 30;

    // Row 1 left: 11 primary chips (50x28, radius 8) + "More" toggle (50x28, radius 9)
    const char* primary_tabs[] = {"Home","Media","Shelf","Notes","Calendar","Audio","Timer","Apps","Wallpaper","System","Monitor"};
    const char* icons[] = {"\uf015","\uf001","\uf07c","\uf02d","\uf073","\uf1de","\uf017","\uf00a","\uf03e","\uf085","\uf108"};
    const float chip_w = 50, chip_h = 28, chip_gap = 4;
    float cx = nx + pad;
    for (int i = 0; i < 11; ++i) {
        bool active = (current_tab_ == primary_tabs[i]);
        controls::Box chip;
chip.x = cx; chip.y = row_y; chip.w = chip_w; chip.h = chip_h; chip.radius = 8;
        chip.fill = active ? hex_color(0x2A2535) : hex_color(0x000000, 0.0f);
        chip.border = active ? Color{theme.accent.r, theme.accent.g, theme.accent.b, 0.45f}
                            : hex_color(0x000000, 0.0f);
        chip.border_width = active ? 1 : 0;
        chip.render(&backend_);

        controls::Label ic;
        ic.text = icons[i]; ic.pixel_size = 10;
        ic.color = active ? theme.accent : theme.chipInactiveText;
        ic.font_family = fonts.iconFont;
        float iw, ih; ic.measure(iw, ih);
        ic.x = cx + (chip_w - iw) / 2; ic.y = row_y + 3;
        ic.render(&backend_, nullptr);

        controls::Label lbl;
        lbl.text = primary_tabs[i]; lbl.pixel_size = 8; lbl.bold = active;
        lbl.color = active ? theme.accent : theme.chipInactiveText;
        lbl.font_family = fonts.uiFont;
        float lw, lh; lbl.measure(lw, lh);
        lbl.x = cx + (chip_w - lw) / 2; lbl.y = row_y + 15;
        lbl.render(&backend_, nullptr);
        cx += chip_w + chip_gap;
    }

    // "More" toggle (50x28, radius 9): expands/collapses the secondary row
    {
        bool on = moreExpanded_;
        controls::Box more;
        more.x = cx + 4; more.y = row_y; more.w = 50; more.h = 28; more.radius = 9;
        more.fill = on ? hex_color(0x2A2534) : hex_color(0x000000, 0.0f);
        more.border = on ? hex_color(0x5A4A78) : hex_color(0x000000, 0.0f);
        more.border_width = on ? 1 : 0;
        more.render(&backend_);

        controls::Label mi;
        mi.text = on ? "\uf077" : "\uf141";  // chevron-up / burger
        mi.pixel_size = 12; mi.color = on ? theme.accent : theme.chipInactiveText;
        mi.font_family = fonts.iconFont;
        float miw, mih; mi.measure(miw, mih);
        mi.x = cx + 4 + (50 - miw) / 2; mi.y = row_y + 2;
        mi.render(&backend_, nullptr);

        controls::Label ml;
        ml.text = "More"; ml.pixel_size = 10; ml.bold = on;
        ml.color = on ? theme.accent : theme.chipInactiveText;
        ml.font_family = fonts.uiFont;
        float mlw, mlh; ml.measure(mlw, mlh);
        ml.x = cx + 4 + (50 - mlw) / 2; ml.y = row_y + 16;
        ml.render(&backend_, nullptr);

        add_input_binding(cx + 4, row_y, 50, 28, [this]() { moreExpanded_ = !moreExpanded_; });
        cx += 50 + chip_gap;
    }

    // Row 1 right: date/time + battery pill + action pill, right-aligned
    int bpct = -1; bool bcharging = false;
    read_system_battery(bpct, bcharging);

    float right_row_y = row_y;
    // action pill (pin/notes/close) at the far right
    float btn = 24;
    float pill_w = btn * 3 + 12;
    float pill_x = nx + notch_w - pad - pill_w;
    controls::Box pill;
    pill.x = pill_x; pill.y = right_row_y + 1; pill.w = pill_w; pill.h = 28; pill.radius = 14;
    pill.fill = theme.darkPill; pill.border = theme.darkPillBorder; pill.border_width = 1;
    pill.render(&backend_);
    const char* act_icons[] = {"\uf08d", "\uf02d", "\uf00d"};
    for (int i = 0; i < 3; ++i) {
        float bx = pill_x + 4 + i * (btn + 4);
        controls::Box btn_box;
        btn_box.x = bx; btn_box.y = right_row_y + 3; btn_box.w = btn; btn_box.h = btn; btn_box.radius = 8;
        btn_box.fill = hex_color(0x1E1E22);
        btn_box.render(&backend_);
        controls::Label ai;
        ai.text = act_icons[i]; ai.pixel_size = 11; ai.color = theme.textMuted;
        ai.font_family = fonts.iconFont;
        float aiw, aih; ai.measure(aiw, aih);
        ai.x = bx + (btn - aiw) / 2; ai.y = right_row_y + 3 + (btn - aih) / 2;
        ai.render(&backend_, nullptr);
    }

    // battery pill (colored) just left of the action pill
    float bat_x = pill_x - 14;
    if (bpct >= 0) {
        // battery color: green on AC/charging, low=battery thresholds
        Color bc;
        if (bcharging) bc = hex_color(0x34D399);
        else if (bpct <= 10) bc = hex_color(0xF87171);
        else if (bpct <= 20) bc = hex_color(0xFBBF24);
        else if (bpct <= 35) bc = hex_color(0xF59E0B);
        else bc = hex_color(0x8E8E93);
        controls::Box bat;
        bat.x = bat_x; bat.y = right_row_y + 2; bat.w = 40; bat.h = 26; bat.radius = 13;
        bat.fill = bc; bat.border = bc; bat.border_width = 1;
        bat.render(&backend_);
        controls::Label bat_txt;
        bat_txt.text = std::to_string(bpct) + "%";
        bat_txt.pixel_size = 11; bat_txt.bold = true; bat_txt.color = hex_color(0xFFFFFF);
        bat_txt.font_family = fonts.uiFont;
        float btw, bth; bat_txt.measure(btw, bth);
        bat_txt.x = bat_x + (40 - btw) / 2; bat_txt.y = right_row_y + 2 + (26 - bth) / 2;
        bat_txt.render(&backend_, nullptr);
    }

    // date/time text, right-aligned before the battery/action group
    controls::Label dt;
    dt.text = "Mon 21 Dec · 12:00 PM";
    dt.pixel_size = 11; dt.color = theme.textMuted; dt.font_family = fonts.uiFont;
    float dtw, dth; dt.measure(dtw, dth);
    float group_right = (bpct >= 0) ? (bat_x - 14) : pill_x;
    dt.x = group_right - dtw - 10;
    dt.y = right_row_y + (row_h - dth) / 2 - 1;
    dt.render(&backend_, nullptr);

    // Row 2: secondary tabs (when moreExpanded_) - 7 chips
    if (moreExpanded_) {
        const char* sec_tabs[] = {"Clipboard","Bluetooth","Network","Power","Notifs","Weather","Settings"};
        const char* sec_icons[] = {"\uf0ea","\uf294","\uf1eb","\uf0e7","\uf0f3","\uf0c2","\uf013"};
        float sy = row_y + 30;
        float sx = nx + pad;
        for (int i = 0; i < 7; ++i) {
            bool active = (current_tab_ == sec_tabs[i]);
            controls::Box chip;
            chip.x = sx; chip.y = sy; chip.w = 50; chip.h = 28; chip.radius = 8;
            chip.fill = active ? hex_color(0x2A2535) : hex_color(0x000000, 0.0f);
            chip.border = active ? Color{theme.accent.r, theme.accent.g, theme.accent.b, 0.45f}
                                : hex_color(0x000000, 0.0f);
            chip.border_width = active ? 1 : 0;
            chip.render(&backend_);

            controls::Label ic;
            ic.text = sec_icons[i]; ic.pixel_size = 10;
            ic.color = active ? theme.accent : theme.chipInactiveText;
            ic.font_family = fonts.iconFont;
            float iw, ih; ic.measure(iw, ih);
            ic.x = sx + (50 - iw) / 2; ic.y = sy + 3;
            ic.render(&backend_, nullptr);

            controls::Label lbl;
            lbl.text = sec_tabs[i]; lbl.pixel_size = 8; lbl.bold = active;
            lbl.color = active ? theme.accent : theme.chipInactiveText;
            lbl.font_family = fonts.uiFont;
            float lw, lh; lbl.measure(lw, lh);
            lbl.x = sx + (50 - lw) / 2; lbl.y = sy + 15;
            lbl.render(&backend_, nullptr);
            sx += 50 + chip_gap;
        }
    }
}

void Shell::render_peek() {
    // render_bar() already drew the peek notch body (black + ears).
    // Content is clipped to the notch region below the body by render() via scissor.
    float w = (float)width_;
    float notch_w = geom.peekW;
    float nx = (w - notch_w) / 2;

    // Nook/Tray content panel within the notch body
    controls::Box tray;
    tray.x = nx + 18; tray.y = 40;
    tray.w = notch_w - 36; tray.h = geom.peekH - 50;
    tray.radius = 14;
    tray.fill = hex_color(0x0E0E11); // #0E0E11
    tray.border = theme.rimLight;
    tray.border_width = 1;
    tray.render(&backend_);

    controls::Label lbl;
    lbl.text = "Peek - Nook / Tray";
    lbl.pixel_size = 14;
    lbl.color = theme.text;
    float tw, th; lbl.measure(tw, th);
    lbl.x = nx + (notch_w - tw) / 2;
    lbl.y = 70;
    lbl.render(&backend_, nullptr);
}

void Shell::render_home_tab() {
    float w = (float)width_, h = (float)height_;
    float yy = 10;
    float col_w = (w - 40) / 3;

    // Column 1: Clock + Date
    controls::Box col1;
    col1.x = 10; col1.y = yy; col1.w = col_w; col1.h = h - 20;
    col1.radius = 16;
    col1.fill = theme.cardBg;
    col1.border = theme.cardBorder;
    col1.border_width = 1;
    col1.render(&backend_);

    controls::Label clock;
    clock.text = "12:00";
    clock.pixel_size = 32;
    clock.color = theme.text;
    clock.font_family = fonts.uiFont;
    float cw, ch; clock.measure(cw, ch);
    clock.x = 10 + (col_w - cw) / 2; clock.y = yy + 20;
    clock.render(&backend_, nullptr);

    controls::Label date;
    date.text = "Mon, Dec 21";
    date.pixel_size = 14;
    date.color = theme.textMuted;
    float dw, dh; date.measure(dw, dh);
    date.x = 10 + (col_w - dw) / 2; date.y = yy + 60;
    date.render(&backend_, nullptr);

    // Volume slider
    controls::Label vol_lbl;
    vol_lbl.text = "Volume";
    vol_lbl.pixel_size = 12;
    vol_lbl.color = theme.textMuted;
    vol_lbl.x = 10 + 12; vol_lbl.y = yy + 110;
    vol_lbl.render(&backend_, nullptr);

    controls::Slider vol_slider;
    vol_slider.x = 10 + 12; vol_slider.y = yy + 130;
    vol_slider.w = col_w - 24; vol_slider.h = 20;
    vol_slider.from = 0; vol_slider.to = 100;
    vol_slider.value = audio_brightness_->volume() * 100.0f;
    vol_slider.render(&backend_);

    // Store volume slider as member for input
    volume_slider_ = vol_slider;
    add_input_binding(volume_slider_.x, volume_slider_.y, volume_slider_.w, volume_slider_.h,
        [this]() { /* volume slider clicked - would toggle mute */ audio_brightness_->toggle_mute(); });

    // Brightness slider
    controls::Label br_lbl;
    br_lbl.text = "Brightness";
    br_lbl.pixel_size = 12;
    br_lbl.color = theme.textMuted;
    br_lbl.x = 10 + 12; br_lbl.y = yy + 170;
    br_lbl.render(&backend_, nullptr);

    controls::Slider br_slider;
    br_slider.x = 10 + 12; br_slider.y = yy + 190;
    br_slider.w = col_w - 24; br_slider.h = 20;
    br_slider.from = 0; br_slider.to = 100;
    br_slider.value = (float)audio_brightness_->brightness();
    br_slider.render(&backend_);

    brightness_slider_ = br_slider;

    // Column 2: Bluetooth devices
    controls::Box col2;
    col2.x = 10 + col_w + 5; col2.y = yy; col2.w = col_w; col2.h = h - 20;
    col2.radius = 16;
    col2.fill = theme.cardBg;
    col2.border = theme.cardBorder;
    col2.border_width = 1;
    col2.render(&backend_);

    controls::Label bt_lbl;
    bt_lbl.text = "Bluetooth";
    bt_lbl.pixel_size = 14;
    bt_lbl.color = theme.text;
    bt_lbl.x = 10 + col_w + 5 + 12; bt_lbl.y = yy + 16;
    bt_lbl.render(&backend_, nullptr);

    float bt_yy = yy + 40;
    auto& bt_devices = bluetooth_->paired_devices();
    for (size_t i = 0; i < bt_devices.size() && i < 5; ++i) {
        controls::Box dev_row;
        dev_row.x = 10 + col_w + 5 + 12; dev_row.y = bt_yy;
        dev_row.w = col_w - 24; dev_row.h = 32;
        dev_row.radius = 8;
        dev_row.fill = theme.controlBg;
        dev_row.render(&backend_);

        controls::Label dev_name;
        dev_name.text = bt_devices[i].name;
        dev_name.pixel_size = 12;
        dev_name.color = theme.text;
        dev_name.x = dev_row.x + 8; dev_name.y = dev_row.y + 8;
        dev_name.render(&backend_, nullptr);

        controls::Label dev_state;
        dev_state.text = bt_devices[i].connected ? "Connected" : bt_devices[i].paired ? "Paired" : "";
        dev_state.pixel_size = 10;
        dev_state.color = bt_devices[i].connected ? theme.playGreen : theme.textMuted;
        dev_name.measure(dw, dh);
        dev_state.x = dev_row.x + 8 + (float)dw + 8; dev_state.y = dev_row.y + 10;
        dev_state.render(&backend_, nullptr);

        bt_yy += 40;
    }

    // Column 3: Notifications
    controls::Box col3;
    col3.x = 10 + col_w * 2 + 10; col3.y = yy; col3.w = col_w; col3.h = h - 20;
    col3.radius = 16;
    col3.fill = theme.cardBg;
    col3.border = theme.cardBorder;
    col3.border_width = 1;
    col3.render(&backend_);

    controls::Label notif_lbl;
    notif_lbl.text = "Notifications";
    notif_lbl.pixel_size = 14;
    notif_lbl.color = theme.text;
    notif_lbl.x = 10 + col_w * 2 + 10 + 12; notif_lbl.y = yy + 16;
    notif_lbl.render(&backend_, nullptr);

    float notif_yy = yy + 40;
    auto& history = notifications_->history();
    for (size_t i = 0; i < history.size() && i < 5; ++i) {
        controls::Box notif_row;
        notif_row.x = 10 + col_w * 2 + 10 + 12; notif_row.y = notif_yy;
        notif_row.w = col_w - 24; notif_row.h = 44;
        notif_row.radius = 8;
        notif_row.fill = theme.surface;
        notif_row.render(&backend_);

        controls::Label notif_sum;
        notif_sum.text = history[i].summary;
        notif_sum.pixel_size = 12;
        notif_sum.color = theme.text;
        notif_sum.x = notif_row.x + 8; notif_sum.y = notif_row.y + 6;
        notif_sum.render(&backend_, nullptr);

        controls::Label notif_body;
        notif_body.text = history[i].body;
        notif_body.pixel_size = 10;
        notif_body.color = theme.textMuted;
        notif_body.x = notif_row.x + 8; notif_body.y = notif_row.y + 22;
        notif_body.render(&backend_, nullptr);

        notif_yy += 50;
    }
}

void Shell::render_media_tab() {
    float w = (float)width_;
    float yy = 20;

    const auto& p = mpris_service_->player();

    // Player card
    controls::Box card;
    card.x = 40; card.y = yy; card.w = w - 80; card.h = 180;
    card.radius = 20;
    card.fill = theme.cardBg;
    card.border = theme.cardBorder;
    card.border_width = 1;
    card.render(&backend_);

    if (!p.available) {
        controls::Label none;
        none.text = "No media player";
        none.pixel_size = 16;
        none.color = theme.textMuted;
        float tw, th; none.measure(tw, th);
        none.x = 40 + (w - 80 - tw) / 2; none.y = yy + 90;
        none.render(&backend_, nullptr);
        return;
    }

    controls::Label title;
    title.text = p.title.empty() ? "Unknown Title" : p.title;
    title.pixel_size = 20;
    title.color = theme.text;
    title.bold = true;
    float tw, th; title.measure(tw, th);
    title.x = 60; title.y = yy + 30;
    title.render(&backend_, nullptr);

    controls::Label artist;
    artist.text = p.artist.empty() ? "Unknown Artist" : p.artist;
    artist.pixel_size = 14;
    artist.color = theme.textMuted;
    float aw, ah; artist.measure(aw, ah);
    artist.x = 60; artist.y = yy + 60;
    artist.render(&backend_, nullptr);

    controls::Label status;
    status.text = p.status;
    status.pixel_size = 12;
    status.color = p.status == "Playing" ? theme.playGreen : theme.textMuted;
    float sw_, sh; status.measure(sw_, sh);
    status.x = card.x + card.w - sw_ - 20; status.y = yy + 30;
    status.render(&backend_, nullptr);

    // Playback controls
    float cy = yy + 210;
    controls::Button prev_btn;
    prev_btn.x = (w - 260) / 2 - 60; prev_btn.y = cy;
    prev_btn.w = 50; prev_btn.h = 50;
    prev_btn.radius = 25;
    prev_btn.bg = theme.controlBg;
    prev_btn.label = "\uf048";
    prev_btn.icon_color = theme.text;
    prev_btn.render(&backend_, nullptr);

    controls::Button play_btn;
    play_btn.x = (w - 260) / 2; play_btn.y = cy;
    play_btn.w = 60; play_btn.h = 60;
    play_btn.radius = 30;
    play_btn.bg = theme.accent;
    play_btn.label = p.status == "Playing" ? "\uf04c" : "\uf04b";
    play_btn.text_color = theme.obsidian;
    play_btn.render(&backend_, nullptr);

    controls::Button next_btn;
    next_btn.x = (w - 260) / 2 + 70; next_btn.y = cy;
    next_btn.w = 50; next_btn.h = 50;
    next_btn.radius = 25;
    next_btn.bg = theme.controlBg;
    next_btn.label = "\uf051";
    next_btn.icon_color = theme.text;
    next_btn.render(&backend_, nullptr);

    // Progress
    controls::Box prog_bg;
    prog_bg.x = 60; prog_bg.y = cy + 80;
    prog_bg.w = w - 120; prog_bg.h = 6;
    prog_bg.radius = 3;
    prog_bg.fill = theme.sliderTrack;
    prog_bg.render(&backend_);

    if (p.length > 0) {
        float prog = (float)p.position / (float)p.length;
        if (prog > 1.0f) prog = 1.0f;
        controls::Box prog_fill;
        prog_fill.x = 60; prog_fill.y = cy + 80;
        prog_fill.w = (w - 120) * prog; prog_fill.h = 6;
        prog_fill.radius = 3;
        prog_fill.fill = theme.accent;
        prog_fill.render(&backend_);
    }

    controls::Label time_lbl;
    time_lbl.text = std::to_string(p.position / 60) + ":" + std::to_string(p.position % 60) + " / " +
                    std::to_string(p.length / 60) + ":" + std::to_string(p.length % 60);
    time_lbl.pixel_size = 10;
    time_lbl.color = theme.textMuted;
    float tw2, th2; time_lbl.measure(tw2, th2);
    time_lbl.x = (w - tw2) / 2; time_lbl.y = cy + 92;
    time_lbl.render(&backend_, nullptr);

    // Store buttons as members for input hit-testing
    media_prev_btn_ = prev_btn;
    media_play_btn_ = play_btn;
    media_next_btn_ = next_btn;

    // Input bindings for media controls
    input_bindings_.clear();
    input_bindings_.push_back({media_prev_btn_.x, media_prev_btn_.y, media_prev_btn_.w, media_prev_btn_.h,
        [this]() { mpris_service_->previous(); }});
    input_bindings_.push_back({media_play_btn_.x, media_play_btn_.y, media_play_btn_.w, media_play_btn_.h,
        [this]() { mpris_service_->play_pause(); }});
    input_bindings_.push_back({media_next_btn_.x, media_next_btn_.y, media_next_btn_.w, media_next_btn_.h,
        [this]() { mpris_service_->next(); }});
}

void Shell::render_notes_tab() {
    float w = (float)width_, h = (float)height_;
    float yy = 20;

    controls::Box card;
    card.x = 40; card.y = yy; card.w = w - 80; card.h = h - 40;
    card.radius = 20;
    card.fill = theme.cardBg;
    card.border = theme.cardBorder;
    card.border_width = 1;
    card.render(&backend_);

    controls::Label title;
    title.text = "Notes";
    title.pixel_size = 20;
    title.color = theme.text;
    title.bold = true;
    float tw, th; title.measure(tw, th);
    title.x = 60; title.y = yy + 30;
    title.render(&backend_, nullptr);

    controls::Label empty;
    empty.text = "No notes yet.";
    empty.pixel_size = 14;
    empty.color = theme.textMuted;
    float ew, eh; empty.measure(ew, eh);
    empty.x = 60; empty.y = yy + 70;
    empty.render(&backend_, nullptr);
}

void Shell::render_calendar_tab() {
    float w = (float)width_, h = (float)height_;
    float yy = 20;

    controls::Box card;
    card.x = 40; card.y = yy; card.w = w - 80; card.h = h - 40;
    card.radius = 20;
    card.fill = theme.cardBg;
    card.border = theme.cardBorder;
    card.border_width = 1;
    card.render(&backend_);

    controls::Label title;
    title.text = "Calendar";
    title.pixel_size = 20;
    title.color = theme.text;
    title.bold = true;
    float tw, th; title.measure(tw, th);
    title.x = 60; title.y = yy + 30;
    title.render(&backend_, nullptr);

    controls::Label date;
    date.text = "Mon, Dec 21 2026";
    date.pixel_size = 16;
    date.color = theme.text;
    float dw, dh; date.measure(dw, dh);
    date.x = 60; date.y = yy + 70;
    date.render(&backend_, nullptr);

    controls::Label empty;
    empty.text = "No upcoming events.";
    empty.pixel_size = 14;
    empty.color = theme.textMuted;
    float ew, eh; empty.measure(ew, eh);
    empty.x = 60; empty.y = yy + 110;
    empty.render(&backend_, nullptr);
}

void Shell::render_audio_tab() {
    float w = (float)width_, h = (float)height_;
    float yy = 20;

    controls::Box card;
    card.x = 40; card.y = yy; card.w = w - 80; card.h = h - 40;
    card.radius = 20;
    card.fill = theme.cardBg;
    card.border = theme.cardBorder;
    card.border_width = 1;
    card.render(&backend_);

    controls::Label title;
    title.text = "Audio";
    title.pixel_size = 20;
    title.color = theme.text;
    title.bold = true;
    float tw, th; title.measure(tw, th);
    title.x = 60; title.y = yy + 30;
    title.render(&backend_, nullptr);

    const auto& sinks = audio_brightness_->sinks();
    float sy = yy + 70;
    for (size_t i = 0; i < sinks.size() && i < 5; ++i) {
        controls::Box sink_row;
        sink_row.x = 60; sink_row.y = sy;
        sink_row.w = w - 120; sink_row.h = 40;
        sink_row.radius = 8;
        sink_row.fill = theme.controlBg;
        sink_row.render(&backend_);

        controls::Label sink_name;
        sink_name.text = sinks[i].name;
        sink_name.pixel_size = 13;
        sink_name.color = theme.text;
        sink_name.x = 70; sink_name.y = sy + 8;
        sink_name.render(&backend_, nullptr);

        controls::Label sink_vol;
        sink_vol.text = std::to_string((int)(sinks[i].volume * 100)) + "%";
        sink_vol.pixel_size = 12;
        sink_vol.color = theme.textMuted;
        float vw, vh; sink_vol.measure(vw, vh);
        sink_vol.x = 60 + (w - 120) - vw - 10; sink_vol.y = sy + 10;
        sink_vol.render(&backend_, nullptr);

        sy += 50;
    }

    controls::Slider vol_slider;
    vol_slider.x = 60; vol_slider.y = sy + 10;
    vol_slider.w = w - 120; vol_slider.h = 20;
    vol_slider.from = 0; vol_slider.to = 100;
    vol_slider.value = audio_brightness_->volume() * 100.0f;
    vol_slider.render(&backend_);

    controls::Label mute_btn;
    mute_btn.text = audio_brightness_->muted() ? "Unmute" : "Mute";
    mute_btn.pixel_size = 13;
    mute_btn.color = theme.accent;
    float mw, mh; mute_btn.measure(mw, mh);
    mute_btn.x = 60; mute_btn.y = sy + 40;
    mute_btn.render(&backend_, nullptr);
}

void Shell::render_power_tab() {
    float w = (float)width_, h = (float)height_;
    float yy = 20;

    controls::Box card;
    card.x = 40; card.y = yy; card.w = w - 80; card.h = h - 40;
    card.radius = 20;
    card.fill = theme.cardBg;
    card.border = theme.cardBorder;
    card.border_width = 1;
    card.render(&backend_);

    controls::Label title;
    title.text = "Power";
    title.pixel_size = 20;
    title.color = theme.text;
    title.bold = true;
    float tw, th; title.measure(tw, th);
    title.x = 60; title.y = yy + 30;
    title.render(&backend_, nullptr);

    struct PowerAction { std::string label; std::string cmd; };
    PowerAction actions[] = {
        {"Lock Screen", "lock"},
        {"Suspend", "systemctl suspend"},
        {"Reboot", "systemctl reboot"},
        {"Shut Down", "systemctl poweroff"},
    };

    float ay = yy + 80;
    for (const auto& a : actions) {
        controls::Box action_row;
        action_row.x = 60; action_row.y = ay;
        action_row.w = w - 120; action_row.h = 44;
        action_row.radius = 10;
        action_row.fill = theme.controlBg;
        action_row.render(&backend_);

        controls::Label action_lbl;
        action_lbl.text = a.label;
        action_lbl.pixel_size = 14;
        action_lbl.color = theme.text;
        action_lbl.x = 70; action_lbl.y = ay + 12;
        action_lbl.render(&backend_, nullptr);

        ay += 54;
    }
}

void Shell::render_network_tab() {
    float w = (float)width_, h = (float)height_;
    float yy = 20;

    controls::Box card;
    card.x = 40; card.y = yy; card.w = w - 80; card.h = h - 40;
    card.radius = 20;
    card.fill = theme.cardBg;
    card.border = theme.cardBorder;
    card.border_width = 1;
    card.render(&backend_);

    controls::Label title;
    title.text = "Network";
    title.pixel_size = 20;
    title.color = theme.text;
    title.bold = true;
    float tw, th; title.measure(tw, th);
    title.x = 60; title.y = yy + 30;
    title.render(&backend_, nullptr);

    controls::Label wifi;
    wifi.text = "Wi-Fi: Connected";
    wifi.pixel_size = 14;
    wifi.color = theme.playGreen;
    float ww, wh; wifi.measure(ww, wh);
    wifi.x = 60; wifi.y = yy + 70;
    wifi.render(&backend_, nullptr);

    controls::Label eth;
    eth.text = "Ethernet: Connected";
    eth.pixel_size = 14;
    eth.color = theme.playGreen;
    float ew2, eh2; eth.measure(ew2, eh2);
    eth.x = 60; eth.y = yy + 95;
    eth.render(&backend_, nullptr);
}

void Shell::render_settings_tab() {
    float w = (float)width_, h = (float)height_;
    float yy = 20;

    controls::Box card;
    card.x = 40; card.y = yy; card.w = w - 80; card.h = h - 40;
    card.radius = 20;
    card.fill = theme.cardBg;
    card.border = theme.cardBorder;
    card.border_width = 1;
    card.render(&backend_);

    controls::Label title;
    title.text = "Settings";
    title.pixel_size = 20;
    title.color = theme.text;
    title.bold = true;
    float tw, th; title.measure(tw, th);
    title.x = 60; title.y = yy + 30;
    title.render(&backend_, nullptr);

    controls::Label theme_lbl;
    theme_lbl.text = "Theme: Dark";
    theme_lbl.pixel_size = 14;
    theme_lbl.color = theme.textMuted;
    float tlw, tlh; theme_lbl.measure(tlw, tlh);
    theme_lbl.x = 60; theme_lbl.y = yy + 70;
    theme_lbl.render(&backend_, nullptr);

    controls::Label dnd_lbl;
    dnd_lbl.text = notifications_->dnd_enabled() ? "Do Not Disturb: On" : "Do Not Disturb: Off";
    dnd_lbl.pixel_size = 14;
    dnd_lbl.color = theme.textMuted;
    float dlw, dlh; dnd_lbl.measure(dlw, dlh);
    dnd_lbl.x = 60; dnd_lbl.y = yy + 100;
    dnd_lbl.render(&backend_, nullptr);
}

void Shell::render_tab_placeholder(const std::string& name) {
    float w = (float)width_, h = (float)height_;

    controls::Box card;
    card.x = 40; card.y = 20; card.w = w - 80; card.h = h - 40;
    card.radius = 20;
    card.fill = theme.cardBg;
    card.border = theme.cardBorder;
    card.border_width = 1;
    card.render(&backend_);

    controls::Label title;
    title.text = name;
    title.pixel_size = 20;
    title.color = theme.text;
    title.bold = true;
    float tw, th; title.measure(tw, th);
    title.x = (w - tw) / 2; title.y = h / 2;
    title.render(&backend_, nullptr);

    controls::Label sub;
    sub.text = "Tab coming soon";
    sub.pixel_size = 12;
    sub.color = theme.textMuted;
    float sw, sh; sub.measure(sw, sh);
    sub.x = (w - sw) / 2; sub.y = h / 2 + 30;
    sub.render(&backend_, nullptr);
}

void Shell::add_input_binding(float x, float y, float w, float h, std::function<void()> cb) {
    input_bindings_.push_back({x, y, w, h, std::move(cb)});
}

void Shell::on_pointer_motion(float sx, float sy) {
    dispatcher_.pointer_motion(sx, sy);
}

void Shell::on_pointer_button(unsigned button, float x, float y, bool pressed) {
    dispatcher_.pointer_button(button, x, y, pressed);
    // Check input bindings
    if (!pressed) {
        for (auto& binding : input_bindings_) {
            if (x >= binding.x && x <= binding.x + binding.w &&
                y >= binding.y && y <= binding.y + binding.h) {
                binding.callback();
                break;
            }
        }
    }
}

void Shell::render_expanded() {
    // Content area lives inside the notch, below the header. render() applies a
    // scissor to this region so nothing bleeds onto the desktop (no full-screen
    // black box).
    float hdr = header_h();

    // Content background (cardBg) filling the notch content region
    controls::Box card;
    card.x = 0; card.y = hdr; card.w = (float)width_; card.h = (float)height_ - hdr;
    card.radius = 0;
    card.fill = theme.cardBg;
    card.render(&backend_);

    // Tab title, centered in the content region
    controls::Label title;
    title.text = current_tab_;
    title.pixel_size = 20;
    title.bold = true;
    title.color = theme.text;
    title.font_family = fonts.uiFont;
    float tw, th; title.measure(tw, th);
    title.x = (width_ - tw) / 2;
    title.y = hdr + (height_ - hdr - th) / 2 - 10;
    title.render(&backend_, nullptr);

    controls::Label sub;
    sub.text = "Tab content coming soon";
    sub.pixel_size = 13;
    sub.color = theme.textMuted;
    sub.font_family = fonts.uiFont;
    float sw, sh; sub.measure(sw, sh);
    sub.x = (width_ - sw) / 2;
    sub.y = hdr + (height_ - hdr - sh) / 2 + 10;
    sub.render(&backend_, nullptr);
}

void Shell::render() {
    rc_.make_current();
    backend_.begin_frame();
    backend_.set_viewport(width_, height_);
    // Clear to opaque black so the notch surface is always visible (sized to the
    // notch via ensure_bar_size; not a full-screen black box).
    backend_.clear(0, 0, 0, 1);

    render_bar();
    if (state_ == NotchState::Peek) render_peek();
    if (state_ == NotchState::Peek) render_peek();
    if (state_ == NotchState::Expanded) {
        // Clip content to the notch region below the header so it never bleeds
        // onto the desktop (avoids the full-screen black box).
        float notch_w = geom.expandedW;
        float nx = (width_ - notch_w) / 2;
        float cur_h = (state_ == NotchState::Collapsed) ? geom.pillH :
                      (state_ == NotchState::Peek) ? geom.peekH : (header_h() + geom.expandedH);
        backend_.set_scissor((int)nx, (int)header_h(),
                            (int)notch_w, (int)(cur_h - header_h()));
        render_expanded();
        backend_.set_scissor(0, 0, 0, 0); // disable scissor
    }

backend_.end_frame();
    rc_.swap_buffers();
}

void Shell::on_frame() {
    scene::AnimationManager::instance().update(1.0f / 60.0f);
    render();
}

void Shell::run() {
    running_ = true;
    spdlog::info("shell run loop starting (send IPC 'quit' to exit)");
    while (running_) {
        // Poll both the Wayland display and IPC socket. When Wayland is readable,
        // dispatch (which flushes + reads + dispatches, acking the configure).
        struct pollfd pfds[2] = {};
        int nfds = 0;
        int wl_fd = conn_.fd();
        int ipc_fd = ipc_server_->fd();
        if (wl_fd >= 0) { pfds[nfds].fd = wl_fd; pfds[nfds].events = POLLIN; nfds++; }
        if (ipc_fd >= 0) { pfds[nfds].fd = ipc_fd; pfds[nfds].events = POLLIN; nfds++; }

        int pr = poll(pfds, nfds, 16);  // ~60fps
        if (pr > 0) {
            if (wl_fd >= 0 && (pfds[0].revents & POLLIN)) {
                wl_display_dispatch(conn_.display());
            }
            if (ipc_fd >= 0) {
                int ipc_idx = (wl_fd >= 0) ? 1 : 0;
                if (ipc_idx < nfds && (pfds[ipc_idx].revents & POLLIN)) {
                    ipc_server_->dispatch(POLLIN);
                }
            }
        }

        // Keep the layer surface sized to the current notch (resizes on state change).
        ensure_bar_size();

        // Only render/present once the layer-shell surface is configured and acked.
        if (bar_ready_ && width_ > 0 && height_ > 0) {
            on_frame();
        }
    }
    running_ = false;
    spdlog::info("shell run loop ended");
}

} // namespace notch::shell
