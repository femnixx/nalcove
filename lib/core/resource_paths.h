#pragma once

#include <string>

namespace notch::core {

class ResourcePaths {
public:
    static std::string config_file(const std::string& filename);
    static std::string data_file(const std::string& filename);
    static std::string state_file(const std::string& filename);
    static std::string cache_file(const std::string& filename);
    static std::string asset_file(const std::string& filename);

    static void ensure_dir(const std::string& path);

private:
    ResourcePaths() = delete;
};

} // namespace notch::core
