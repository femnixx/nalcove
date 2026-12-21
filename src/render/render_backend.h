#pragma once

#include <EGL/egl.h>
#include <GLES2/gl2.h>
#include <string>
#include <unordered_map>
#include <cstdint>

namespace notch::render {

struct TextureId { uint32_t id = 0; bool valid() const { return id != 0; } };

struct RenderTarget { int width = 0; int height = 0; };

class RenderBackend {
public:
    explicit RenderBackend(EGLDisplay display);
    ~RenderBackend();

    void set_viewport(int w, int h);
    void clear(float r, float g, float b, float a);
    void enable_blend(bool enable);
    void set_scissor(int x, int y, int w, int h);

    // Draw a rounded rectangle with optional border.
    void draw_rounded_rect(float x, float y, float w, float h,
                           float radius, float r, float g, float b, float a,
                           float border_w = 0.0f, float br = 0, float bg = 0, float bb = 0, float ba = 0);

    // Draw a filled triangle (used for notch flare ears).
    void draw_triangle(float x1, float y1, float x2, float y2, float x3, float y3,
                       float r, float g, float b, float a);

    // Draw the notch body: a surface quad [x,x+w]x[y,y+h] containing the notch
    // body rect [bodyX, bodyX+bodyW]x[0,bodyH] (top corners u_rTop, bottom corners
    // u_rBot) plus outward quarter-circle flare ears (radius u_flare) at the top
    // corners, filled u_fill with a 1px u_border around the body. Matches
    // NotchShape.qml (square top, rounded bottom, concave flare ears).
    void draw_notch_body(float x, float y, float w, float h,
                         float bodyX, float bodyW, float bodyH,
                         float rTop, float rBot, float flare,
                         float r, float g, float b, float a);

    TextureId create_texture(int w, int h, const uint8_t* data);
    void update_texture(TextureId tex, int w, int h, const uint8_t* data);
    void destroy_texture(TextureId tex);

    void draw_texture(TextureId tex, float x, float y, float w, float h, float r, float g, float b, float a);

    void begin_frame();
    void end_frame();

private:
    EGLDisplay display_;
    GLuint program_ = 0;
    GLuint rect_program_ = 0;
    GLuint tex_program_ = 0;
    GLuint notch_program_ = 0;
    GLuint vbo_ = 0;
    int viewport_w_ = 0;
    int viewport_h_ = 0;

    GLuint compile_program(const char* vert, const char* frag);
    void ensure_programs();
};

} // namespace notch::render
