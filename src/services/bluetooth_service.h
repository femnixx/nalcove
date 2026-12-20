#pragma once

#include <string>
#include <vector>
#include <map>
#include <functional>
#include <glib.h>

namespace notch::services {

struct BluetoothDevice {
    std::string address;
    std::string name;
    std::string icon;
    bool paired = false;
    bool connected = false;
    bool trusted = false;
    int rssi = 0;
};

class BluetoothService {
public:
    BluetoothService();
    ~BluetoothService();

    bool start();
    void stop();

    bool power_on() const { return power_on_; }
    bool scanning() const { return scanning_; }
    const std::vector<BluetoothDevice>& paired_devices() const { return paired_; }
    const std::vector<BluetoothDevice>& available_devices() const { return available_; }

    using DevicesChangedCb = std::function<void()>;
    void set_devices_changed_cb(DevicesChangedCb cb) { devices_changed_cb_ = std::move(cb); }

    void set_power(bool on);
    void connect(const std::string& address);
    void disconnect(const std::string& address);
    void pair(const std::string& address);
    void remove(const std::string& address);
    void start_scan();
    void stop_scan();

private:
    static gboolean on_timer(gpointer user_data);
    void refresh_state();
    std::string run_command(const std::vector<std::string>& args);
    void parse_show(const std::string& text);
    void parse_paired_devices(const std::string& text);
    void parse_devices(const std::string& text);

    guint timer_id_ = 0;
    bool power_on_ = false;
    bool scanning_ = false;
    std::vector<BluetoothDevice> paired_;
    std::vector<BluetoothDevice> available_;
    DevicesChangedCb devices_changed_cb_;
};

} // namespace notch::services
