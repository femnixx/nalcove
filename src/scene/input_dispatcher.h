#pragma once

#include <cstdint>
#include <memory>
#include "scene/node.h"
#include "scene/input_area.h"

namespace notch::scene {

class InputDispatcher {
public:
    InputDispatcher();
    ~InputDispatcher();

    void set_root(Node::Ptr root);
    Node::Ptr root() const { return root_; }

    // Pointer events
    void pointer_enter(uint32_t serial);
    void pointer_leave();
    void pointer_motion(float sx, float sy);  // surface coords
    void pointer_button(unsigned button, float x, float y, bool pressed);
    void pointer_scroll(float dx, float dy);
    void pointer_down(unsigned button, float x, float y);
    void pointer_up(unsigned button, float x, float y);

    Node* hit_test(float x, float y);

private:
    Node::Ptr root_;
    Node* hovered_ = nullptr;
};

} // namespace notch::scene
