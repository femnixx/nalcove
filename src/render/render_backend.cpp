#include "render_backend.h"
#include <spdlog/spdlog.h>
#include <vector>
#include <cstring>

namespace notch::render {

static const char* RECT_VERT = R"(
attribute vec2 position;      // NDC (-1..1)
uniform vec2 u_rect;          // pixel size (w,h)
varying vec2 v_uv;            // 0..1
void main() {
    v_uv = position * 0.5 + 0.5;
    gl_Position = vec4(position, 0.0, 1.0);
}
)";

static const char* RECT_FRAG = R"(
precision highp float;
varying vec2 v_uv;
uniform vec2 u_rect;          // pixel size (w,h)
uniform vec2 u_origin;        // rect origin (x,y) in pixels
uniform float u_radius;
uniform vec4 u_color;
void main() {
    vec2 p = v_uv * u_rect + u_origin;   // absolute pixel coords
    vec2 wh = u_origin + u_rect * 0.5;   // absolute center
    vec2 q = abs(p - wh) - (wh - u_radius);
    float dist = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - u_radius;
    float a = smoothstep(0.0, 1.0, -dist);
    gl_FragColor = u_color * a;
}
)";

static const char* TEX_VERT = R"(
attribute vec2 position;      // NDC
attribute vec2 texcoord;      // 0..1
varying vec2 v_texcoord;
void main() {
    v_texcoord = texcoord;
    gl_Position = vec4(position, 0.0, 1.0);
}
)";

static const char* TEX_FRAG = R"(
precision mediump float;
varying vec2 v_texcoord;
uniform sampler2D u_tex;
uniform vec4 u_color;
void main() {
    vec4 t = texture2D(u_tex, v_texcoord);
    gl_FragColor = t * u_color;
}
)";

RenderBackend::RenderBackend(EGLDisplay display) : display_(display) {
    // GL resources created lazily on first frame (context must be current)
}

RenderBackend::~RenderBackend() {
    if (program_) glDeleteProgram(program_);
    if (rect_program_) glDeleteProgram(rect_program_);
    if (tex_program_) glDeleteProgram(tex_program_);
    if (vbo_) glDeleteBuffers(1, &vbo_);
}

void RenderBackend::ensure_programs() {
    if (rect_program_) return; // already compiled
    if (!rect_program_) rect_program_ = compile_program(RECT_VERT, RECT_FRAG);
    if (!tex_program_) tex_program_ = compile_program(TEX_VERT, TEX_FRAG);
    glGenBuffers(1, &vbo_);
}

GLuint RenderBackend::compile_program(const char* vert_src, const char* frag_src) {
    auto compile = [](GLenum type, const char* src) -> GLuint {
        GLuint shader = glCreateShader(type);
        glShaderSource(shader, 1, &src, nullptr);
        glCompileShader(shader);
        GLint ok = 0;
        glGetShaderiv(shader, GL_COMPILE_STATUS, &ok);
        if (!ok) {
            char log[1024];
            glGetShaderInfoLog(shader, sizeof(log), nullptr, log);
            spdlog::error("shader compile error: {}", log);
        }
        return shader;
    };
    GLuint vs = compile(GL_VERTEX_SHADER, vert_src);
    GLuint fs = compile(GL_FRAGMENT_SHADER, frag_src);
    GLuint prog = glCreateProgram();
    glAttachShader(prog, vs);
    glAttachShader(prog, fs);
    glLinkProgram(prog);
    GLint ok = 0;
    glGetProgramiv(prog, GL_LINK_STATUS, &ok);
    if (!ok) {
        char log[1024];
        glGetProgramInfoLog(prog, sizeof(log), nullptr, log);
        spdlog::error("program link error: {}", log);
    }
    glDeleteShader(vs);
    glDeleteShader(fs);
    return prog;
}

void RenderBackend::set_viewport(int w, int h) {
    viewport_w_ = w;
    viewport_h_ = h;
    glViewport(0, 0, w, h);
}

void RenderBackend::clear(float r, float g, float b, float a) {
    glClearColor(r, g, b, a);
    glClear(GL_COLOR_BUFFER_BIT);
}

void RenderBackend::enable_blend(bool enable) {
    if (enable) {
        glEnable(GL_BLEND);
        glBlendFunc(GL_ONE, GL_ONE_MINUS_SRC_ALPHA);
    } else {
        glDisable(GL_BLEND);
    }
}

