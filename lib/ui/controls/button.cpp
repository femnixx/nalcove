#include "button.h"

namespace notch::ui::controls {

void Button::render(notch::render::RenderBackend* backend, notch::render::TextureManager* tex_mgr) {
    Color bg_col = pressed ? bg_pressed : (hovered && bg_hover.a > 0 ? bg_hover : bg);
    Box bx;
    bx.x = x; bx.y = y; bx.w = w; bx.h = h;
    bx.radius = radius;
    bx.fill = bg_col;
    bx.border = border;
    bx.border_width = border_width;
    bx.render(backend);

    if (!label.empty()) {
        Label lb;
        lb.text = label;
        lb.pixel_size = pixel_size;
        lb.color = text_color;
        float tw, th;
        lb.measure(tw, th);
        lb.x = x + (w - tw) / 2;
        lb.y = y + (h - th) / 2;
        lb.render(backend, tex_mgr);
    }
}

void Button::set_label(const std::string& text) { label = text; }

} // namespace notch::ui::controls
