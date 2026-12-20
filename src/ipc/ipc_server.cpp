#include "ipc_server.h"
#include "app/shell.h"
#include <spdlog/spdlog.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <unistd.h>
#include <fcntl.h>
#include <cstring>
#include <glib.h>

namespace notch::shell {

IpcServer::IpcServer(Shell* shell) : shell_(shell) {}

IpcServer::~IpcServer() { stop(); }

bool IpcServer::start() {
    listen_fd_ = socket(AF_UNIX, SOCK_STREAM, 0);
    if (listen_fd_ < 0) {
        spdlog::error("failed to create IPC socket");
        return false;
    }

    socket_path_ = "/run/user/1000/notch.ipc";
    struct sockaddr_un addr{};
    addr.sun_family = AF_UNIX;
    strncpy(addr.sun_path, socket_path_.c_str(), sizeof(addr.sun_path) - 1);

    unlink(socket_path_.c_str());
    if (bind(listen_fd_, (struct sockaddr*)&addr, sizeof(addr)) < 0) {
        spdlog::error("failed to bind IPC socket");
        close(listen_fd_);
        listen_fd_ = -1;
        return false;
    }

    if (listen(listen_fd_, 16) < 0) {
        spdlog::error("failed to listen on IPC socket");
        close(listen_fd_);
        listen_fd_ = -1;
        return false;
    }

    // Set non-blocking
    int flags = fcntl(listen_fd_, F_GETFL, 0);
    fcntl(listen_fd_, F_SETFL, flags | O_NONBLOCK);

    spdlog::info("IPC server listening on {}", socket_path_);
    return true;
}

void IpcServer::stop() {
    if (listen_fd_ >= 0) {
        close(listen_fd_);
        listen_fd_ = -1;
    }
    unlink(socket_path_.c_str());
}

bool IpcServer::dispatch(short revents) {
    if (revents & POLLIN) {
        spdlog::debug("IPC dispatch: POLLIN on listen fd");
        handle_new_connection();
    }
    return true;
}

void IpcServer::handle_new_connection() {
    int client_fd = accept(listen_fd_, nullptr, nullptr);
    if (client_fd < 0) {
        spdlog::debug("IPC accept failed");
        return;
    }
    spdlog::debug("IPC accepted client fd {}", client_fd);
    handle_client(client_fd);
}

void IpcServer::handle_client(int client_fd) {
    // Set client non-blocking with a short read deadline
    struct timeval tv{};
    tv.tv_sec = 2;
    setsockopt(client_fd, SOL_SOCKET, SO_RCVTIMEO, &tv, sizeof(tv));

    char buf[4096];
    ssize_t n = read(client_fd, buf, sizeof(buf) - 1);
    if (n <= 0) { close(client_fd); return; }
    buf[n] = '\0';
    std::string cmd(buf);
    while (!cmd.empty() && (cmd.back() == '\n' || cmd.back() == '\r')) cmd.pop_back();

    std::string reply = handle_command(cmd);
    write(client_fd, reply.c_str(), reply.size());
    shutdown(client_fd, SHUT_WR);
    // Read remaining to allow client to see EOF
    char dummy[256];
    while (read(client_fd, dummy, sizeof(dummy)) > 0) {}
    close(client_fd);
}

std::string IpcServer::handle_command(const std::string& cmd) {
    if (cmd == "open") { shell_->open(); return "ok\n"; }
    if (cmd == "collapse") { shell_->collapse(); return "ok\n"; }
    if (cmd == "peek") { shell_->peek(); return "ok\n"; }
    if (cmd == "quit") { shell_->quit(); return "ok\n"; }
    if (cmd == "lock") { shell_->set_state(notch::shell::NotchState::Collapsed); return "ok\n"; }
    if (cmd.rfind("select-tab", 0) == 0) {
        std::string tab = cmd.substr(10);
        while (!tab.empty() && tab[0] == ' ') tab = tab.substr(1);
        shell_->select_tab(tab);
        return "ok\n";
    }
    return "error: unknown command\n";
}

} // namespace notch::shell
