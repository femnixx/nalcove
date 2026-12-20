#include "xdg_toplevel.h"
#include <spdlog/spdlog.h>

static const struct xdg_surface_listener xdg_surface_listener = {
    notch::shell::XdgToplevel::xdg_surface_configure,
};

static const struct xdg_toplevel_listener xdg_toplevel_listener = {
    notch::shell::XdgToplevel::xdg_toplevel_configure,
    notch::shell::XdgToplevel::xdg_toplevel_close,
};

namespace notch::shell {

XdgToplevel::XdgToplevel(wayland::ShellWayland* sw) : sw_(sw) {
    if (sw_ && sw_->compositor()) {
        surface_ = wl_compositor_create_surface(sw_->compositor());
    }
}

XdgToplevel::~XdgToplevel() {
    destroy();
}

bool XdgToplevel::create(uint32_t width, uint32_t height, const std::string& title) {
    if (!surface_ || !sw_->xdg_wm_base()) return false;

    width_ = width;
    height_ = height;

    xdg_surface_ = xdg_wm_base_get_xdg_surface(sw_->xdg_wm_base(), surface_);
    xdg_surface_add_listener(xdg_surface_, &xdg_surface_listener, this);

    toplevel_ = xdg_surface_get_toplevel(xdg_surface_);
    xdg_toplevel_add_listener(toplevel_, &xdg_toplevel_listener, this);
    xdg_toplevel_set_title(toplevel_, title.c_str());
    xdg_toplevel_set_min_size(toplevel_, width, height);

    wl_surface_commit(surface_);
    return true;
}

void XdgToplevel::commit() {
    if (surface_) wl_surface_commit(surface_);
}

void XdgToplevel::destroy() {
    if (toplevel_) { xdg_toplevel_destroy(toplevel_); toplevel_ = nullptr; }
    if (xdg_surface_) { xdg_surface_destroy(xdg_surface_); xdg_surface_ = nullptr; }
    if (surface_) { wl_surface_destroy(surface_); surface_ = nullptr; }
}

void XdgToplevel::xdg_surface_configure(void* data, struct xdg_surface* surf, uint32_t serial) {
    auto* self = static_cast<XdgToplevel*>(data);
    xdg_surface_ack_configure(surf, serial);
}

void XdgToplevel::xdg_toplevel_configure(void* data, struct xdg_toplevel* tl,
                                          int32_t w, int32_t h, struct wl_array* states) {
    auto* self = static_cast<XdgToplevel*>(data);
    (void)tl; (void)states;
    if (w > 0 && h > 0) {
        self->width_ = (uint32_t)w;
        self->height_ = (uint32_t)h;
    }
    self->configured_ = true;
    if (self->configure_cb_) self->configure_cb_(self->width_, self->height_);
}

void XdgToplevel::xdg_toplevel_close(void* data, struct xdg_toplevel* tl) {
    auto* self = static_cast<XdgToplevel*>(data);
    self->toplevel_ = nullptr;
    if (self->close_cb_) self->close_cb_();
}

} // namespace notch::shell
