#pragma once

#include <string>
#include <functional>
#include <map>
#include <memory>
#include <poll.h>
#include <wayland/poll_source.h>

namespace notch::shell {

class Shell;

class IpcServer : public wayland::PollSource {
public:
    IpcServer(Shell* shell);
    ~IpcServer();

    bool start();
    void stop();

    int fd() const override { return listen_fd_; }
    short events() const override { return POLLIN; }
    bool dispatch(short revents) override;

private:
    void handle_new_connection();
    void handle_client(int client_fd);
    std::string handle_command(const std::string& cmd);

    Shell* shell_ = nullptr;
    int listen_fd_ = -1;
    std::string socket_path_;
};

} // namespace notch::shell
