#pragma once

#include "node.h"

namespace notch::scene {

class InputArea : public Node {
public:
    using Ptr = std::shared_ptr<InputArea>;
    using Weak = std::weak_ptr<InputArea>;

    static Ptr create() { return std::shared_ptr<InputArea>(new InputArea()); }

    // Buttons this area accepts (bitmask)
    void set_accepted_buttons(unsigned mask) { accepted_buttons_ = mask; }
    unsigned accepted_buttons() const { return accepted_buttons_; }

    // Callbacks
    std::function<void(bool)> on_hover;
    std::function<void(unsigned, float, float)> on_button;   // button, x, y
    std::function<void(float, float)> on_motion;             // x, y
    std::function<void(float, float)> on_scroll;             // dx, dy

    bool hovered() const { return hovered_; }

private:
    InputArea() = default;
    unsigned accepted_buttons_ = 0;
    bool hovered_ = false;
};

} // namespace notch::scene
