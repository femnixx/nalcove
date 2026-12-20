#pragma once

#include <string>
#include <vector>
#include <map>
#include <memory>
#include <glib.h>
#include <gio/gio.h>

namespace notch::services {

struct Notification {
    uint32_t id = 0;
    std::string app_name = "System";
    std::string summary = "Notification";
    std::string body = "";
    int urgency = 1;  // 0 low, 1 normal, 2 critical
    int64_t timestamp = 0;
    bool replaced = false;
};

class NotificationServer {
public:
    NotificationServer();
    ~NotificationServer();

    bool start();
    void stop();

    // Called by shell to push notifications into history
    void push_notification(const Notification& n);
    void dismiss_notification(uint32_t id);
    void dismiss_app_notifications(const std::string& app_name);
    void clear_all();

    const std::vector<Notification>& history() const { return history_; }
    bool dnd_enabled() const { return dnd_enabled_; }
    void set_dnd_enabled(bool v);
    // The active toast (top-most)
    std::shared_ptr<Notification> active_toast() const { return active_toast_; }
    void set_active_toast(std::shared_ptr<Notification> n);

private:
    static void on_bus_acquired(GDBusConnection* connection, const gchar* name, gpointer user_data);
    static void on_name_acquired(GDBusConnection* connection, const gchar* name, gpointer user_data);
    static void on_name_lost(GDBusConnection* connection, const gchar* name, gpointer user_data);

    static void on_method_call(GDBusConnection* connection,
                               const gchar* sender, const gchar* object_path,
                               const gchar* interface_name, const gchar* method_name,
                               GVariant* parameters,
                               GDBusMethodInvocation* invocation,
                               gpointer user_data);
    static GVariant* on_get_property(GDBusConnection* connection,
                                     const gchar* sender, const gchar* object_path,
                                     const gchar* interface_name, const gchar* property_name,
                                     GError** error, gpointer user_data);

    guint owner_id_ = 0;
    GDBusNodeInfo* introspection_data_ = nullptr;
    std::vector<Notification> history_;
    bool dnd_enabled_ = false;
    std::shared_ptr<Notification> active_toast_;
};

} // namespace notch::services
