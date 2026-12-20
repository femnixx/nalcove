#pragma once

#include <wayland-client.h>
#include <zwlr-layer-shell-unstable-v1.h>
#include <string>
#include "src/wayland/wayland_connection.h"

namespace notch::wayland {

class LayerShell : public WaylandExtension {
public:
    static const char* extension_id() { return "layer_shell"; }

    zwlr_layer_shell_v1* layer_shell() const { return layer_shell_; }

    void on_global(uint32_t name, const char* interface, uint32_t version) override;
    void after_connect(WaylandConnection* conn) override;

private:
    zwlr_layer_shell_v1* layer_shell_ = nullptr;
};

} // namespace notch::wayland
