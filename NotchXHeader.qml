import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.UPower

Item {
    id: notchHeader

    signal collapse()

    readonly property real btnSize: 24

    width: parent.width
    height: theme.headerH

    SystemClock {
        id: headerClock
        enabled: true
        precision: SystemClock.Minutes
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 12
        anchors.rightMargin: 12
        spacing: 8

        // Left: Compact icon + label tab strip for all 10 tabs
        Row {
            id: tabStrip
            Layout.alignment: Qt.AlignVCenter
            spacing: 3

            Repeater {
                model: ["Home", "Media", "Shelf", "Notes", "Calendar", "Clipboard", "Audio", "Connect", "Power", "Notifs"]
                Rectangle {
                    id: tabChip
                    readonly property bool isActive: shell.currentTab === modelData
                    width: 56
                    height: 32
                    radius: 9
                    color: isActive ? theme.chipActiveBg : "transparent"
                    border.color: isActive ? Qt.rgba(0.66, 0.50, 0.98, 0.45) : "transparent"
                    border.width: 1

                    Column {
                        anchors.centerIn: parent
                        spacing: 1
                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: modelData === "Home"      ? "\uf015"
                                : modelData === "Media"     ? "\uf001"
                                : modelData === "Shelf"     ? "\uf07c"
                                : modelData === "Notes"     ? "\uf02d"
                                : modelData === "Calendar"  ? "\uf073"
                                : modelData === "Clipboard" ? "\uf0ea"
                                : modelData === "Audio"     ? "\uf1de"
                                : modelData === "Connect"   ? "\uf1eb"
                                : modelData === "Power"     ? "\uf0e7"
                                : "\uf0f3"
                            color: tabChip.isActive ? theme.accent : theme.chipInactiveText
                            font.pixelSize: 11
                            font.family: theme.iconFont
                        }
                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: modelData
                            color: tabChip.isActive ? theme.accent : theme.chipInactiveText
                            font.pixelSize: 9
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

        // Right: Live Battery Pill + Clock + Window Action Pill
        Row {
            id: rightRow
            Layout.alignment: Qt.AlignVCenter
            spacing: 8

            // Clickable Battery Indicator Pill
            Rectangle {
                readonly property var bat: UPower.displayDevice
                readonly property int pct: (bat && bat.isLaptopBattery) ? Math.round(bat.percentage * 100) : 100
                readonly property bool chg: bat && bat.state === UPowerDeviceState.Charging
                visible: bat !== null && bat.isLaptopBattery
                anchors.verticalCenter: parent.verticalCenter
                width: batRow.implicitWidth + 12
                height: 26
                radius: 13
                color: chg ? theme.chipActiveBg : theme.darkPill
                border.color: chg ? theme.accent : (pct <= 20 ? "#F87171" : theme.darkPillBorder)
                border.width: 1

                Row {
                    id: batRow
                    anchors.centerIn: parent
                    spacing: 4
                    Text {
                        text: chg ? "\uf0e7" : "\uf240"
                        color: chg ? theme.accent : (pct <= 20 ? "#F87171" : theme.textMuted)
                        font.pixelSize: 10
                        font.family: theme.iconFont
                    }
                    Text {
                        text: pct + "%"
                        color: theme.text
                        font.pixelSize: 10
                        font.bold: true
                        font.family: theme.uiFont
                    }
                }

                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: shell.selectTab("Power")
                }
            }

            Text {
                anchors.verticalCenter: parent.verticalCenter
                text: Qt.formatDateTime(headerClock.date, "ddd d MMM · h:mm AP")
                color: theme.textMuted
                font.pixelSize: 11
                font.family: theme.uiFont
            }

            Rectangle {
                id: actionPill
                width: actionRow.implicitWidth + 8
                height: 28
                radius: 14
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
