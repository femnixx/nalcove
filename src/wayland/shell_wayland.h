#pragma once

#include <wayland-client.h>
#include <protocols/wlr-layer-shell-unstable-v1-client-protocol.h>
#include <string>
#include "wayland_connection.h"

namespace notch::wayland {

class ShellWayland : public WaylandExtension {
public:
    static const char* extension_id() { return "shell_wayland"; }

    struct wl_compositor* compositor() const { return compositor_; }
    struct zwlr_layer_shell_v1* layer_shell() const { return layer_shell_; }
    struct wl_shm* shm() const { return shm_; }
    struct wl_output* primary_output() const { return output_; }

    void on_global(uint32_t name, const char* interface, uint32_t version) override;
    void after_connect(WaylandConnection* conn) override;

private:
    struct wl_compositor* compositor_ = nullptr;
    struct zwlr_layer_shell_v1* layer_shell_ = nullptr;
    struct wl_shm* shm_ = nullptr;
    struct wl_output* output_ = nullptr;
    std::vector<struct wl_output*> outputs_;
    WaylandConnection* conn_ = nullptr;
};

} // namespace notch::wayland
