import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.SystemTray
import Quickshell.DBusMenu

Item {
    id: root

    implicitWidth: trayPill.visible ? trayPill.implicitWidth : 0
    implicitHeight: trayPill.visible ? 30 : 0
    visible: trayRepeater.count > 0

    Rectangle {
        id: trayPill
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        implicitWidth: trayRow.implicitWidth + 12
        height: 30
        radius: 10
        color: "#131317"
        border.color: "#222228"
        border.width: 1
        visible: trayRepeater.count > 0

        RowLayout {
            id: trayRow
            anchors.centerIn: parent
            spacing: 4

            Repeater {
                id: trayRepeater
                model: SystemTray.items

                delegate: Rectangle {
                    id: itemDelegate
                    required property SystemTrayItem modelData

                    Layout.preferredWidth: 24
                    Layout.preferredHeight: 24
                    radius: 7
                    color: hoverHandler.hovered ? "#1E1E26" : "transparent"

                    HoverHandler {
                        id: hoverHandler
                        cursorShape: Qt.PointingHandCursor
                    }

                    TapHandler {
                        acceptedButtons: Qt.LeftButton | Qt.RightButton
                        onTapped: (eventPoint, button) => {
                            if (button === Qt.RightButton && itemDelegate.modelData.hasMenu) {
                                menuAnchor.open();
                            } else {
                                itemDelegate.modelData.activate();
                            }
                        }
                    }

                    Image {
                        id: trayIcon
                        anchors.centerIn: parent
                        width: 16
                        height: 16
                        source: itemDelegate.modelData.icon || ""
                        fillMode: Image.PreserveAspectFit
                        smooth: true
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
                        menu: itemDelegate.modelData.menu
                        anchor.item: itemDelegate
                        anchor.edges: Edges.Bottom
                        anchor.gravity: Edges.Bottom
                    }
                }
            }
        }
    }
}