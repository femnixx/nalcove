#include "label.h"
#include <ui/style.h>
#include <cmath>
#include <cstring>
#include <vector>
#include <spdlog/spdlog.h>

namespace notch::ui::controls {

using namespace notch::ui;

void Label::ensure_texture(notch::render::TextureManager* tex_mgr) {
    if (text.empty()) return;
    if (!tex_mgr) return;

    PangoFontMap* font_map = pango_cairo_font_map_get_default();
    PangoContext* ctx = pango_font_map_create_context(font_map);
    PangoLayout* layout = pango_layout_new(ctx);
    pango_layout_set_text(layout, text.c_str(), -1);

    PangoFontDescription* desc = pango_font_description_from_string(font_family.empty() ? notch::ui::fonts.uiFont.c_str() : font_family.c_str());
    if (bold) pango_font_description_set_weight(desc, PANGO_WEIGHT_BOLD);
    pango_font_description_set_size(desc, (int)(pixel_size * PANGO_SCALE));
    pango_layout_set_font_description(layout, desc);
    pango_font_description_free(desc);

    if (wrap_width > 0) {
        pango_layout_set_wrap(layout, PANGO_WRAP_WORD);
        pango_layout_set_width(layout, (int)(wrap_width * PANGO_SCALE));
    } else {
        pango_layout_set_wrap(layout, PANGO_WRAP_CHAR);
    }
    if (ellipsize) pango_layout_set_ellipsize(layout, PANGO_ELLIPSIZE_END);

    int layout_w, layout_h;
    pango_layout_get_size(layout, &layout_w, &layout_h);
    tex_w = std::max(1, (int)std::ceil(layout_w / (float)PANGO_SCALE));
    tex_h = std::max(1, (int)std::ceil(layout_h / (float)PANGO_SCALE));

    cairo_surface_t* surface = cairo_image_surface_create(CAIRO_FORMAT_ARGB32, tex_w, tex_h);
    cairo_t* cr = cairo_create(surface);
    cairo_set_source_rgba(cr, 0, 0, 0, 0);
    cairo_set_operator(cr, CAIRO_OPERATOR_SOURCE);
    cairo_paint(cr);
    cairo_move_to(cr, 0, 0);
    cairo_set_source_rgba(cr, color.r, color.g, color.b, color.a);
    pango_cairo_show_layout(cr, layout);
    cairo_destroy(cr);

    unsigned char* data = cairo_image_surface_get_data(surface);
    int stride = cairo_image_surface_get_stride(surface);
    std::vector<unsigned char> rgba(tex_w * tex_h * 4);
    for (int y = 0; y < tex_h; ++y) {
        for (int x = 0; x < tex_w; ++x) {
            unsigned char* src = data + y * stride + x * 4;
            unsigned char* dst = &rgba[(y * tex_w + x) * 4];
            dst[0] = src[2];
            dst[1] = src[1];
            dst[2] = src[0];
            dst[3] = src[3];
        }
    }
    cairo_surface_destroy(surface);
    g_object_unref(layout);
    g_object_unref(ctx);

    tex_id = tex_mgr->load_rgba(tex_w, tex_h, rgba.data());
}

void Label::render(notch::render::RenderBackend* backend, notch::render::TextureManager* tex_mgr) {
    if (text.empty()) return;
    ensure_texture(tex_mgr);
    if (!tex_id.valid()) return;
    backend->draw_texture(tex_id, x, y, tex_w, tex_h, color.r, color.g, color.b, color.a);
}

void Label::measure(float& out_w, float& out_h) {
    PangoFontMap* font_map = pango_cairo_font_map_get_default();
    PangoContext* ctx = pango_font_map_create_context(font_map);
    PangoLayout* layout = pango_layout_new(ctx);
    pango_layout_set_text(layout, text.c_str(), -1);
    PangoFontDescription* desc = pango_font_description_from_string(font_family.empty() ? notch::ui::fonts.uiFont.c_str() : font_family.c_str());
    if (bold) pango_font_description_set_weight(desc, PANGO_WEIGHT_BOLD);
    pango_font_description_set_size(desc, (int)(pixel_size * PANGO_SCALE));
    pango_layout_set_font_description(layout, desc);
    pango_font_description_free(desc);
    if (wrap_width > 0) {
        pango_layout_set_wrap(layout, PANGO_WRAP_WORD);
        pango_layout_set_width(layout, (int)(wrap_width * PANGO_SCALE));
    }
    int lw, lh;
    pango_layout_get_size(layout, &lw, &lh);
    out_w = std::ceil(lw / (float)PANGO_SCALE);
    out_h = std::ceil(lh / (float)PANGO_SCALE);
    g_object_unref(layout);
    g_object_unref(ctx);
}

} // namespace notch::ui::controls
