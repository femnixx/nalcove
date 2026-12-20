#include "audio_brightness_service.h"
#include <spdlog/spdlog.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <nlohmann/json.hpp>

namespace notch::services {

using json = nlohmann::json;

AudioBrightnessService::AudioBrightnessService() = default;
AudioBrightnessService::~AudioBrightnessService() { stop(); }

bool AudioBrightnessService::start() {
    timer_id_ = g_timeout_add_seconds(3, on_timer, this);
    refresh_state();
    spdlog::info("audio/brightness service started");
    return true;
}

void AudioBrightnessService::stop() {
    if (timer_id_) {
        g_source_remove(timer_id_);
        timer_id_ = 0;
    }
}

gboolean AudioBrightnessService::on_timer(gpointer user_data) {
    auto* self = static_cast<AudioBrightnessService*>(user_data);
    self->refresh_state();
    return G_SOURCE_CONTINUE;
}

std::string AudioBrightnessService::run_command(const std::vector<std::string>& args) {
    std::string cmd;
    for (const auto& a : args) {
        if (!cmd.empty()) cmd += " ";
        cmd += a;
    }
    FILE* fp = popen(cmd.c_str(), "r");
    if (!fp) return "";
    char buf[4096];
    std::string result;
    while (fgets(buf, sizeof(buf), fp)) result += buf;
    int status = pclose(fp);
    (void)status;
    return result;
}

void AudioBrightnessService::refresh_state() {
    // Volume via wpctl
    std::string vol_out = run_command({"wpctl", "get-volume", "@DEFAULT_AUDIO_SINK@"});
    if (!vol_out.empty()) {
        // wpctl output: "Volume: 0.50 [MUTED]" or "Volume: 0.50"
        size_t colon = vol_out.find("Volume:");
        if (colon != std::string::npos) {
            std::string after = vol_out.substr(colon + 7);
            float v = 0.0f;
            try { v = std::stof(after); } catch (...) {}
            volume_ = v;
        }
        muted_ = vol_out.find("[MUTED]") != std::string::npos;
    }

    // Sinks via pactl JSON
    std::string sinks_json = run_command({"pactl", "-f", "json", "list", "sinks"});
    if (!sinks_json.empty()) {
        parse_pactl_sinks(sinks_json);
    }

    // Sources via pactl JSON
    std::string sources_json = run_command({"pactl", "-f", "json", "list", "sources"});
    if (!sources_json.empty()) {
        parse_pactl_sources(sources_json);
    }

    // Brightness via brightnessctl
    std::string bright_out = run_command({"brightnessctl", "g"});
    if (!bright_out.empty()) {
        brightness_supported_ = true;
        try {
            brightness_ = std::stoi(bright_out);
        } catch (...) {
            brightness_ = 50;
        }
    }

    if (state_changed_cb_) state_changed_cb_;
}

void AudioBrightnessService::parse_pactl_sinks(const std::string& text) {
    sinks_.clear();
    try {
        auto root = json::parse(text);
        const json* arr = &root;
        if (root.is_object() && root.contains("sinks")) arr = &root["sinks"];
        if (!arr->is_array()) return;
        for (const auto& item : *arr) {
            AudioSink s;
            s.id = item.value("name", item.value("id", ""));
            s.name = item.value("description", s.id);
            // volume is nested: volume.front-left.value (0..65536)
            if (item.contains("volume")) {
                auto& vol = item["volume"];
                double raw = 0.0;
                if (vol.contains("front-left") && vol["front-left"].contains("value"))
                    raw = vol["front-left"]["value"].get<double>();
                else if (!vol.empty()) {
                    auto first = vol.begin();
                    if (first->contains("value")) raw = first->at("value").get<double>();
                }
                s.volume = (float)(raw > 1.0 ? raw / 65536.0 : raw);
            }
            s.muted = item.value("mute", false);
            // pactl JSON doesn't always mark default; check via wpctl separately
            sinks_.push_back(s);
        }
    } catch (const std::exception& e) {
        spdlog::warn("failed to parse pactl sinks json: {}", e.what());
    }
}

void AudioBrightnessService::parse_pactl_sources(const std::string& text) {
    sources_.clear();
    try {
        auto root = json::parse(text);
        const json* arr = &root;
        if (root.is_object() && root.contains("sources")) arr = &root["sources"];
        if (!arr->is_array()) return;
        for (const auto& item : *arr) {
            AudioSource src;
            src.id = item.value("name", item.value("id", ""));
            src.name = item.value("description", src.id);
            if (item.contains("volume")) {
                auto& vol = item["volume"];
                double raw = 0.0;
                if (vol.contains("front-left") && vol["front-left"].contains("value"))
                    raw = vol["front-left"]["value"].get<double>();
                else if (!vol.empty()) {
                    auto first = vol.begin();
                    if (first->contains("value")) raw = first->at("value").get<double>();
                }
                src.volume = (float)(raw > 1.0 ? raw / 65536.0 : raw);
            }
            src.muted = item.value("mute", false);
            sources_.push_back(src);
        }
    } catch (const std::exception& e) {
        spdlog::warn("failed to parse pactl sources json: {}", e.what());
    }
}

void AudioBrightnessService::set_volume(float vol) {
    run_command({"wpctl", "set-volume", "@DEFAULT_AUDIO_SINK@", std::to_string(vol)});
    volume_ = vol;
    if (state_changed_cb_) state_changed_cb_;
}

void AudioBrightnessService::toggle_mute() {
    run_command({"wpctl", "set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"});
    muted_ = !muted_;
    if (state_changed_cb_) state_changed_cb_;
}

void AudioBrightnessService::set_brightness(int pct) {
    if (!brightness_supported_) return;
    run_command({"brightnessctl", "s", std::to_string(pct) + "%"});
    brightness_ = pct;
    if (state_changed_cb_) state_changed_cb_;
}

} // namespace notch::services
