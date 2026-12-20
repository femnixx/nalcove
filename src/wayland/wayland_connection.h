#pragma once

#include <wayland-client.h>
#include <poll.h>
#include <unordered_map>
#include <string>
#include <memory>
#include <vector>
#include "wayland/poll_source.h"

namespace notch::wayland {

class WaylandExtension;

class WaylandConnection : public PollSource {
public:
    explicit WaylandConnection(const std::string& display_name = "");
    ~WaylandConnection();

    bool connect();
    void disconnect();
    bool is_connected() const { return display_ != nullptr; }

    int fd() const override;
    short events() const override { return POLLIN; }
    bool dispatch(short revents) override;

    void roundtrip();
    void flush();

    wl_display* display() const { return display_; }
    wl_registry* registry() const { return registry_; }

    template <typename T>
    T* extension() {
        auto it = extensions_.find(T::extension_id());
        return it != extensions_.end() ? static_cast<T*>(it->second.get()) : nullptr;
    }

    template <typename T>
    void register_extension(std::unique_ptr<T> ext) {
        extensions_[T::extension_id()] = std::move(ext);
    }

    void* bind_global(const std::string& interface, uint32_t version, const wl_interface* wl_iface);

    // Registry callbacks (public so the listener struct can reference them)
    static void registry_global(void* data, struct wl_registry* registry,
                                uint32_t name, const char* interface, uint32_t version);
    static void registry_global_remove(void* data, struct wl_registry* registry, uint32_t name);

private:
    wl_display* display_ = nullptr;
    wl_registry* registry_ = nullptr;
    // interface name -> (global name, version)
    std::unordered_map<std::string, std::pair<uint32_t, uint32_t>> globals_;
    std::unordered_map<std::string, std::unique_ptr<WaylandExtension>> extensions_;
    bool connected_ = false;
};

class WaylandExtension {
public:
    virtual ~WaylandExtension() = default;
    static const char* extension_id() { return "base"; }
    virtual void on_global(uint32_t name, const char* interface, uint32_t version) {}
    virtual void after_connect(WaylandConnection* conn) {}
};

} // namespace notch::wayland
