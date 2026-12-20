import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell

Item {
    id: settingsTab

    width: parent.width
    height: parent.height

    property bool wallpaperSync: shell.wallpaperSync
    property bool launchOnLogin: shell.launchOnLogin
    property bool notificationsEnabled: !shell.dndEnabled

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 4
        spacing: 12

        Label {
            text: "Settings"
            color: theme.text
            font.pixelSize: 16
            font.bold: true
            font.family: theme.uiFont
        }

        Label {
            text: "Wallpaper follows the Noto wallpaper folder"
            color: theme.textMuted
            font.pixelSize: 11
            font.family: theme.uiFont
        }

        Switch {
            Layout.fillWidth: true
            text: "Wallpaper sync"
            checked: settingsTab.wallpaperSync
            onToggled: shell.wallpaperSync = checked
        }

        Switch {
            Layout.fillWidth: true
            text: "Launch on login"
            checked: settingsTab.launchOnLogin
            onToggled: shell.launchOnLogin = checked
        }

        Switch {
            Layout.fillWidth: true
            text: "Notifications enabled"
            checked: settingsTab.notificationsEnabled
            onToggled: shell.dndEnabled = !checked
        }
    }
}