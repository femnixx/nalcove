#include "wayland_connection.h"
#include <spdlog/spdlog.h>
#include <cstring>

namespace notch::wayland {

static const struct wl_registry_listener registry_listener = {
    WaylandConnection::registry_global,
    WaylandConnection::registry_global_remove,
};

WaylandConnection::WaylandConnection(const std::string& display_name) {
    (void)display_name;
}

WaylandConnection::~WaylandConnection() {
    disconnect();
}

bool WaylandConnection::connect() {
    display_ = wl_display_connect(nullptr);
    if (!display_) {
        spdlog::error("failed to connect to Wayland display");
        return false;
    }
    registry_ = wl_display_get_registry(display_);
    wl_registry_add_listener(registry_, &registry_listener, this);
    wl_display_roundtrip(display_);
    connected_ = true;

    for (auto& [id, ext] : extensions_) {
        ext->after_connect(this);
    }
    spdlog::info("connected to Wayland display");
    return true;
}

void WaylandConnection::disconnect() {
    if (registry_) { wl_registry_destroy(registry_); registry_ = nullptr; }
    if (display_) { wl_display_disconnect(display_); display_ = nullptr; }
    connected_ = false;
    globals_.clear();
}

int WaylandConnection::fd() const {
    return display_ ? wl_display_get_fd(display_) : -1;
}

bool WaylandConnection::dispatch(short revents) {
    if (!display_) return false;
    if (revents & (POLLERR | POLLHUP)) return false;
    int ret = wl_display_dispatch(display_);
    return ret >= 0;
}

void WaylandConnection::roundtrip() {
    if (display_) wl_display_roundtrip(display_);
}

void WaylandConnection::flush() {
    if (display_) wl_display_flush(display_);
}

void* WaylandConnection::bind_global(const std::string& interface, uint32_t version, const wl_interface* wl_iface) {
    auto it = globals_.find(interface);
    if (it == globals_.end()) return nullptr;
    uint32_t name = it->second.first;
    uint32_t ver = std::min(version, it->second.second);
    void* proxy = wl_registry_bind(registry_, name, wl_iface, ver);
    spdlog::debug("bound global {} version {}", interface, ver);
    return proxy;
}

void WaylandConnection::registry_global(void* data, struct wl_registry* registry,
                                        uint32_t name, const char* interface, uint32_t version) {
    auto* self = static_cast<WaylandConnection*>(data);
    self->globals_[std::string(interface)] = {name, version};
    spdlog::debug("global: {} v{} name {}", interface, version, name);
    for (auto& [id, ext] : self->extensions_) {
        ext->on_global(name, interface, version);
    }
}

void WaylandConnection::registry_global_remove(void* data, struct wl_registry* registry, uint32_t name) {
    auto* self = static_cast<WaylandConnection*>(data);
    for (auto& [iface, val] : self->globals_) {
        if (val.first == name) {
            self->globals_.erase(iface);
            break;
        }
    }
}

} // namespace notch::wayland