void RenderBackend::set_scissor(int x, int y, int w, int h) {
    if (w <= 0 || h <= 0) {
        glDisable(GL_SCISSOR_TEST);  // properly disable instead of a 0x0 rect
        return;
    }
    glEnable(GL_SCISSOR_TEST);
    glScissor(x, y, w, h);
}

void RenderBackend::draw_rounded_rect(float x, float y, float w, float h,
                                      float radius, float r, float g, float b, float a,
                                      float border_w, float br, float bg, float bb, float ba) {
    glUseProgram(rect_program_);
    glEnableVertexAttribArray(0);
    glBindBuffer(GL_ARRAY_BUFFER, vbo_);

    // Convert to NDC
    float ndcx = 2.0f * x / viewport_w_ - 1.0f;
    float ndcy = 1.0f - 2.0f * y / viewport_h_;
    float ndcw = 2.0f * w / viewport_w_;
    float ndch = 2.0f * h / viewport_h_;

    float verts[] = {
        ndcx, ndcy,
        ndcx + ndcw, ndcy,
        ndcx, ndcy - ndch,
        ndcx + ndcw, ndcy - ndch,
    };
    glBufferData(GL_ARRAY_BUFFER, sizeof(verts), verts, GL_STREAM_DRAW);
    glVertexAttribPointer(0, 2, GL_FLOAT, GL_FALSE, 0, 0);

    GLint loc_rect = glGetUniformLocation(rect_program_, "u_rect");
    GLint loc_origin = glGetUniformLocation(rect_program_, "u_origin");
    GLint loc_radius = glGetUniformLocation(rect_program_, "u_radius");
    GLint loc_color = glGetUniformLocation(rect_program_, "u_color");
    glUniform2f(loc_rect, w, h);
    glUniform2f(loc_origin, x, y);
    glUniform1f(loc_radius, radius);
    glUniform4f(loc_color, r, g, b, a);

    glDrawArrays(GL_TRIANGLE_STRIP, 0, 4);
    glDisableVertexAttribArray(0);
}

namespace {
uint32_t nearest_pot(uint32_t v) {
    uint32_t p = 1;
    while (p < v) p <<= 1;
    return p;
}
}

TextureId RenderBackend::create_texture(int w, int h, const uint8_t* data) {
    GLuint tex = 0;
    glGenTextures(1, &tex);
    glBindTexture(GL_TEXTURE_2D, tex);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
    glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA, nearest_pot(w), nearest_pot(h), 0, GL_RGBA, GL_UNSIGNED_BYTE, data);
    glBindTexture(GL_TEXTURE_2D, 0);
    return TextureId{tex};
}

void RenderBackend::update_texture(TextureId tex, int w, int h, const uint8_t* data) {
    glBindTexture(GL_TEXTURE_2D, tex.id);
    glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA, nearest_pot(w), nearest_pot(h), 0, GL_RGBA, GL_UNSIGNED_BYTE, data);
    glBindTexture(GL_TEXTURE_2D, 0);
}

void RenderBackend::destroy_texture(TextureId tex) {
    if (tex.valid()) glDeleteTextures(1, &tex.id);
}

void RenderBackend::draw_texture(TextureId tex, float x, float y, float w, float h, float r, float g, float b, float a) {
    glUseProgram(tex_program_);
    glEnableVertexAttribArray(0);
    glEnableVertexAttribArray(1);
    glBindBuffer(GL_ARRAY_BUFFER, vbo_);

    float ndcx = 2.0f * x / viewport_w_ - 1.0f;
    float ndcy = 1.0f - 2.0f * y / viewport_h_;
    float ndcw = 2.0f * w / viewport_w_;
    float ndch = 2.0f * h / viewport_h_;

    float verts[] = {
        ndcx, ndcy, 0, 1,
        ndcx + ndcw, ndcy, 1, 1,
        ndcx, ndcy - ndch, 0, 0,
        ndcx + ndcw, ndcy - ndch, 1, 0,
    };
    glBufferData(GL_ARRAY_BUFFER, sizeof(verts), verts, GL_STREAM_DRAW);
    glVertexAttribPointer(0, 2, GL_FLOAT, GL_FALSE, 4 * sizeof(float), 0);
    glVertexAttribPointer(1, 2, GL_FLOAT, GL_FALSE, 4 * sizeof(float), (void*)(2 * sizeof(float)));

    glActiveTexture(GL_TEXTURE0);
    glBindTexture(GL_TEXTURE_2D, tex.id);
    GLint loc_tex = glGetUniformLocation(tex_program_, "u_tex");
    GLint loc_color = glGetUniformLocation(tex_program_, "u_color");
    glUniform1i(loc_tex, 0);
    glUniform4f(loc_color, r, g, b, a);

    glDrawArrays(GL_TRIANGLE_STRIP, 0, 4);
    glDisableVertexAttribArray(0);
    glDisableVertexAttribArray(1);
}

