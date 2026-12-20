#include "layer_shell.h"
#include <spdlog/spdlog.h>

namespace notch::wayland {

void LayerShell::on_global(uint32_t name, const char* interface, uint32_t version) {
    // Binding is deferred to after_connect where we have the registry.
    (void)name; (void)interface; (void)version;
}

void LayerShell::after_connect(WaylandConnection* conn) {
    if (layer_shell_) return;
    layer_shell_ = static_cast<zwlr_layer_shell_v1*>(
        conn->bind_global("zwlr_layer_shell_v1", 1, &zwlr_layer_shell_v1_interface));
    if (layer_shell_) spdlog::info("bound zwlr_layer_shell_v1");
    else spdlog::warn("zwlr_layer_shell_v1 not available");
}

} // namespace notch::wayland
