#pragma once

#include <vector>
#include <memory>
#include <functional>
#include <string>
#include "util/simple_math.h"

namespace notch::scene {

class InputDispatcher;

class Node : public std::enable_shared_from_this<Node> {
public:
    using Ptr = std::shared_ptr<Node>;
    using Weak = std::weak_ptr<Node>;

    Node();
    virtual ~Node();

    // Transform / geometry
    void set_position(float x, float y);
    void set_size(float w, float h);
    void set_origin(float x, float y);  // pivot
    void set_scale(float sx, float sy);
    void set_rotation(float radians);

    float x() const { return x_; }
    float y() const { return y_; }
    float width() const { return w_; }
    float height() const { return h_; }

    // Hierarchy
    void add_child(Ptr child);
    void remove_child(Ptr child);
    void clear_children();
    const std::vector<Ptr>& children() const { return children_; }
    Node* parent() const { return parent_.lock().get(); }

    // State
    void set_visible(bool v);
    bool visible() const { return visible_; }
    void set_opacity(float o);
    float opacity() const { return opacity_; }

    // Lifecycle
    virtual void update(float dt);
    virtual void layout();
    virtual void render(class RenderBackend* backend);

    // Hit test: returns the deepest node that accepts input at local (x,y)
    virtual Node* hit_test(float local_x, float local_y);

protected:
    float x_ = 0, y_ = 0;
    float w_ = 0, h_ = 0;
    float ox_ = 0, oy_ = 0;  // origin/pivot
    float sx_ = 1, sy_ = 1;
    float rotation_ = 0;
    bool visible_ = true;
    float opacity_ = 1.0f;

    std::vector<Ptr> children_;
    Weak parent_;
    bool dirty_ = true;
};

} // namespace notch::scene
