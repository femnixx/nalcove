#include "node.h"

namespace notch::scene {

Node::Node() = default;
Node::~Node() = default;

void Node::set_position(float x, float y) { x_ = x; y_ = y; dirty_ = true; }
void Node::set_size(float w, float h) { w_ = w; h_ = h; dirty_ = true; }
void Node::set_origin(float x, float y) { ox_ = x; oy_ = y; dirty_ = true; }
void Node::set_scale(float sx, float sy) { sx_ = sx; sy_ = sy; dirty_ = true; }
void Node::set_rotation(float radians) { rotation_ = radians; dirty_ = true; }

void Node::add_child(Ptr child) {
    if (child->parent_.lock()) {
        child->parent_.lock()->remove_child(child);
    }
    child->parent_ = weak_from_this();
    children_.push_back(child);
    dirty_ = true;
}

void Node::remove_child(Ptr child) {
    for (auto it = children_.begin(); it != children_.end(); ++it) {
        if (*it == child) {
            child->parent_.reset();
            children_.erase(it);
            dirty_ = true;
            return;
        }
    }
}

void Node::clear_children() {
    for (auto& c : children_) c->parent_.reset();
    children_.clear();
    dirty_ = true;
}

void Node::set_visible(bool v) { visible_ = v; }
void Node::set_opacity(float o) { opacity_ = o; }

void Node::update(float dt) {
    for (auto& c : children_) c->update(dt);
}

void Node::layout() {
    for (auto& c : children_) c->layout();
}

void Node::render(class RenderBackend* backend) {
    (void)backend;
    for (auto& c : children_) c->render(backend);
}

Node* Node::hit_test(float local_x, float local_y) {
    if (!visible_ || opacity_ <= 0) return nullptr;
    // Check children first (topmost = last in vector)
    for (auto it = children_.rbegin(); it != children_.rend(); ++it) {
        auto* hit = (*it)->hit_test(local_x - x_, local_y - y_);
        if (hit) return hit;
    }
    // Default: node itself if within bounds
    if (local_x >= 0 && local_x <= w_ && local_y >= 0 && local_y <= h_) return this;
    return nullptr;
}

} // namespace notch::scene
