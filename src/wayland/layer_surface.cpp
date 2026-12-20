#include "layer_surface.h"
#include <spdlog/spdlog.h>

static const struct zwlr_layer_surface_v1_listener layer_surface_listener = {
    notch::shell::LayerSurface::handle_configure,
    notch::shell::LayerSurface::handle_closed,
};

namespace notch::shell {

LayerSurface::LayerSurface(wayland::ShellWayland* sw) : sw_(sw) {
    if (sw_ && sw_->compositor()) {
        surface_ = wl_compositor_create_surface(sw_->compositor());
    }
}

LayerSurface::~LayerSurface() {
    destroy();
}

bool LayerSurface::configure(struct wl_output* output, Layer layer, const std::string& namespace_,
                             uint32_t width, uint32_t height,
                             bool anchor_left, bool anchor_right, bool anchor_top, bool anchor_bottom,
                             int32_t exclusive_zone,
                             int32_t margin_top, int32_t margin_right,
                             int32_t margin_bottom, int32_t margin_left) {
    if (!surface_ || !sw_->layer_shell()) return false;

    // Destroy any previous layer surface before creating a new one (so
    // reconfiguring on state change doesn't stack surfaces).
    if (layer_surface_) {
        zwlr_layer_surface_v1_destroy(layer_surface_);
        layer_surface_ = nullptr;
    }

    width_ = width;
    height_ = height;
    layer_ = layer;
    output_ = output;

    uint32_t anchors = 0;
    if (anchor_left) anchors |= ZWLR_LAYER_SURFACE_V1_ANCHOR_LEFT;
    if (anchor_right) anchors |= ZWLR_LAYER_SURFACE_V1_ANCHOR_RIGHT;
    if (anchor_top) anchors |= ZWLR_LAYER_SURFACE_V1_ANCHOR_TOP;
    if (anchor_bottom) anchors |= ZWLR_LAYER_SURFACE_V1_ANCHOR_BOTTOM;

    uint32_t layer_val = ZWLR_LAYER_SHELL_V1_LAYER_TOP;
    switch (layer) {
        case Layer::Background: layer_val = ZWLR_LAYER_SHELL_V1_LAYER_BACKGROUND; break;
        case Layer::Bottom: layer_val = ZWLR_LAYER_SHELL_V1_LAYER_BOTTOM; break;
        case Layer::Top: layer_val = ZWLR_LAYER_SHELL_V1_LAYER_TOP; break;
        case Layer::Overlay: layer_val = ZWLR_LAYER_SHELL_V1_LAYER_OVERLAY; break;
    }

    layer_surface_ = zwlr_layer_shell_v1_get_layer_surface(
        sw_->layer_shell(), surface_, output, layer_val, namespace_.c_str());
    zwlr_layer_surface_v1_add_listener(layer_surface_, &layer_surface_listener, this);
    zwlr_layer_surface_v1_set_anchor(layer_surface_, anchors);
    zwlr_layer_surface_v1_set_exclusive_zone(layer_surface_, exclusive_zone);
    zwlr_layer_surface_v1_set_margin(layer_surface_, margin_top, margin_right, margin_bottom, margin_left);
    zwlr_layer_surface_v1_set_size(layer_surface_, width, height);

    spdlog::debug("LayerSurface::configure done");
    return true;
}

void LayerSurface::commit() {
    if (surface_) wl_surface_commit(surface_);
}

void LayerSurface::set_size(uint32_t width, uint32_t height) {
    if (!layer_surface_) return;
    width_ = width;
    height_ = height;
    zwlr_layer_surface_v1_set_size(layer_surface_, width, height);
    wl_surface_commit(surface_);
}

void LayerSurface::destroy() {
    if (layer_surface_) { zwlr_layer_surface_v1_destroy(layer_surface_); layer_surface_ = nullptr; }
    if (surface_) { wl_surface_destroy(surface_); surface_ = nullptr; }
}

void LayerSurface::handle_configure(void* data, struct zwlr_layer_surface_v1* surf,
                                    uint32_t serial, uint32_t w, uint32_t h) {
    auto* self = static_cast<LayerSurface*>(data);
    zwlr_layer_surface_v1_ack_configure(surf, serial);
    self->width_ = w;
    self->height_ = h;
    self->configured_ = true;
    if (self->configure_cb_) self->configure_cb_(w, h);
}

void LayerSurface::handle_closed(void* data, struct zwlr_layer_surface_v1* surf) {
    auto* self = static_cast<LayerSurface*>(data);
    self->layer_surface_ = nullptr;
    if (self->close_cb_) self->close_cb_();
}

} // namespace notch::shell
