#include "render_context.h"
#include <spdlog/spdlog.h>
#include <cstring>

namespace notch::render {

RenderContext::RenderContext() = default;

RenderContext::~RenderContext() {
    destroy_window_surface();
    if (egl_context_ != EGL_NO_CONTEXT) eglDestroyContext(egl_display_, egl_context_);
    if (egl_display_ != EGL_NO_DISPLAY) eglTerminate(egl_display_);
}

bool RenderContext::initialize(struct wl_display* display) {
    egl_display_ = eglGetDisplay(display);
    if (egl_display_ == EGL_NO_DISPLAY) {
        spdlog::error("eglGetDisplay failed");
        return false;
    }
    EGLint major, minor;
    if (!eglInitialize(egl_display_, &major, &minor)) {
        spdlog::error("eglInitialize failed");
        return false;
    }
    spdlog::info("EGL {}.{}", major, minor);

    const EGLint config_attrs[] = {
        EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
        EGL_RENDERABLE_TYPE, EGL_OPENGL_ES2_BIT,
        EGL_RED_SIZE, 8, EGL_GREEN_SIZE, 8, EGL_BLUE_SIZE, 8, EGL_ALPHA_SIZE, 8,
        EGL_NONE
    };
    EGLint num_configs = 0;
    if (!eglChooseConfig(egl_display_, config_attrs, &egl_config_, 1, &num_configs) || num_configs == 0) {
        spdlog::error("eglChooseConfig failed");
        return false;
    }

    const EGLint ctx_attrs[] = { EGL_CONTEXT_CLIENT_VERSION, 2, EGL_NONE };
    egl_context_ = eglCreateContext(egl_display_, egl_config_, EGL_NO_CONTEXT, ctx_attrs);
    if (egl_context_ == EGL_NO_CONTEXT) {
        spdlog::error("eglCreateContext failed");
        return false;
    }
    return true;
}

void RenderContext::make_current() {
    if (egl_display_ != EGL_NO_DISPLAY && egl_context_ != EGL_NO_CONTEXT) {
        eglMakeCurrent(egl_display_, egl_surface_, egl_surface_, egl_context_);
    }
}

void RenderContext::clear_current() {
    if (egl_display_ != EGL_NO_DISPLAY) eglMakeCurrent(egl_display_, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
}

bool RenderContext::swap_buffers() {
    if (egl_display_ == EGL_NO_DISPLAY || egl_surface_ == EGL_NO_SURFACE) {
        return false;
    }
    // Ensure the context is current with this surface right before presenting.
    eglMakeCurrent(egl_display_, egl_surface_, egl_surface_, egl_context_);
    if (eglSwapBuffers(egl_display_, egl_surface_) != EGL_TRUE) {
        spdlog::error("eglSwapBuffers failed (egl_error={})", eglGetError());
        return false;
    }
    return true;
}

bool RenderContext::create_window_surface(struct wl_surface* surface, int width, int height) {
    destroy_window_surface();
    wl_surface_ = surface;
    egl_window_ = wl_egl_window_create(surface, width, height);
    if (!egl_window_) {
        spdlog::error("wl_egl_window_create failed");
        return false;
    }
    egl_surface_ = eglCreateWindowSurface(egl_display_, egl_config_, (EGLNativeWindowType)egl_window_, nullptr);
    if (egl_surface_ == EGL_NO_SURFACE) {
        spdlog::error("eglCreateWindowSurface failed");
        wl_egl_window_destroy(egl_window_);
        egl_window_ = nullptr;
        return false;
    }
    width_ = width;
    height_ = height;
    eglMakeCurrent(egl_display_, egl_surface_, egl_surface_, egl_context_);
    return true;
}

void RenderContext::destroy_window_surface() {
    if (egl_surface_ != EGL_NO_SURFACE) {
        eglDestroySurface(egl_display_, egl_surface_);
        egl_surface_ = EGL_NO_SURFACE;
    }
    if (egl_window_) {
        wl_egl_window_destroy(egl_window_);
        egl_window_ = nullptr;
    }
    wl_surface_ = nullptr;
    width_ = 0;
    height_ = 0;
}

bool RenderContext::resize_window_surface(int width, int height) {
    if (!egl_window_ || width <= 0 || height <= 0) return false;
    wl_egl_window_resize(egl_window_, width, height, 0, 0);
    width_ = width;
    height_ = height;
    // Re-make current with the (possibly resized) surface.
    if (egl_display_ != EGL_NO_DISPLAY && egl_context_ != EGL_NO_CONTEXT) {
        eglMakeCurrent(egl_display_, egl_surface_, egl_surface_, egl_context_);
    }
    spdlog::debug("resized EGL window to {}x{}", width, height);
    return true;
}

} // namespace notch::render
