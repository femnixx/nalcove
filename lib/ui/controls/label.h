#pragma once

#include <string>
#include <memory>
#include <render/render_backend.h>
#include <render/texture_manager.h>
#include <ui/palette.h>
#include <ui/glyph_registry.h>
#include <pango/pangocairo.h>

namespace notch::ui::controls {

class Label {
public:
    float x = 0, y = 0;
    float wrap_width = 0;
    std::string text;
    float pixel_size = 12;
    Color color = theme.text;
    bool bold = false;
    std::string font_family;
    bool ellipsize = false;

    notch::render::TextureId tex_id{};
    int tex_w = 0, tex_h = 0;

    void render(notch::render::RenderBackend* backend, notch::render::TextureManager* tex_mgr);
    void measure(float& out_w, float& out_h);

private:
    void ensure_texture(notch::render::TextureManager* tex_mgr);
};

} // namespace notch::ui::controls
