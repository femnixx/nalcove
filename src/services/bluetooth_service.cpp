#include "bluetooth_service.h"
#include <spdlog/spdlog.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <unistd.h>
#include <sys/wait.h>

namespace notch::services {

BluetoothService::BluetoothService() = default;
BluetoothService::~BluetoothService() { stop(); }

bool BluetoothService::start() {
    timer_id_ = g_timeout_add_seconds(5, on_timer, this);
    refresh_state();
    spdlog::info("bluetooth service started");
    return true;
}

void BluetoothService::stop() {
    if (timer_id_) {
        g_source_remove(timer_id_);
        timer_id_ = 0;
    }
}

gboolean BluetoothService::on_timer(gpointer user_data) {
    auto* self = static_cast<BluetoothService*>(user_data);
    self->refresh_state();
    return G_SOURCE_CONTINUE;
}

std::string BluetoothService::run_command(const std::vector<std::string>& args) {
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

void BluetoothService::refresh_state() {
    std::string show = run_command({"bluetoothctl", "show"});
    parse_show(show);

    std::string paired = run_command({"bluetoothctl", "paired-devices"});
    parse_paired_devices(paired);

    std::string devices = run_command({"bluetoothctl", "devices"});
    parse_devices(devices);

    if (devices_changed_cb_) devices_changed_cb_;
}

void BluetoothService::parse_show(const std::string& text) {
    bool power = false;
    for (size_t i = 0; i < text.size(); ++i) {
        if (text.compare(i, 7, "Powered") == 0) {
            // find "yes" or "no" after
            size_t colon = text.find(':', i);
            if (colon != std::string::npos) {
                size_t start = text.find_first_not_of(" \t", colon + 1);
                if (start != std::string::npos) {
                    power = text.compare(start, 3, "yes") == 0;
                }
            }
        }
    }
    power_on_ = power;
}

void BluetoothService::parse_paired_devices(const std::string& text) {
    paired_.clear();
    size_t pos = 0;
    while ((pos = text.find("Device ", pos)) != std::string::npos) {
        pos += 7;
        size_t end = text.find('\n', pos);
        std::string line = text.substr(pos, end == std::string::npos ? std::string::npos : end - pos);
        size_t space = line.find(' ');
        if (space == std::string::npos) continue;
        BluetoothDevice d;
        d.address = line.substr(0, space);
        d.name = line.substr(space + 1);
        d.paired = true;
        paired_.push_back(d);
        pos = end;
    }
}

void BluetoothService::parse_devices(const std::string& text) {
    available_.clear();
    size_t pos = 0;
    while ((pos = text.find("Device ", pos)) != std::string::npos) {
        pos += 7;
        size_t end = text.find('\n', pos);
        std::string line = text.substr(pos, end == std::string::npos ? std::string::npos : end - pos);
        size_t space = line.find(' ');
        if (space == std::string::npos) continue;
        BluetoothDevice d;
        d.address = line.substr(0, space);
        d.name = line.substr(space + 1);
        available_.push_back(d);
        pos = end;
    }
}

void BluetoothService::set_power(bool on) {
    run_command({"bluetoothctl", on ? "power on" : "power off"});
    power_on_ = on;
}

void BluetoothService::connect(const std::string& address) {
    run_command({"bluetoothctl", "connect", address});
}

void BluetoothService::disconnect(const std::string& address) {
    run_command({"bluetoothctl", "disconnect", address});
}

void BluetoothService::pair(const std::string& address) {
    run_command({"bluetoothctl", "pair", address});
}

void BluetoothService::remove(const std::string& address) {
    run_command({"bluetoothctl", "remove", address});
}

void BluetoothService::start_scan() {
    run_command({"bluetoothctl", "scan on"});
    scanning_ = true;
}

void BluetoothService::stop_scan() {
    run_command({"bluetoothctl", "scan off"});
    scanning_ = false;
}

} // namespace notch::services
