#include "config_service.h"
#include <spdlog/spdlog.h>
#include <sys/stat.h>

namespace notch::config {

ConfigService::ConfigService() = default;
ConfigService::~ConfigService() { stop_watch(); }

bool ConfigService::load(const std::string& path) {
    path_ = path;
    try {
        root_ = util::TomlParser::parse_file(path);
        struct stat st{};
        if (stat(path.c_str(), &st) == 0) last_mtime_ = st.st_mtime;
        spdlog::info("loaded config from {}", path);
        return true;
    } catch (const std::exception& e) {
        spdlog::warn("failed to load config {}: {}", path, e.what());
        root_ = util::TomlTable{};
        return false;
    }
}

void ConfigService::reload() {
    load(path_);
    if (reload_cb_) reload_cb_;
}

void ConfigService::start_watch() {
    timer_id_ = g_timeout_add_seconds(2, on_config_timer, this);
}

void ConfigService::stop_watch() {
    if (timer_id_) {
        g_source_remove(timer_id_);
        timer_id_ = 0;
    }
}

gboolean ConfigService::on_config_timer(gpointer user_data) {
    auto* self = static_cast<ConfigService*>(user_data);
    self->check_reload();
    return G_SOURCE_CONTINUE;
}

void ConfigService::check_reload() {
    if (path_.empty()) return;
    struct stat st{};
    if (stat(path_.c_str(), &st) != 0) return;
    if (st.st_mtime != last_mtime_) {
        spdlog::info("config file changed, reloading");
        reload();
    }
}

bool ConfigService::has(const std::string& dotted_key) const {
    return util::toml_get(root_, dotted_key).has_value();
}

std::string ConfigService::get_string(const std::string& dotted_key, const std::string& def) const {
    auto v = util::toml_get(root_, dotted_key);
    if (!v.has_value() || !v->is_string()) return def;
    return v->as_string();
}

int64_t ConfigService::get_int(const std::string& dotted_key, int64_t def) const {
    auto v = util::toml_get(root_, dotted_key);
    if (!v.has_value() || !v->is_integer()) return def;
    return v->as_integer();
}

double ConfigService::get_double(const std::string& dotted_key, double def) const {
    auto v = util::toml_get(root_, dotted_key);
    if (!v.has_value()) return def;
    if (v->is_integer()) return (double)v->as_integer();
    if (v->is_double()) return v->as_double();
    return def;
}

bool ConfigService::get_bool(const std::string& dotted_key, bool def) const {
    auto v = util::toml_get(root_, dotted_key);
    if (!v.has_value() || !v->is_bool()) return def;
    return v->as_bool();
}

} // namespace notch::config
