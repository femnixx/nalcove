#include "notification_server.h"
#include <spdlog/spdlog.h>
#include <chrono>
#include <cstring>

namespace notch::services {

static const gchar* NOTIFICATIONS_INTROSPECTION = R"(
<node>
  <interface name='org.freedesktop.Notifications'>
    <method name='Notify'>
      <arg type='s' name='app_name' direction='in'/>
      <arg type='u' name='replaces_id' direction='in'/>
      <arg type='s' name='app_icon' direction='in'/>
      <arg type='s' name='summary' direction='in'/>
      <arg type='s' name='body' direction='in'/>
      <arg type='as' name='actions' direction='in'/>
      <arg type='a{sv}' name='hints' direction='in'/>
      <arg type='i' name='expire_timeout' direction='in'/>
      <arg type='u' name='id' direction='out'/>
    </method>
    <method name='CloseNotification'>
      <arg type='u' name='id' direction='in'/>
    </method>
    <method name='GetCapabilities'>
      <arg type='as' direction='out'/>
    </method>
    <method name='GetServerInformation'>
      <arg type='s' direction='out'/>
      <arg type='s' direction='out'/>
      <arg type='s' direction='out'/>
      <arg type='s' direction='out'/>
    </method>
    <signal name='NotificationClosed'>
      <arg type='u' name='id'/>
      <arg type='u' name='reason'/>
    </signal>
    <signal name='ActionInvoked'>
      <arg type='u' name='id'/>
      <arg type='s' name='action_key'/>
    </signal>
    <property type='s' name='NotificationServerVersion' access='read'/>
  </interface>
</node>
)";

NotificationServer::NotificationServer() = default;
NotificationServer::~NotificationServer() { stop(); }

bool NotificationServer::start() {
    owner_id_ = g_bus_own_name(G_BUS_TYPE_SESSION,
                               "org.freedesktop.Notifications",
                               (GBusNameOwnerFlags)(G_BUS_NAME_OWNER_FLAGS_ALLOW_REPLACEMENT | G_BUS_NAME_OWNER_FLAGS_REPLACE),
                               on_bus_acquired, on_name_acquired, on_name_lost,
                               this, nullptr);
    if (!owner_id_) {
        spdlog::error("failed to own D-Bus name org.freedesktop.Notifications");
        return false;
    }
    spdlog::info("notification server started on session bus");
    return true;
}

void NotificationServer::stop() {
    if (owner_id_) {
        g_bus_unown_name(owner_id_);
        owner_id_ = 0;
    }
    if (introspection_data_) {
        g_dbus_node_info_unref(introspection_data_);
        introspection_data_ = nullptr;
    }
}

void NotificationServer::push_notification(const Notification& n) {
    history_.insert(history_.begin(), n);
    if (history_.size() > 100) history_.resize(100);

    if (!dnd_enabled_) {
        active_toast_ = std::make_shared<Notification>(n);
    }
}

void NotificationServer::dismiss_notification(uint32_t id) {
    for (auto it = history_.begin(); it != history_.end(); ++it) {
        if (it->id == id) {
            history_.erase(it);
            break;
        }
    }
    if (active_toast_ && active_toast_->id == id) active_toast_.reset();
}

void NotificationServer::dismiss_app_notifications(const std::string& app_name) {
    for (auto it = history_.begin(); it != history_.end(); ) {
        if (it->app_name == app_name) it = history_.erase(it);
        else ++it;
    }
    if (active_toast_ && active_toast_->app_name == app_name) active_toast_.reset();
}

void NotificationServer::clear_all() {
    history_.clear();
    active_toast_.reset();
}

void NotificationServer::set_dnd_enabled(bool v) { dnd_enabled_ = v; }
void NotificationServer::set_active_toast(std::shared_ptr<Notification> n) { active_toast_ = n; }

