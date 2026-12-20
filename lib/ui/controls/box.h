#pragma once

#include <render/render_backend.h>
#include <ui/palette.h>

namespace notch::ui::controls {

class Box {
public:
    float x = 0, y = 0, w = 0, h = 0;
    float radius = 0;
    Color fill = theme.surface;
    Color border = {};
    float border_width = 0;

    void render(notch::render::RenderBackend* backend);
};

} // namespace notch::ui::controls
