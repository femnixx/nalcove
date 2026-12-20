#include "box.h"

namespace notch::ui::controls {

void Box::render(notch::render::RenderBackend* backend) {
    backend->draw_rounded_rect(x, y, w, h, radius, fill.r, fill.g, fill.b, fill.a);
    if (border_width > 0) {
        backend->draw_rounded_rect(x - border_width, y - border_width,
                                   w + border_width * 2, h + border_width * 2,
                                   radius + border_width,
                                   border.r, border.g, border.b, border.a);
    }
}

} // namespace notch::ui::controls
