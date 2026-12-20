#pragma once

#include <wayland-client.h>
#include <protocols/xdg-shell-client-protocol.h>
#include <string>
#include <functional>
#include "wayland/shell_wayland.h"

namespace notch::shell {

class XdgToplevel {
public:
    XdgToplevel(wayland::ShellWayland* sw);
    ~XdgToplevel();

    bool create(uint32_t width, uint32_t height, const std::string& title);

    struct wl_surface* surface() const { return surface_; }
    struct xdg_surface* xdg_surface() const { return xdg_surface_; }
    struct xdg_toplevel* toplevel() const { return toplevel_; }

    uint32_t width() const { return width_; }
    uint32_t height() const { return height_; }
    bool configured() const { return configured_; }

    using ConfigureCb = std::function<void(uint32_t w, uint32_t h)>;
    using CloseCb = std::function<void()>;

    void set_configure_cb(ConfigureCb cb) { configure_cb_ = std::move(cb); }
    void set_close_cb(CloseCb cb) { close_cb_ = std::move(cb); }

    void commit();
    void destroy();

    // Wayland callbacks (public for listener structs)
    static void xdg_surface_configure(void* data, struct xdg_surface* surf, uint32_t serial);
    static void xdg_toplevel_configure(void* data, struct xdg_toplevel* tl,
                                        int32_t w, int32_t h, struct wl_array* states);
    static void xdg_toplevel_close(void* data, struct xdg_toplevel* tl);

private:
    wayland::ShellWayland* sw_ = nullptr;
    struct wl_surface* surface_ = nullptr;
    struct xdg_surface* xdg_surface_ = nullptr;
    struct xdg_toplevel* toplevel_ = nullptr;

    uint32_t width_ = 0;
    uint32_t height_ = 0;
    bool configured_ = false;

    ConfigureCb configure_cb_;
    CloseCb close_cb_;
};

} // namespace notch::shell
