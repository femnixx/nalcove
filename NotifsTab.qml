import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.Notifications

Item {
    id: notifsTab

    width: parent.width
    height: parent.height

    property bool doNotDisturb: false

    ListModel { id: notifServerModel }
    readonly property var notifServer: { trackedNotifications: notifServerModel }

    // Header: DND toggle + Clear All
    RowLayout {
        id: headerRow
        anchors.fill: parent
        anchors.topMargin: 8
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        spacing: 10

        Text {
            text: "NOTIFICATIONS"
            color: theme.textMuted
            font.pixelSize: 10
            font.bold: true
            font.family: theme.uiFont
        }
        Item { Layout.fillWidth: true }

        Rectangle {
            width: 100; height: 24; radius: 6
            color: theme.controlBg
            Row {
                anchors.centerIn: parent
                spacing: 4
                Text {
                    text: notifsTab.doNotDisturb ? "\uf12b" : "\uf0f3"
                    color: theme.text
                    font.pixelSize: 9
                    font.family: theme.iconFont
                }
                Text {
                    text: notifsTab.doNotDisturb ? "DND" : "All"
                    color: theme.text
                    font.pixelSize: 9
                    font.bold: true
                    font.family: theme.uiFont
                }
            }
            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: notifsTab.doNotDisturb = !notifsTab.doNotDisturb
            }
        }

        Rectangle {
            width: 82; height: 24; radius: 6
            color: notifsTab.hasUnread ? theme.controlBg : "#242429"
            border.color: notifsTab.hasUnread ? theme.rimLight : "transparent"
            border.width: 1
            Text {
                anchors.centerIn: parent
                text: "Clear All"
                color: notifsTab.hasUnread ? theme.text : theme.textDim
                font.pixelSize: 9
                font.bold: true
                font.family: theme.uiFont
            }
            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                enabled: notifsTab.hasUnread
                onClicked: notifsTab.clearAll()
            }
        }
    }

    readonly property bool hasUnread: (notifServer.trackedNotifications || []).length > 0

    // Scrollable notification list
    ListView {
        id: notifList
        anchors.fill: parent
        anchors.top: headerRow.bottom
        anchors.topMargin: 8
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.bottomMargin: 16
        clip: true
        spacing: 8
        model: notifServer.trackedNotifications

        delegate: Item {
            width: notifList.width
            height: notifDelegate.implicitHeight

            Rectangle {
                id: notifDelegate
                width: parent.width
                radius: 12
                color: theme.cardInner
                border.color: urgencyColor(modelData.urgency)
                border.width: 1

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 12
                    spacing: 6

                    RowLayout {
                        Layout.fillWidth: true
                        Rectangle {
                            width: 4; height: 4; radius: 2
                            color: urgencyColor(modelData.urgency)
                            anchors.verticalCenter: parent.verticalCenter
                        }
                        Item { Layout.fillWidth: true }
                        Text {
                            text: new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })
                            color: theme.textDim
                            font.pixelSize: 9
                            font.family: theme.uiFont
                        }
                        Rectangle {
                            width: 20; height: 20; radius: 6
                            color: "#242429"
                            Text { anchors.centerIn: parent; text: "\uf00d"; color: theme.textMuted; font.pixelSize: 9; font.family: theme.iconFont }
                            MouseArea {
                                anchors.fill: parent
                                cursorShape: Qt.PointingHandCursor
                                onClicked: modelData.dismiss()
                            }
                        }
                    }

                    Text {
                        text: modelData.appName
                        color: theme.accent
                        font.pixelSize: 11
                        font.bold: true
                        font.family: theme.uiFont
                    }

                    Text {
                        text: modelData.summary
                        color: theme.text
                        font.pixelSize: 12
                        font.bold: true
                        font.family: theme.uiFont
                        wrapMode: Text.WordWrap
                    }

                    Text {
                        visible: modelData.body && modelData.body !== ""
                        text: modelData.body
                        color: theme.textMuted
                        font.pixelSize: 10
                        font.family: theme.uiFont
                        wrapMode: Text.WordWrap
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 6
                        Repeater {
                            model: modelData.actions
                            Rectangle {
                                width: 70; height: 22; radius: 6
                                color: theme.controlBg
                                Text {
                                    anchors.centerIn: parent
                                    text: model.title
                                    color: theme.text
                                    font.pixelSize: 9
                                    font.family: theme.uiFont
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: {
                                        if (model.actionKey) modelData.invoke(model.actionKey);
                                        modelData.dismiss();
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Empty state
    Rectangle {
        anchors.fill: parent
        anchors.margins: 16
        visible: notifsTab.hasUnread === false
        color: theme.cardBg
        radius: 18
        border.color: theme.cardBorder
        border.width: 1
        Column {
            anchors.centerIn: parent
            spacing: 8
            Text {
                text: "\uf0f3"
                color: theme.textDim
                font.pixelSize: 34
                font.family: theme.iconFont
            }
            Text {
                text: notifsTab.doNotDisturb ? "Do Not Disturb is on" : "No notifications"
                color: theme.text
                font.pixelSize: 13
                font.bold: true
                font.family: theme.uiFont
            }
            Text {
                text: "Notifications will appear here when they arrive."
                color: theme.textMuted
                font.pixelSize: 10
                font.family: theme.uiFont
            }
        }
    }

    function urgencyColor(u) {
        // NotificationUrgency: Low=0, Normal=1, Critical=2
        if (u === 2) return "#F87171";
        if (u === 1) return theme.accent;
        return theme.textDim;
    }

    function clearAll() {
        var model = notifServer.trackedNotifications;
        for (var i = model.length - 1; i >= 0; i--) {
            model.get(i).dismiss();
        }
    }
}
