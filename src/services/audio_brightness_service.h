#pragma once

#include <string>
#include <vector>
#include <map>
#include <functional>
#include <glib.h>

namespace notch::services {

struct AudioSink {
    std::string id;
    std::string name;
    float volume = 0.0f;   // 0..1
    bool muted = false;
    bool default_sink = false;
};

struct AudioSource {
    std::string id;
    std::string name;
    float volume = 0.0f;
    bool muted = false;
    bool default_source = false;
};

class AudioBrightnessService {
public:
    AudioBrightnessService();
    ~AudioBrightnessService();

    bool start();
    void stop();

    float volume() const { return volume_; }
    bool muted() const { return muted_; }
    int brightness() const { return brightness_; }
    bool brightness_supported() const { return brightness_supported_; }

    using StateChangedCb = std::function<void()>;
    void set_state_changed_cb(StateChangedCb cb) { state_changed_cb_ = std::move(cb); }

    void set_volume(float vol);
    void toggle_mute();
    void set_brightness(int pct);

    const std::vector<AudioSink>& sinks() const { return sinks_; }
    const std::vector<AudioSource>& sources() const { return sources_; }

private:
    static gboolean on_timer(gpointer user_data);
    void refresh_state();
    std::string run_command(const std::vector<std::string>& args);
    void parse_pactl_sinks(const std::string& text);
    void parse_pactl_sources(const std::string& text);

    guint timer_id_ = 0;
    float volume_ = 0.5f;
    bool muted_ = false;
    int brightness_ = 50;
    bool brightness_supported_ = false;
    std::vector<AudioSink> sinks_;
    std::vector<AudioSource> sources_;
    StateChangedCb state_changed_cb_;
};

} // namespace notch::services
