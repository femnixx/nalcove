#pragma once

#include <string>
#include <unordered_map>

namespace notch::core {

struct ApplicationIdentity {
    std::string name;                    // "notch"
    std::string xdg_data_home;           // $XDG_DATA_HOME
    std::string xdg_config_home;         // $XDG_CONFIG_HOME
    std::string xdg_state_home;          // $XDG_STATE_HOME
    std::string xdg_cache_home;          // $XDG_CACHE_HOME
    std::string config_dir;              // $XDG_CONFIG_HOME/notch
    std::string data_dir;                // $XDG_DATA_HOME/notch
    std::string state_dir;               // $XDG_STATE_HOME/notch
    std::string cache_dir;               // $XDG_CACHE_HOME/notch
    std::string log_file;                // $XDG_STATE_HOME/notch/notch.log
    std::string asset_dir;               // installed asset directory
    std::unordered_map<std::string, std::string> env_prefix_vars; // <PREFIX>_* env vars
};

ApplicationIdentity create_application_identity(const std::string& app_name);

} // namespace notch::core
