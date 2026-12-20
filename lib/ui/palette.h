#pragma once

#include <cstdint>

namespace notch::ui {

struct Color { float r, g, b, a; };

inline Color make_color(float r, float g, float b, float a = 1.0f) { return {r, g, b, a}; }
inline Color hex_color(uint32_t hex, float a = 1.0f) {
    return {((hex >> 16) & 0xFF) / 255.0f, ((hex >> 8) & 0xFF) / 255.0f, (hex & 0xFF) / 255.0f, a};
}

struct Palette {
    // Core palette (glossy macOS dark)
    Color obsidian   = hex_color(0x0C0C0F);
    Color surface    = hex_color(0x141418);
    Color surfaceLite= hex_color(0x1B1B20);
    Color rimLight   = hex_color(0x3A3A42);
    Color text       = hex_color(0xF2F2F5);
    Color textMuted  = hex_color(0xA1A1AA);
    Color textDim    = hex_color(0x72727A);
    Color accent     = hex_color(0xA78BFA);
    Color accentHover= hex_color(0xB79CFF);
    Color playGreen  = hex_color(0x34D399);
    Color warn       = hex_color(0xFB7185);
    Color glow       = hex_color(0xFFFFFF, 0.06f);
    Color shadow     = hex_color(0x000000, 0.45f);

    // NotchX header / pill chips
    Color chipActiveBg  = hex_color(0x2A2535);
    Color chipInactiveText = hex_color(0x9A9AA3);
    Color darkPill      = hex_color(0x1A1A1F);
    Color darkPillBorder= hex_color(0x34343C);
    Color cardBg        = hex_color(0x17171B);
    Color cardBorder    = hex_color(0x2D2D35);
    Color cardInner     = hex_color(0x1E1E23);
    Color controlBg     = hex_color(0x1D1D22);
    Color sliderTrack   = hex_color(0x34343C);
    Color sliderHandle  = hex_color(0xFFFFFF);
};

extern Palette theme;

} // namespace notch::ui
