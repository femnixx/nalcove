#include "main_loop.h"
#include <sys/epoll.h>
#include <unistd.h>
#include <cstring>
#include <spdlog/spdlog.h>

namespace notch::core {

MainLoop::MainLoop() {
    epoll_fd_ = epoll_create1(EPOLL_CLOEXEC);
    if (epoll_fd_ < 0) {
        spdlog::error("failed to create epoll fd");
    }
}

MainLoop::~MainLoop() {
    if (epoll_fd_ >= 0) close(epoll_fd_);
}

void MainLoop::add_source(std::shared_ptr<wayland::PollSource> source) {
    if (source->fd() < 0) return;
    sources_.push_back(source);
    struct epoll_event ev{};
    ev.events = source->events() | EPOLLET;
    ev.data.ptr = source.get();
    if (epoll_ctl(epoll_fd_, EPOLL_CTL_ADD, source->fd(), &ev) < 0) {
        spdlog::error("epoll_ctl ADD failed for fd {}", source->fd());
    }
}

void MainLoop::remove_source(wayland::PollSource* source) {
    for (auto it = sources_.begin(); it != sources_.end(); ++it) {
        if (it->get() == source) {
            if (source->fd() >= 0) epoll_ctl(epoll_fd_, EPOLL_CTL_DEL, source->fd(), nullptr);
            sources_.erase(it);
            return;
        }
    }
}

bool MainLoop::iterate(int timeout_ms) {
    if (epoll_fd_ < 0) return false;
    running_ = true;

    struct epoll_event events[32];
    int n = epoll_wait(epoll_fd_, events, 32, timeout_ms);
    if (n < 0) {
        if (errno == EINTR) return running_;
        spdlog::error("epoll_wait failed: {}", strerror(errno));
        return running_;
    }

    for (int i = 0; i < n; ++i) {
        auto* src = static_cast<wayland::PollSource*>(events[i].data.ptr);
        short revents = 0;
        if (events[i].events & EPOLLIN) revents |= POLLIN;
        if (events[i].events & EPOLLOUT) revents |= POLLOUT;
        if (events[i].events & EPOLLERR) revents |= POLLERR;
        if (events[i].events & EPOLLHUP) revents |= POLLHUP;
        if (!src->dispatch(revents)) {
            remove_source(src);
        }
    }

    return running_;
}

void MainLoop::quit() { running_ = false; }

} // namespace notch::core
