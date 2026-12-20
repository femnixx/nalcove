#pragma once

#include <render/render_backend.h>
#include <string>
#include <unordered_map>
#include <memory>

namespace notch::render {

class TextureManager {
public:
    explicit TextureManager(RenderBackend* backend) : backend_(backend) {}

    TextureId load_rgba(int w, int h, const uint8_t* data);
    void reload(TextureId tex, int w, int h, const uint8_t* data);
    void release(TextureId tex);

private:
    RenderBackend* backend_ = nullptr;
};

} // namespace notch::render