void RenderBackend::draw_triangle(float x1, float y1, float x2, float y2, float x3, float y3,
                                 float r, float g, float b, float a) {
    glUseProgram(rect_program_);
    glEnableVertexAttribArray(0);
    glBindBuffer(GL_ARRAY_BUFFER, vbo_);

    float ndcx1 = 2.0f * x1 / viewport_w_ - 1.0f;
    float ndcy1 = 1.0f - 2.0f * y1 / viewport_h_;
    float ndcx2 = 2.0f * x2 / viewport_w_ - 1.0f;
    float ndcy2 = 1.0f - 2.0f * y2 / viewport_h_;
    float ndcx3 = 2.0f * x3 / viewport_w_ - 1.0f;
    float ndcy3 = 1.0f - 2.0f * y3 / viewport_h_;

    float verts[] = { ndcx1, ndcy1, ndcx2, ndcy2, ndcx3, ndcy3 };
    glBufferData(GL_ARRAY_BUFFER, sizeof(verts), verts, GL_STREAM_DRAW);
    glVertexAttribPointer(0, 2, GL_FLOAT, GL_FALSE, 0, 0);

    GLint loc_color = glGetUniformLocation(rect_program_, "u_color");
    glUniform4f(loc_color, r, g, b, a);

    glDrawArrays(GL_TRIANGLES, 0, 3);
    glDisableVertexAttribArray(0);
}

void RenderBackend::draw_quarter_disc(float cx, float cy, float r, bool top_left,
                                     float rcol, float gcol, float bcol, float a) {
    // Fill a quarter-disc centered at (cx,cy). top_left=true fills the quadrant
    // down-right (x>cx, y>cy) [for a top-left notch corner]; false fills down-left.
    glUseProgram(rect_program_);
    glEnableVertexAttribArray(0);
    glBindBuffer(GL_ARRAY_BUFFER, vbo_);

    const int SEGS = 16;
    GLint loc_color = glGetUniformLocation(rect_program_, "u_color");
    glUniform4f(loc_color, rcol, gcol, bcol, a);
    glVertexAttribPointer(0, 2, GL_FLOAT, GL_FALSE, 0, 0);

    float cx0 = cx, cy0 = cy;
    for (int i = 0; i < SEGS; ++i) {
        float a0 = (float)i / SEGS;
        float a1 = (float)(i + 1) / SEGS;
        float x0, y0, x1, y1;
        if (top_left) {
            x0 = cx + r * a0; y0 = cy + r * a0;
            x1 = cx + r * a1; y1 = cy + r * a1;
        } else {
            x0 = cx - r * a0; y0 = cy + r * a0;
            x1 = cx - r * a1; y1 = cy + r * a1;
        }
        float p0x = 2.0f * cx0 / viewport_w_ - 1.0f, p0y = 1.0f - 2.0f * cy0 / viewport_h_;
        float p1x = 2.0f * x0 / viewport_w_ - 1.0f, p1y = 1.0f - 2.0f * y0 / viewport_h_;
        float p2x = 2.0f * x1 / viewport_w_ - 1.0f, p2y = 1.0f - 2.0f * y1 / viewport_h_;
        float verts[] = { p0x,p0y, p1x,p1y, p2x,p2y };
        glBufferData(GL_ARRAY_BUFFER, sizeof(verts), verts, GL_STREAM_DRAW);
        glVertexAttribPointer(0, 2, GL_FLOAT, GL_FALSE, 0, 0);
        glDrawArrays(GL_TRIANGLES, 0, 3);
    }
    glDisableVertexAttribArray(0);
}

void RenderBackend::begin_frame() {
    ensure_programs();
    glEnable(GL_BLEND);
    glBlendFunc(GL_ONE, GL_ONE_MINUS_SRC_ALPHA);
    glDisable(GL_SCISSOR_TEST);
}

void RenderBackend::end_frame() {
    glFlush();
}

} // namespace notch::render
