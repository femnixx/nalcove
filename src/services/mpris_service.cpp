#include "mpris_service.h"
#include <spdlog/spdlog.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>

namespace notch::services {

MprisService::MprisService() = default;
MprisService::~MprisService() { stop(); }

bool MprisService::start() {
    timer_id_ = g_timeout_add_seconds(2, on_timer, this);
    refresh_state();
    spdlog::info("mpris service started");
    return true;
}

void MprisService::stop() {
    if (timer_id_) {
        g_source_remove(timer_id_);
        timer_id_ = 0;
    }
}

gboolean MprisService::on_timer(gpointer user_data) {
    auto* self = static_cast<MprisService*>(user_data);
    self->refresh_state();
    return G_SOURCE_CONTINUE;
}

std::string MprisService::run_command(const std::vector<std::string>& args) {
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
    pclose(fp);
    return result;
}

void MprisService::refresh_state() {
    // Check if any player is available
    std::string players = run_command({"playerctl", "-l"});
    if (players.empty()) {
        if (player_.available) {
            player_ = MprisPlayer{};
            if (state_changed_cb_) state_changed_cb_;
        }
        return;
    }

    // Get status
    std::string status = run_command({"playerctl", "status"});
    if (status.find("No players") != std::string::npos) {
        if (player_.available) {
            player_ = MprisPlayer{};
            if (state_changed_cb_) state_changed_cb_;
        }
        return;
    }

    // Get metadata
    std::string title = run_command({"playerctl", "metadata", "xesam:title"});
    std::string artist = run_command({"playerctl", "metadata", "xesam:artist"});
    std::string album = run_command({"playerctl", "metadata", "xesam:album"});
    std::string pos = run_command({"playerctl", "position"});
    std::string len = run_command({"playerctl", "metadata", "mpris:length"});

    MprisPlayer p;
    p.available = true;
    p.name = players;
    p.title = title;
    p.artist = artist;
    p.album = album;
    p.status = status;
    if (!pos.empty()) { try { p.position = std::stoi(pos) / 1000000; } catch (...) {} }
    if (!len.empty()) { try { p.length = std::stoll(len) / 1000000; } catch (...) {} }

    // Trim trailing newlines
    auto trim = [](std::string& s) {
        while (!s.empty() && (s.back() == '\n' || s.back() == '\r')) s.pop_back();
    };
    trim(p.title); trim(p.artist); trim(p.album); trim(p.status); trim(p.name);

    player_ = p;
    if (state_changed_cb_) state_changed_cb_;
}

void MprisService::play_pause() {
    run_command({"playerctl", "play-pause"});
}

void MprisService::next() {
    run_command({"playerctl", "next"});
}

void MprisService::previous() {
    run_command({"playerctl", "previous"});
}

void MprisService::stop_playback() {
    run_command({"playerctl", "stop"});
}

} // namespace notch::services
