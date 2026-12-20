#pragma once

#include <wayland-client.h>
#include <protocols/wlr-layer-shell-unstable-v1-client-protocol.h>
#include <string>
#include <functional>
#include "wayland/shell_wayland.h"

namespace notch::shell {

enum class Layer { Background, Bottom, Top, Overlay };

class LayerSurface {
public:
    LayerSurface(wayland::ShellWayland* sw);
    ~LayerSurface();

    // Configure a layer-shell surface anchored TOP, unanchored left/right so the
    // compositor centers it. exclusive_zone = -1 lets it float over windows.
    bool configure(struct wl_output* output, Layer layer, const std::string& namespace_,
                   uint32_t width, uint32_t height,
                   bool anchor_left, bool anchor_right, bool anchor_top, bool anchor_bottom,
                   int32_t exclusive_zone,
                   int32_t margin_top = 0, int32_t margin_right = 0,
                   int32_t margin_bottom = 0, int32_t margin_left = 0);

    struct wl_surface* surface() const { return surface_; }
    struct zwlr_layer_surface_v1* layer_surface() const { return layer_surface_; }

    uint32_t width() const { return width_; }
    uint32_t height() const { return height_; }
    bool configured() const { return configured_; }

    using ConfigureCb = std::function<void(uint32_t w, uint32_t h)>;
    using CloseCb = std::function<void()>;

    void set_configure_cb(ConfigureCb cb) { configure_cb_ = std::move(cb); }
    void set_close_cb(CloseCb cb) { close_cb_ = std::move(cb); }

    void commit();
    // Resize the existing layer surface (no recreate) and remember the size.
    void set_size(uint32_t width, uint32_t height);
    void destroy();

    // Wayland callbacks (public for listener structs)
    static void handle_configure(void* data, struct zwlr_layer_surface_v1* surf,
                                 uint32_t serial, uint32_t w, uint32_t h);
    static void handle_closed(void* data, struct zwlr_layer_surface_v1* surf);

    wayland::ShellWayland* sw_ = nullptr;
    struct wl_surface* surface_ = nullptr;
    struct zwlr_layer_surface_v1* layer_surface_ = nullptr;
    struct wl_output* output_ = nullptr;

    Layer layer_ = Layer::Top;
    uint32_t width_ = 0;
    uint32_t height_ = 0;
    bool configured_ = false;

    ConfigureCb configure_cb_;
    CloseCb close_cb_;
};

} // namespace notch::shell
