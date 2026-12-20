#include "texture_manager.h"

namespace notch::render {

TextureId TextureManager::load_rgba(int w, int h, const uint8_t* data) {
    return backend_->create_texture(w, h, data);
}

void TextureManager::reload(TextureId tex, int w, int h, const uint8_t* data) {
    backend_->update_texture(tex, w, h, data);
}

void TextureManager::release(TextureId tex) {
    backend_->destroy_texture(tex);
}

} // namespace notch::render