void NotificationServer::on_bus_acquired(GDBusConnection* connection, const gchar* name, gpointer user_data) {
    auto* self = static_cast<NotificationServer*>(user_data);
    self->introspection_data_ = g_dbus_node_info_new_for_xml(NOTIFICATIONS_INTROSPECTION, nullptr);
    if (!self->introspection_data_) {
        spdlog::error("failed to parse D-Bus introspection XML");
        return;
    }

    static GDBusInterfaceVTable vtable = {};
    vtable.method_call = on_method_call;
    vtable.get_property = on_get_property;

    g_dbus_connection_register_object(connection, "/org/freedesktop/Notifications",
                                      self->introspection_data_->interfaces[0],
                                      &vtable, self, nullptr, nullptr);
}

void NotificationServer::on_name_acquired(GDBusConnection* connection, const gchar* name, gpointer user_data) {
    (void)connection; (void)name; (void)user_data;
    spdlog::info("D-Bus name org.freedesktop.Notifications acquired");
}

void NotificationServer::on_name_lost(GDBusConnection* connection, const gchar* name, gpointer user_data) {
    (void)connection; (void)name; (void)user_data;
    spdlog::warn("D-Bus name org.freedesktop.Notifications lost");
}

void NotificationServer::on_method_call(GDBusConnection* connection,
                                        const gchar* sender, const gchar* object_path,
                                        const gchar* interface_name, const gchar* method_name,
                                        GVariant* parameters,
                                        GDBusMethodInvocation* invocation,
                                        gpointer user_data) {
    auto* self = static_cast<NotificationServer*>(user_data);
    (void)connection; (void)sender; (void)object_path; (void)interface_name;

    if (g_strcmp0(method_name, "Notify") == 0) {
        gchar* app_name = nullptr;
        guint32 replaces_id = 0;
        gchar* app_icon = nullptr;
        gchar* summary = nullptr;
        gchar* body = nullptr;
        gchar** actions = nullptr;
        GVariant* hints = nullptr;
        gint32 expire_timeout = 0;

        g_variant_get(parameters, "(susssasa{sv}i",
                      &app_name, &replaces_id, &app_icon, &summary, &body,
                      &actions, &hints, &expire_timeout);

        Notification n;
        n.id = replaces_id != 0 ? replaces_id : (uint32_t)(std::chrono::system_clock::now().time_since_epoch().count() & 0xFFFFFFFF);
        n.app_name = app_name ? app_name : "System";
        n.summary = summary ? summary : "Notification";
        n.body = body ? body : "";
        n.timestamp = std::chrono::duration_cast<std::chrono::milliseconds>(
                          std::chrono::system_clock::now().time_since_epoch()).count();

        self->push_notification(n);

        g_free(app_name); g_free(app_icon); g_free(summary); g_free(body);
        g_strfreev(actions);
        g_variant_unref(hints);

        g_dbus_method_invocation_return_value(invocation, g_variant_new("(u)", n.id));
    } else if (g_strcmp0(method_name, "CloseNotification") == 0) {
        guint32 id = 0;
        g_variant_get(parameters, "(u)", &id);
        self->dismiss_notification(id);
        g_dbus_method_invocation_return_value(invocation, nullptr);
    } else if (g_strcmp0(method_name, "GetCapabilities") == 0) {
        const gchar* caps[] = {"body", "actions", "icon-static", nullptr};
        g_dbus_method_invocation_return_value(invocation, g_variant_new("as", caps));
    } else if (g_strcmp0(method_name, "GetServerInformation") == 0) {
        g_dbus_method_invocation_return_value(invocation, g_variant_new("(ssss)", "notch", "notch", "1.0", "1.2"));
    } else {
        g_dbus_method_invocation_return_error(invocation, G_DBUS_ERROR, G_DBUS_ERROR_UNKNOWN_METHOD, "unknown method");
    }
}

GVariant* NotificationServer::on_get_property(GDBusConnection* connection,
                                              const gchar* sender, const gchar* object_path,
                                              const gchar* interface_name, const gchar* property_name,
                                              GError** error, gpointer user_data) {
    (void)connection; (void)sender; (void)object_path; (void)interface_name; (void)error;
    auto* self = static_cast<NotificationServer*>(user_data);
    if (g_strcmp0(property_name, "NotificationServerVersion") == 0) {
        return g_variant_new_string("1.0");
    }
    return nullptr;
}

} // namespace notch::services
