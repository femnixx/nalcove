#pragma once

#include <vector>
#include <memory>
#include <poll.h>
#include "wayland/poll_source.h"

namespace notch::core {

class MainLoop {
public:
    MainLoop();
    ~MainLoop();

    void add_source(std::shared_ptr<wayland::PollSource> source);
    void remove_source(wayland::PollSource* source);

    bool iterate(int timeout_ms = -1);
    void quit();

private:
    int epoll_fd_ = -1;
    bool running_ = false;
    std::vector<std::shared_ptr<wayland::PollSource>> sources_;
};

} // namespace notch::core
