#pragma once

#include <string>
#include <unordered_map>

namespace notch::ui {

class GlyphRegistry {
public:
    static GlyphRegistry& instance();

    // Resolve a named glyph to a UTF-8 string.
    std::string resolve(const std::string& name) const;

    // Register custom aliases (e.g. iconForTab mapping).
    void set(const std::string& name, const std::string& utf8);

private:
    GlyphRegistry();
    std::unordered_map<std::string, std::string> aliases_;
};

} // namespace notch::ui
