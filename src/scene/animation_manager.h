#pragma once

#include <cmath>
#include <vector>

namespace notch::scene {

struct Spring {
    float* value = nullptr;
    float target = 0.0f;
    float velocity = 0.0f;
    float spring = 4.0f;
    float damping = 0.3f;
    float mass = 1.0f;
    float epsilon = 1.0f;
    bool active = true;

    void update(float dt) {
        if (!active || !value) return;
        if (std::abs(*value - target) < epsilon && std::abs(velocity) < epsilon) {
            *value = target;
            active = false;
            return;
        }
        float force = -(*value - target) * spring - velocity * damping;
        float accel = force / mass;
        velocity += accel * dt;
        *value += velocity * dt;
        if (std::abs(*value - target) < epsilon && std::abs(velocity) < epsilon) {
            *value = target;
            velocity = 0;
            active = false;
        }
    }
};

class AnimationManager {
public:
    static AnimationManager& instance();

    void update(float dt);
    Spring& add_spring(float* value, float target,
                       float spring = 4.0f, float damping = 0.3f, float mass = 1.0f);

private:
    AnimationManager() = default;
    std::vector<Spring> springs_;
};

} // namespace notch::scene
