import QtQuick
import QtQuick.Layouts
import Quickshell

Item {
    id: notchHeader

    signal collapse()

    readonly property real btnSize: 24

    width: parent.width
    height: theme.headerH

    SystemClock {
        id: headerClock
        enabled: true
        precision: SystemClock.Seconds
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        spacing: 12

        // Left: icon + label tab strip
        Row {
            id: tabStrip
            Layout.alignment: Qt.AlignVCenter
            spacing: 6

            Repeater {
                model: ["Home", "Media", "Shelf", "Notes", "Calendar"]
                Rectangle {
                    id: tabChip
                    readonly property bool isActive: shell.currentTab === modelData
                    width: 68
                    height: 32
                    radius: 10
                    color: isActive ? theme.chipActiveBg : "transparent"
                    border.color: isActive ? Qt.rgba(0.66, 0.50, 0.98, 0.45) : "transparent"
                    border.width: 1

                    Column {
                        anchors.centerIn: parent
                        spacing: 1
                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: modelData === "Home"  ? "\uf015"
                                : modelData === "Media" ? "\uf001"
                                : modelData === "Shelf" ? "\uf07c"
                                : modelData === "Calendar" ? "\uf073"
                                : "\uf02d"
                            color: tabChip.isActive ? theme.accent : theme.chipInactiveText
                            font.pixelSize: 12
                            font.family: theme.iconFont
                        }
                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: modelData
                            color: tabChip.isActive ? theme.accent : theme.chipInactiveText
                            font.pixelSize: 10
                            font.bold: tabChip.isActive
                            font.family: theme.uiFont
                        }
                    }

                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: shell.selectTab(modelData)
                    }
                }
            }
        }

        Item { Layout.fillWidth: true }

        // Right: date/time + properly sized action pill
        Row {
            id: rightRow
            Layout.alignment: Qt.AlignVCenter
            spacing: 10

            Text {
                anchors.verticalCenter: parent.verticalCenter
                text: Qt.formatDateTime(headerClock.date, "dddd, d MMMM · h:mm:ss AP")
                color: theme.textMuted
                font.pixelSize: 11
                font.family: theme.uiFont
            }

            Rectangle {
                id: actionPill
                width: actionRow.implicitWidth + 8
                height: 30
                radius: 15
                color: theme.darkPill
                border.color: theme.darkPillBorder
                border.width: 1

                Row {
                    id: actionRow
                    anchors.centerIn: parent
                    spacing: 4

                    Rectangle {
                        width: notchHeader.btnSize
                        height: notchHeader.btnSize
                        radius: 8
                        color: shell.userSelected ? theme.chipActiveBg : "#1E1E22"
                        Text { text: "\uf08d"; anchors.centerIn: parent; color: shell.userSelected ? theme.accent : theme.textMuted; font.pixelSize: 11; font.family: theme.iconFont }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: shell.userSelected = !shell.userSelected
                        }
                    }
                    Rectangle {
                        width: notchHeader.btnSize
                        height: notchHeader.btnSize
                        radius: 8
                        color: "#1E1E22"
                        Text { text: "\uf02d"; anchors.centerIn: parent; color: theme.textMuted; font.pixelSize: 11; font.family: theme.iconFont }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: shell.selectTab("Notes")
                        }
                    }
                    Rectangle {
                        width: notchHeader.btnSize
                        height: notchHeader.btnSize
                        radius: 8
                        color: "#1E1E22"
                        Text { text: "\uf00d"; anchors.centerIn: parent; color: theme.textMuted; font.pixelSize: 11; font.family: theme.iconFont }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: notchHeader.collapse()
                        }
                    }
                }
            }
        }
    }
}
