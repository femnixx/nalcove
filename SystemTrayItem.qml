import QtQuick
import QtQuick.Controls
import Quickshell
import Quickshell.DBusMenu

Rectangle {
    id: trayItemRect
    required property var item
    width: 32
    height: 32
    radius: 8
    color: hovered ? "#1A1A20" : "transparent"
    border.color: hovered ? theme.accent : "transparent"
    border.width: 1

    property bool hovered: false
    property bool menuOpen: false

    HoverHandler { id: hoverHandler; onHoveredChanged: trayItemRect.hovered = hovered }
    TapHandler { onTapped: trayItemRect.menuOpen = !trayItemRect.menuOpen }

    property var currentIcon: trayItemRect.item.icon
    property var currentMenu: trayItemRect.item.menu

    Image {
        anchors.centerIn: parent
        width: 20
        height: 20
        source: currentIcon || ""
        fillMode: Image.PreserveAspectFit
        visible: currentIcon && currentIcon.length > 0
        asynchronous: true
        sourceSize: Qt.size(20, 20)
    }

    Text {
        visible: !Image.visible
        anchors.centerIn: parent
        text: "\uf10c"
        color: theme.textMuted
        font.pixelSize: 12
        font.family: theme.iconFont
    }

    // Context menu from DBusMenu
    Menu {
        id: trayMenu
        visible: trayItemRect.menuOpen && currentMenu
        x: parent.x
        y: parent.y + parent.height + 4
        transformOrigin: Menu.TopLeft

        onAboutToHide: trayItemRect.menuOpen = false

        Instantiator {
            model: currentMenu ? currentMenu.actions : []
            delegate: MenuItem {
                text: modelData.text
                enabled: modelData.enabled
                visible: modelData.visible
                checkable: modelData.checkable
                checked: modelData.checked
                onTriggered: modelData.trigger()
            }
        }
    }

    Connections {
        target: trayItemRect.item
        onIconChanged: trayItemRect.currentIcon = trayItemRect.item.icon
        onHasMenuChanged: trayItemRect.currentMenu = trayItemRect.item.menu
    }
}