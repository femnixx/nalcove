#include "box.h"

namespace notch::ui::controls {

void Box::render(notch::render::RenderBackend* backend) {
    if (border_width > 0) {
        // Draw the border as a ring: an outer rect in the border color, then the
        // fill rect inset by border_width on top. (Drawing the border as a larger
        // opaque rect over the fill would hide the fill entirely.)
        backend->draw_rounded_rect(x - border_width, y - border_width,
                                   w + border_width * 2, h + border_width * 2,
                                   radius + border_width,
                                   border.r, border.g, border.b, border.a);
        backend->draw_rounded_rect(x, y, w, h, radius,
                                   fill.r, fill.g, fill.b, fill.a);
    } else {
        backend->draw_rounded_rect(x, y, w, h, radius,
                                   fill.r, fill.g, fill.b, fill.a);
    }
}

} // namespace notch::ui::controls
