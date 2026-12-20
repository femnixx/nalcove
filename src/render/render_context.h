#pragma once

#include <EGL/egl.h>
#include <GLES2/gl2.h>
#include <wayland-client.h>
#include <wayland-egl.h>

namespace notch::render {

class RenderContext {
public:
    RenderContext();
    ~RenderContext();

    bool initialize(struct wl_display* display);
    void make_current();
    void clear_current();
    bool swap_buffers();

    EGLDisplay egl_display() const { return egl_display_; }
    EGLContext egl_context() const { return egl_context_; }
    EGLSurface egl_surface() const { return egl_surface_; }

    bool create_window_surface(struct wl_surface* surface, int width, int height);
    bool resize_window_surface(int width, int height);
    void destroy_window_surface();
    int width() const { return width_; }
    int height() const { return height_; }

private:
    EGLDisplay egl_display_ = EGL_NO_DISPLAY;
    EGLConfig egl_config_ = nullptr;
    EGLContext egl_context_ = EGL_NO_CONTEXT;
    EGLSurface egl_surface_ = EGL_NO_SURFACE;
    struct wl_egl_window* egl_window_ = nullptr;
    struct wl_surface* wl_surface_ = nullptr;
    int width_ = 0;
    int height_ = 0;
};

} // namespace notch::render
