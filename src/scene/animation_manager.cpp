#include "animation_manager.h"

namespace notch::scene {

AnimationManager& AnimationManager::instance() {
    static AnimationManager inst;
    return inst;
}

void AnimationManager::update(float dt) {
    for (auto& s : springs_) s.update(dt);
}

Spring& AnimationManager::add_spring(float* value, float target,
                                      float spring, float damping, float mass) {
    springs_.emplace_back();
    auto& s = springs_.back();
    s.value = value;
    s.target = target;
    s.spring = spring;
    s.damping = damping;
    s.mass = mass;
    s.epsilon = 1.0f;
    s.active = true;
    return s;
}

} // namespace notch::scene
