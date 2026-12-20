#pragma once

#include <string>
#include <functional>
#include <unordered_map>
#include <memory>
#include <glib.h>
#include <util/toml_parser.h>

namespace notch::config {

class ConfigService {
public:
    ConfigService();
    ~ConfigService();

    bool load(const std::string& path);
    void reload();
    void start_watch();
    void stop_watch();

    bool has(const std::string& dotted_key) const;
    std::string get_string(const std::string& dotted_key, const std::string& def = "") const;
    int64_t get_int(const std::string& dotted_key, int64_t def = 0) const;
    double get_double(const std::string& dotted_key, double def = 0.0) const;
    bool get_bool(const std::string& dotted_key, bool def = false) const;

    using ReloadCb = std::function<void()>;
    void set_reload_cb(ReloadCb cb) { reload_cb_ = std::move(cb); }

    const util::TomlTable& root() const { return root_; }

private:
    static gboolean on_config_timer(gpointer user_data);
    void check_reload();

    std::string path_;
    util::TomlTable root_;
    time_t last_mtime_ = 0;
    guint timer_id_ = 0;
    ReloadCb reload_cb_;
};

} // namespace notch::config
