#include "slider.h"

namespace notch::ui::controls {

void Slider::render(notch::render::RenderBackend* backend) {
    Box track;
    track.x = x; track.y = y + h/2 - track_h/2;
    track.w = w; track.h = track_h;
    track.radius = track_h / 2;
    track.fill = track_color.a > 0 ? track_color : theme.sliderTrack;
    track.render(backend);

    float pos = visual_position();
    if (pos > 0) {
        Box fill;
        fill.x = x; fill.y = y + h/2 - track_h/2;
        fill.w = w * pos; fill.h = track_h;
        fill.radius = track_h / 2;
        fill.fill = track_fill;
        fill.render(backend);
    }

    float hx = x + (w - handle_w) * pos;
    Box handle;
    handle.x = hx; handle.y = y + h/2 - handle_h/2;
    handle.w = handle_w; handle.h = handle_h;
    handle.radius = handle_h / 2;
    handle.fill = handle_color;
    handle.render(backend);
}

} // namespace notch::ui::controls
