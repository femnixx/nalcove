#pragma once

#include <functional>
#include "box.h"

namespace notch::ui::controls {

class Slider {
public:
    float x = 0, y = 0, w = 0, h = 0;
    float track_h = 5;
    float handle_w = 13, handle_h = 13;
    float from = 0, to = 100;
    float value = 50;
    Color track_color = {};
    Color track_fill = theme.accent;
    Color handle_color = theme.sliderHandle;
    bool pressed = false;
    bool hovered = false;
    std::function<void(float)> on_changed;
    std::function<void(float)> on_commit;

    void render(notch::render::RenderBackend* backend);
    float visual_position() const { return (value - from) / (to - from); }
    void set_value_from_position(float pos) { value = from + pos * (to - from); if (value < from) value = from; if (value > to) value = to; }
    bool hit(float px, float py) const { return px >= x && px <= x + w && py >= y && py <= y + h; }
};

} // namespace notch::ui::controls
