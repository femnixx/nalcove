#pragma once

#include <string>

namespace notch::ui {

struct Geometry {
    float radiusExpanded = 20;
    float radiusCollapsed = 16;
    float pillW = 290;
    float pillH = 38;
    float peekW = 495;
    float peekH = 158;
    float expandedW = 1040;
    float expandedH = 295;
    float headerH = 44;
    float tabChipH = 30;
    float spring = 4.0f;
    float damping = 0.3f;
    float mass = 1.0f;
    int hoverGrace = 220;
};

extern Geometry geom;

struct Fonts {
    std::string uiFont = "Cantarell";
    std::string iconFont = "FontAwesome";
};

extern Fonts fonts;

} // namespace notch::ui
