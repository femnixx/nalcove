#include "resource_paths.h"
#include <sys/stat.h>
#include <cerrno>

namespace notch::core {

static std::string xdg_data_home() { return std::getenv("XDG_DATA_HOME") ? std::string(std::getenv("XDG_DATA_HOME")) : ""; }
static std::string xdg_config_home() { return std::getenv("XDG_CONFIG_HOME") ? std::string(std::getenv("XDG_CONFIG_HOME")) : ""; }
static std::string xdg_state_home() { return std::getenv("XDG_STATE_HOME") ? std::string(std::getenv("XDG_STATE_HOME")) : ""; }
static std::string xdg_cache_home() { return std::getenv("XDG_CACHE_HOME") ? std::string(std::getenv("XDG_CACHE_HOME")) : ""; }

void ResourcePaths::ensure_dir(const std::string& path) {
    ::mkdir(path.c_str(), 0755);
}

std::string ResourcePaths::config_file(const std::string& filename) {
    std::string base = xdg_config_home();
    if (base.empty()) base = std::getenv("HOME") ? (std::string(std::getenv("HOME")) + "/.config") : "";
    ensure_dir(base);
    return base + "/" + filename;
}

std::string ResourcePaths::data_file(const std::string& filename) {
    std::string base = xdg_data_home();
    if (base.empty()) base = std::getenv("HOME") ? (std::string(std::getenv("HOME")) + "/.local/share") : "";
    ensure_dir(base);
    return base + "/" + filename;
}

std::string ResourcePaths::state_file(const std::string& filename) {
    std::string base = xdg_state_home();
    if (base.empty()) base = std::getenv("HOME") ? (std::string(std::getenv("HOME")) + "/.local/state") : "";
    ensure_dir(base);
    return base + "/" + filename;
}

std::string ResourcePaths::cache_file(const std::string& filename) {
    std::string base = xdg_cache_home();
    if (base.empty()) base = std::getenv("HOME") ? (std::string(std::getenv("HOME")) + "/.cache") : "";
    ensure_dir(base);
    return base + "/" + filename;
}

std::string ResourcePaths::asset_file(const std::string& filename) {
    return "/usr/local/share/notch/" + filename;
}

} // namespace notch::core
