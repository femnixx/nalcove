#include "input_dispatcher.h"

namespace notch::scene {

InputDispatcher::InputDispatcher() = default;
InputDispatcher::~InputDispatcher() = default;

void InputDispatcher::set_root(Node::Ptr root) { root_ = std::move(root); }

void InputDispatcher::pointer_enter(uint32_t serial) { (void)serial; }
void InputDispatcher::pointer_leave() {
    if (hovered_) hovered_ = nullptr;
}
void InputDispatcher::pointer_motion(float sx, float sy) {
    if (!root_) return;
    Node* hit = hit_test(sx, sy);
    if (hit != hovered_) {
        if (hovered_) {
            auto* area = dynamic_cast<InputArea*>(hovered_);
            if (area && area->on_hover) area->on_hover(false);
        }
        hovered_ = hit;
        if (hovered_) {
            auto* area = dynamic_cast<InputArea*>(hovered_);
            if (area && area->on_hover) area->on_hover(true);
        }
    }
    if (hovered_) {
        auto* area = dynamic_cast<InputArea*>(hovered_);
        if (area && area->on_motion) area->on_motion(sx - hovered_->x(), sy - hovered_->y());
    }
}
void InputDispatcher::pointer_button(unsigned button, float x, float y, bool pressed) {
    if (!hovered_) return;
    auto* area = dynamic_cast<InputArea*>(hovered_);
    if (!area) return;
    if (!pressed) {
        if (area->on_button) area->on_button(button, x - hovered_->x(), y - hovered_->y());
    }
}
void InputDispatcher::pointer_scroll(float dx, float dy) {
    if (hovered_) {
        auto* area = dynamic_cast<InputArea*>(hovered_);
        if (area && area->on_scroll) area->on_scroll(dx, dy);
    }
}
void InputDispatcher::pointer_down(unsigned button, float x, float y) {
    (void)button; (void)x; (void)y;
}
void InputDispatcher::pointer_up(unsigned button, float x, float y) {
    (void)button; (void)x; (void)y;
}

Node* InputDispatcher::hit_test(float x, float y) {
    if (!root_) return nullptr;
    return root_->hit_test(x, y);
}

} // namespace notch::scene
