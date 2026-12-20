#pragma once

#include <functional>
#include <string>
#include "box.h"
#include "label.h"

namespace notch::ui::controls {

class Button {
public:
    float x = 0, y = 0, w = 0, h = 0;
    float radius = 8;
    std::string label;
    float pixel_size = 11;
    bool pressed = false;
    bool hovered = false;
    Color bg = theme.cardInner;
    Color bg_pressed = theme.chipActiveBg;
    Color bg_hover = {};
    Color border = theme.cardBorder;
    float border_width = 1;
    Color text_color = theme.text;
    Color icon_color = {};
    std::function<void()> on_click;

    void render(notch::render::RenderBackend* backend, notch::render::TextureManager* tex_mgr);
    void set_label(const std::string& text);
    bool hit(float px, float py) const { return px >= x && px <= x + w && py >= y && py <= y + h; }
};

} // namespace notch::ui::controls
