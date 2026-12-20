#pragma once

#include <string>
#include <functional>
#include <glib.h>

namespace notch::services {

struct MprisPlayer {
    std::string name;
    std::string identity;
    std::string title;
    std::string artist;
    std::string album;
    std::string status;  // Playing, Paused, Stopped
    int position = 0;    // seconds
    int length = 0;      // seconds
    bool available = false;
};

class MprisService {
public:
    MprisService();
    ~MprisService();

    bool start();
    void stop();

    const MprisPlayer& player() const { return player_; }
    bool has_player() const { return player_.available; }

    using StateChangedCb = std::function<void()>;
    void set_state_changed_cb(StateChangedCb cb) { state_changed_cb_ = std::move(cb); }

    void play_pause();
    void next();
    void previous();
    void stop_playback();

private:
    static gboolean on_timer(gpointer user_data);
    void refresh_state();
    std::string run_command(const std::vector<std::string>& args);

    guint timer_id_ = 0;
    MprisPlayer player_;
    StateChangedCb state_changed_cb_;
};

} // namespace notch::services
