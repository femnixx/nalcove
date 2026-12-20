#include "application_identity.h"
#include <cstdlib>
#include <unistd.h>
#include <pwd.h>
#include <limits.h>

namespace notch::core {

static std::string env_or(const char* name, const std::string& fallback) {
    if (const char* v = std::getenv(name)) return v;
    return fallback;
}

static std::string home_dir() {
    if (const char* v = std::getenv("HOME")) return v;
    if (auto* pw = getpwuid(getuid())) return pw->pw_dir;
    return std::string();
}

ApplicationIdentity create_application_identity(const std::string& app_name) {
    ApplicationIdentity id;
    id.name = app_name;
    const std::string home = home_dir();

    id.xdg_data_home   = env_or("XDG_DATA_HOME",   home + "/.local/share");
    id.xdg_config_home = env_or("XDG_CONFIG_HOME", home + "/.config");
    id.xdg_state_home  = env_or("XDG_STATE_HOME",  home + "/.local/state");
    id.xdg_cache_home  = env_or("XDG_CACHE_HOME",  home + "/.cache");

    id.config_dir = id.xdg_config_home + "/" + app_name;
    id.data_dir   = id.xdg_data_home   + "/" + app_name;
    id.state_dir  = id.xdg_state_home  + "/" + app_name;
    id.cache_dir  = id.xdg_cache_home  + "/" + app_name;
    id.log_file   = id.state_dir + "/" + app_name + ".log";

    char exe[PATH_MAX] = {};
    ssize_t n = readlink("/proc/self/exe", exe, sizeof(exe) - 1);
    if (n > 0) {
        exe[n] = '\0';
        std::string path(exe);
        size_t slash = path.find_last_of('/');
        if (slash != std::string::npos) {
            std::string prefix = path.substr(0, slash);
            id.asset_dir = prefix + "/../share/" + app_name;
        }
    }
    if (id.asset_dir.empty()) id.asset_dir = "/usr/local/share/" + app_name;

    return id;
}

} // namespace notch::core
