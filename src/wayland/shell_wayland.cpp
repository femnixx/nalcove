#include "shell_wayland.h"
#include <spdlog/spdlog.h>
#include <string>

namespace notch::wayland {

void ShellWayland::on_global(uint32_t name, const char* interface, uint32_t version) {
    if (!conn_) return;
    if (std::string(interface) == "wl_output" && !output_) {
        output_ = static_cast<struct wl_output*>(
            conn_->bind_global("wl_output", version, &wl_output_interface));
        if (output_) outputs_.push_back(output_);
        spdlog::info("bound wl_output");
    }
}

void ShellWayland::after_connect(WaylandConnection* conn) {
    conn_ = conn;
    compositor_ = static_cast<struct wl_compositor*>(conn->bind_global("wl_compositor", 4, &wl_compositor_interface));
    layer_shell_ = static_cast<struct zwlr_layer_shell_v1*>(conn->bind_global("zwlr_layer_shell_v1", 1, &zwlr_layer_shell_v1_interface));
    shm_ = static_cast<struct wl_shm*>(conn->bind_global("wl_shm", 1, &wl_shm_interface));

    spdlog::info("shell_wayland: compositor={} layer_shell={} shm={}",
                 compositor_ != nullptr, layer_shell_ != nullptr, shm_ != nullptr);
}

} // namespace notch::wayland
