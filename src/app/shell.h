#pragma once

#include <memory>
#include <string>
#include <functional>
#include <vector>
#include <wayland-client.h>
#include <scene/node.h>
#include <scene/animation_manager.h>
#include <scene/input_dispatcher.h>
#include <ui/controls/button.h>
#include <ui/controls/slider.h>
#include <ipc/ipc_server.h>
#include <config/config_service.h>
#include <wayland/shell_wayland.h>
#include <wayland/layer_surface.h>
#include <render/render_context.h>
#include <render/render_backend.h>
#include <core/main_loop.h>

namespace notch::services {
class NotificationServer;
class BluetoothService;
class AudioBrightnessService;
class MprisService;
}

namespace notch::shell {

enum class NotchState { Collapsed = 0, Peek = 1, Expanded = 2 };

class Shell {
public:
    Shell();
    ~Shell();

    bool initialize();
    void run();

    NotchState state() const { return state_; }
    void set_state(NotchState s);

    const std::string& current_tab() const { return current_tab_; }
    void set_current_tab(const std::string& tab);

    void peek();
    void open();
    void collapse();
    void quit();
    void select_tab(const std::string& tab);

    // Service access
    services::NotificationServer* notifications() const { return notifications_.get(); }
    services::BluetoothService* bluetooth() const { return bluetooth_.get(); }
    services::AudioBrightnessService* audio_brightness() const { return audio_brightness_.get(); }

private:
    void on_frame();
    void render();
    void render_bar();
    void render_peek();
    void render_expanded();
    void render_home_tab();
    void render_media_tab();
    void render_notes_tab();
    void render_calendar_tab();
    void render_audio_tab();
    void render_power_tab();
    void render_network_tab();
    void render_settings_tab();
    void render_tab_placeholder(const std::string& name);
    void draw_notch_body(float x, float y, float w, float h,
                         float bodyX, float bodyW, float bodyH,
                         float rTop, float rBot, float flare);
    void render_header(float nx, float hdr_h, float notch_w);
    void ensure_bar_size();  // reconfigure layer surface to match current notch height

    // Input handling
    struct InputBinding {
        float x, y, w, h;
        std::function<void()> callback;
    };
    void add_input_binding(float x, float y, float w, float h, std::function<void()> cb);
    void on_pointer_motion(float sx, float sy);
    void on_pointer_button(unsigned button, float x, float y, bool pressed);

    wayland::WaylandConnection conn_;
    wayland::ShellWayland sw_;
    render::RenderContext rc_;
    render::RenderBackend backend_{rc_.egl_display()};

    std::unique_ptr<LayerSurface> bar_surface_;

    scene::Node::Ptr root_;
    scene::InputDispatcher dispatcher_;

    NotchState state_ = NotchState::Expanded;
    std::string current_tab_ = "Home";
    bool running_ = false;
    bool bar_ready_ = false;  // set once layer-shell configure has been acked
    float last_bar_h_ = 0;   // last layer-surface height configured
    float header_h() const { return moreExpanded_ ? 72.0f : 44.0f; }  // 44 == geom.headerH
    float bar_h_ = 0;        // animated body height (persists across frames)
    notch::scene::Spring* bar_spring_ = nullptr;  // cached spring driving bar_h_
    bool moreExpanded_ = true;  // NotchXHeader.moreExpanded (shows secondary tab row)

    int width_ = 1040, height_ = 400;

    // Persistent interactive controls (stored so input can hit-test them)
    notch::ui::controls::Slider volume_slider_;
    notch::ui::controls::Slider brightness_slider_;
    notch::ui::controls::Button media_prev_btn_;
    notch::ui::controls::Button media_play_btn_;
    notch::ui::controls::Button media_next_btn_;

    std::vector<InputBinding> input_bindings_;

    std::unique_ptr<services::NotificationServer> notifications_;
    std::unique_ptr<services::BluetoothService> bluetooth_;
    std::unique_ptr<services::AudioBrightnessService> audio_brightness_;
    std::unique_ptr<IpcServer> ipc_server_;
    std::unique_ptr<config::ConfigService> config_service_;
    std::unique_ptr<services::MprisService> mpris_service_;
};

} // namespace notch::shell
