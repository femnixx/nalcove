#include "glyph_registry.h"

namespace notch::ui {

GlyphRegistry& GlyphRegistry::instance() {
    static GlyphRegistry inst;
    return inst;
}

GlyphRegistry::GlyphRegistry() {
    // Tab icons (from NotchXHeader.iconForTab)
    set("Home", "\uf015");
    set("Media", "\uf001");
    set("Shelf", "\uf07c");
    set("Settings", "\uf013");
    set("Notes", "\uf02d");
    set("Calendar", "\uf073");
    set("Audio", "\uf1de");
    set("Timer", "\uf017");
    set("Apps", "\uf00a");
    set("Wallpaper", "\uf03e");
    set("Clipboard", "\uf0ea");
    set("Network", "\uf1eb");
    set("Power", "\uf0e7");
    set("Notifs", "\uf0f3");
    set("Bluetooth", "\uf294");
    set("Weather", "\uf0c2");
    set("System", "\uf085");
    set("Monitor", "\uf108");

    // Common glyphs
    set("music", "\uf001");
    set("user", "\uf007");
    set("close", "\uf00d");
    set("minus", "\uf068");
    set("plus", "\uf067");
    set("chevron-up", "\uf053");
    set("chevron-down", "\uf054");
    set("play", "\uf04b");
    set("pause", "\uf04c");
    set("previous", "\uf048");
    set("next", "\uf051");
    set("battery-full", "\uf240");
    set("battery-high", "\uf241");
    set("battery-med", "\uf242");
    set("battery-low", "\uf243");
    set("battery-empty", "\uf244");
    set("bluetooth", "\uf293");
    set("wifi", "\uf1eb");
    set("calendar", "\uf073");
    set("clock", "\uf017");
    set("folder", "\uf07c");
    set("image", "\uf03e");
    set("cog", "\uf013");
    set("bell", "\uf0f3");
    set("search", "\uf002");
    set("sun", "\uf185");
    set("moon", "\uf186");
    set("lock", "\uf023");
    set("volume", "\uf028");
    set("mic", "\uf130");
    set("wifi-off", "\uf1eb");
    set("dropper", "\uf07c");
}

std::string GlyphRegistry::resolve(const std::string& name) const {
    auto it = aliases_.find(name);
    if (it != aliases_.end()) return it->second;
    // Support raw U+XXXX / 0xXXXX codepoints
    if (name.size() >= 3 && name[0] == 'U' && name[1] == '+') {
        unsigned int cp = 0;
        try { cp = std::stoul(name.substr(2), nullptr, 16); } catch (...) {}
        std::string out;
        if (cp < 0x80) out += (char)cp;
        else if (cp < 0x800) { out += (char)(0xC0 | (cp >> 6)); out += (char)(0x80 | (cp & 0x3F)); }
        else if (cp < 0x10000) { out += (char)(0xE0 | (cp >> 12)); out += (char)(0x80 | ((cp >> 6) & 0x3F)); out += (char)(0x80 | (cp & 0x3F)); }
        else { out += (char)(0xF0 | (cp >> 18)); out += (char)(0x80 | ((cp >> 12) & 0x3F)); out += (char)(0x80 | ((cp >> 6) & 0x3F)); out += (char)(0x80 | (cp & 0x3F)); }
        return out;
    }
    return name; // fallback: treat as literal
}

void GlyphRegistry::set(const std::string& name, const std::string& utf8) {
    aliases_[name] = utf8;
}

} // namespace notch::ui
