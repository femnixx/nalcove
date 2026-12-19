import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import Quickshell
import Quickshell.Services.SystemTray
import Quickshell.DBusMenu

Item {
    id: root

    property int maxVisible: 5
    property int itemSize: 28
    property int spacing: 6

    readonly property int visibleCount: Math.min(maxVisible, SystemTray.items ? SystemTray.items.count : 0)
    readonly property int hiddenCount: (SystemTray.items && SystemTray.items.count > maxVisible) ? SystemTray.items.count - maxVisible : 0
    property bool showOverflow: hiddenCount > 0

    implicitWidth: (visibleCount * itemSize) + ((visibleCount - 1) * spacing) + (showOverflow ? itemSize + spacing : 0)
    implicitHeight: itemSize
    visible: (SystemTray.items && SystemTray.items.count > 0)

    Row {
        id: trayRow
        anchors.fill: parent
        spacing: root.spacing

        Repeater {
            model: Math.min(maxVisible, SystemTray.items ? SystemTray.items.count : 0)
            delegate: Item {
                width: root.itemSize
                height: root.itemSize

                Rectangle {
                    id: iconRect
                    anchors.centerIn: parent
                    width: root.itemSize
                    height: root.itemSize
                    radius: width / 2
                    color: hoverHandler.hovered ? "#1E1E26" : "transparent"
                    border.color: "transparent"
                    border.width: 0

                    property var trayItem: SystemTray.items.get(index)

                    HoverHandler { id: hoverHandler; cursorShape: Qt.PointingHandCursor }

                    TapHandler {
                        acceptedButtons: Qt.LeftButton | Qt.RightButton
                        onTapped: (eventPoint, button) => {
                            if (button === Qt.RightButton && iconRect.trayItem.hasMenu) {
                                menuAnchor.open();
                            } else {
                                iconRect.trayItem.activate();
                            }
                        }
                    }

                    Image {
                        id: trayIcon
                        anchors.centerIn: parent
                        width: 16
                        height: 16
                        source: iconRect.trayItem.icon || ""
                        fillMode: Image.PreserveAspectFit
                        smooth: true
                        asynchronous: true
                        sourceSize: Qt.size(16, 16)
                    }

                    Text {
                        visible: trayIcon.status !== Image.Ready
                        anchors.centerIn: parent
                        text: "\uf10c"
                        color: theme.textMuted
                        font.pixelSize: 11
                        font.family: theme.iconFont
                    }

                    QsMenuAnchor {
                        id: menuAnchor
                        menu: iconRect.trayItem.menu
                        anchor.item: iconRect
                        anchor.edges: Edges.Bottom
                        anchor.gravity: Edges.Bottom
                    }
                }
            }
        }

        Rectangle {
            visible: root.showOverflow
            width: root.itemSize
            height: root.itemSize
            radius: root.itemSize / 2
            color: "#2A2A34"
            border.color: theme.accent
            border.width: 1

            HoverHandler { id: ovHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: overflowMenu.open() }

            Text {
                anchors.centerIn: parent
                text: "+" + root.hiddenCount
                color: theme.accent
                font.pixelSize: 11
                font.bold: true
                font.family: theme.uiFont
            }

            Menu {
                id: overflowMenu
                x: parent.x
                y: parent.y + parent.height + 4
                transformOrigin: Menu.TopLeft
                closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent

                Instantiator {
                    model: root.hiddenCount
                    delegate: MenuItem {
                        text: SystemTray.items.get(root.maxVisible + index).toolTip || ("App " + (root.maxVisible + index + 1))
                        enabled: true
                        onTriggered: {
                            var item = SystemTray.items.get(root.maxVisible + index);
                            if (item) item.activate();
                        }
                    }
                }
            }
        }
    }
}