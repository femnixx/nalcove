#pragma once

#include <memory>

namespace notch::shell {

class Widget {
public:
    virtual ~Widget() = default;
    virtual void create() = 0;
    virtual void layout() = 0;
    virtual void update() = 0;
};

} // namespace notch::shell
