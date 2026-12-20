#pragma once

#include <memory>
#include <render/render_backend.h>

namespace notch::shell {

class Panel {
public:
    virtual ~Panel() = default;
    virtual void render(notch::render::RenderBackend* backend) = 0;
    virtual void layout(float x, float y, float w, float h) = 0;
};

} // namespace notch::shell
