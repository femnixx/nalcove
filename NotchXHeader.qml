import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.UPower
import Quickshell.Io

Item {
    id: notchHeader

    signal collapse()

    property bool moreExpanded: false
    property int sysBatPct: -1
    property bool sysBatCharging: false

    readonly property real btnSize: 24

    readonly property var uBat: UPower.displayDevice
    readonly property int batPct: (uBat && uBat.percentage > 0)
                                ? Math.round(uBat.percentage * 100)
                                : sysBatPct
    readonly property bool batCharging: (uBat && uBat.state === UPowerDeviceState.Charging) || sysBatCharging
    readonly property bool hasBattery: batPct >= 0

    width: parent.width
    implicitHeight: moreExpanded ? 84 : 46
    height: implicitHeight

    SystemClock {
        id: headerClock
        enabled: true
        precision: SystemClock.Minutes
    }

    // Reliable sysfs fallback so battery % ALWAYS shows even if UPower.displayDevice.isLaptopBattery is false
    Process {
        id: sysBatProc
        running: true
        command: ["sh", "-c", "for d in /sys/class/power_supply/BAT*; do [ -f \"$d/capacity\" ] && printf '%s|%s\\n' \"$(cat \"$d/capacity\")\" \"$(cat \"$d/status\")\" && break; done"]
        stdout: StdioCollector {
            onStreamFinished: {
                var parts = text.trim().split("|");
                if (parts.length >= 1 && parts[0] !== "") {
                    var val = parseInt(parts[0], 10);
                    if (!isNaN(val)) notchHeader.sysBatPct = val;
                    if (parts.length >= 2) {
                        notchHeader.sysBatCharging = (parts[1].trim() === "Charging");
                    }
                }
            }
        }
    }

    function iconForTab(name) {
        if (name === "Home")      return "\uf015";
        if (name === "Media")     return "\uf001";
        if (name === "Shelf")     return "\uf07c";
        if (name === "Notes")     return "\uf02d";
        if (name === "Calendar")  return "\uf073";
        if (name === "Audio")     return "\uf1de";
        if (name === "Clipboard") return "\uf0ea";
        if (name === "Connect")   return "\uf1eb";
        if (name === "Power")     return "\uf0e7";
        if (name === "Notifs")    return "\uf0f3";
        return "\uf141";
    }

    function batGlyph(pct, chg) {
        if (chg) return "\uf0e7";
        if (pct >= 85) return "\uf240";
        if (pct >= 60) return "\uf241";
        if (pct >= 35) return "\uf242";
        if (pct >= 15) return "\uf243";
        return "\uf244";
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 6
        anchors.bottomMargin: 4
        spacing: 4

        // ---- Row 1: 6 Primary Tabs + More Toggle | Date/Time + Battery + Action Pill ----
        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: 34
            spacing: 10

            Row {
                Layout.alignment: Qt.AlignVCenter
                spacing: 4

                Repeater {
                    model: ["Home", "Media", "Shelf", "Notes", "Calendar", "Audio"]
                    Rectangle {
                        id: primaryChip
                        readonly property bool isActive: shell.currentTab === modelData
                        width: 62
                        height: 32
                        radius: 10
                        color: isActive ? theme.chipActiveBg : (pHover.hovered ? "#17171C" : "transparent")
                        border.color: isActive ? Qt.rgba(0.66, 0.50, 0.98, 0.45) : "transparent"
                        border.width: 1

                        HoverHandler { id: pHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: shell.selectTab(modelData) }

                        Column {
                            anchors.centerIn: parent
                            spacing: 1
                            Text {
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: notchHeader.iconForTab(modelData)
                                color: primaryChip.isActive ? theme.accent : theme.chipInactiveText
                                font.pixelSize: 12
                                font.family: theme.iconFont
                            }
                            Text {
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: modelData
                                color: primaryChip.isActive ? theme.accent : theme.chipInactiveText
                                font.pixelSize: 10
                                font.bold: primaryChip.isActive
                                font.family: theme.uiFont
                            }
                        }
                    }
                }

                // "More ▾" Button to Toggle Row 2 (Just like NotchX!)
                Rectangle {
                    readonly property bool hasActiveSecondary: ["Clipboard", "Connect", "Power", "Notifs"].indexOf(shell.currentTab) !== -1
                    width: 54
                    height: 32
                    radius: 10
                    color: (notchHeader.moreExpanded || hasActiveSecondary) ? theme.chipActiveBg : (mHover.hovered ? "#17171C" : "transparent")
                    border.color: hasActiveSecondary ? Qt.rgba(0.66, 0.50, 0.98, 0.45) : "transparent"
                    border.width: 1

                    HoverHandler { id: mHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: notchHeader.moreExpanded = !notchHeader.moreExpanded }

                    Column {
                        anchors.centerIn: parent
                        spacing: 1
                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: notchHeader.moreExpanded ? "\uf077" : "\uf141"
                            color: (notchHeader.moreExpanded || parent.parent.hasActiveSecondary) ? theme.accent : theme.chipInactiveText
                            font.pixelSize: 12
                            font.family: theme.iconFont
                        }
                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: "More"
                            color: (notchHeader.moreExpanded || parent.parent.hasActiveSecondary) ? theme.accent : theme.chipInactiveText
                            font.pixelSize: 10
                            font.bold: parent.parent.hasActiveSecondary
                            font.family: theme.uiFont
                        }
                    }
                }
            }

            Item { Layout.fillWidth: true }

            // Right: Date/Time + Guaranteed Working Battery Readout + Action Pill
            Row {
                Layout.alignment: Qt.AlignVCenter
                spacing: 10

                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: Qt.formatDateTime(headerClock.date, "ddd d MMM · h:mm AP")
                    color: theme.textMuted
                    font.pixelSize: 11
                    font.family: theme.uiFont
                }

                // Working Battery Readout ("80% 🔋")
                Rectangle {
                    visible: notchHeader.hasBattery
                    anchors.verticalCenter: parent.verticalCenter
                    width: batRow.implicitWidth + 14
                    height: 26
                    radius: 13
                    color: notchHeader.batCharging ? theme.chipActiveBg : theme.darkPill
                    border.color: notchHeader.batCharging ? theme.accent : (notchHeader.batPct <= 20 ? "#F87171" : theme.darkPillBorder)
                    border.width: 1

                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: shell.selectTab("Power") }

                    Row {
                        id: batRow
                        anchors.centerIn: parent
                        spacing: 5
                        Text {
                            text: notchHeader.batPct + "%"
                            color: notchHeader.batPct <= 20 && !notchHeader.batCharging ? "#F87171" : theme.text
                            font.pixelSize: 11
                            font.bold: true
                            font.family: theme.uiFont
                            anchors.verticalCenter: parent.verticalCenter
                        }
                        Text {
                            text: notchHeader.batGlyph(notchHeader.batPct, notchHeader.batCharging)
                            color: notchHeader.batCharging ? theme.accent : (notchHeader.batPct <= 20 ? "#F87171" : theme.textMuted)
                            font.pixelSize: 11
                            font.family: theme.iconFont
                            anchors.verticalCenter: parent.verticalCenter
                        }
                    }
                }

                // Window Action Pill (Pin, Notes, Close)
                Rectangle {
                    anchors.verticalCenter: parent.verticalCenter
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
                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: shell.userSelected = !shell.userSelected }
                            Text { text: "\uf08d"; anchors.centerIn: parent; color: shell.userSelected ? theme.accent : theme.textMuted; font.pixelSize: 11; font.family: theme.iconFont }
                        }
                        Rectangle {
                            width: notchHeader.btnSize
                            height: notchHeader.btnSize
                            radius: 8
                            color: "#1E1E22"
                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: shell.selectTab("Notes") }
                            Text { text: "\uf02d"; anchors.centerIn: parent; color: theme.textMuted; font.pixelSize: 11; font.family: theme.iconFont }
                        }
                        Rectangle {
                            width: notchHeader.btnSize
                            height: notchHeader.btnSize
                            radius: 8
                            color: "#1E1E22"
                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: notchHeader.collapse() }
                            Text { text: "\uf00d"; anchors.centerIn: parent; color: theme.textMuted; font.pixelSize: 11; font.family: theme.iconFont }
                        }
                    }
                }
            }
        }
        // ---- Row 2: Secondary Tabs (Revealed When "More" Is Toggled, Matching NotchX!) ----
        Row {
            visible: notchHeader.moreExpanded
            Layout.fillWidth: true
            Layout.preferredHeight: 34
            spacing: 6
            Repeater {
                model: ["Clipboard", "Connect", "Power", "Notifs"]
                Rectangle {
                    id: secChip
                    readonly property bool isActive: shell.currentTab === modelData
                    width: 66
                    height: 32
                    radius: 10
                    color: isActive ? theme.chipActiveBg : (sHover.hovered ? "#17171C" : "#111115")
                    border.color: isActive ? Qt.rgba(0.66, 0.50, 0.98, 0.45) : "#1F1F26"
                    border.width: 1
                    HoverHandler { id: sHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: shell.selectTab(modelData) }
                    Column {
                        anchors.centerIn: parent
                        spacing: 1
                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: notchHeader.iconForTab(modelData)
                            color: secChip.isActive ? theme.accent : theme.chipInactiveText
                            font.pixelSize: 12
                            font.family: theme.iconFont
                        }
                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: modelData
                            color: secChip.isActive ? theme.accent : theme.chipInactiveText
                            font.pixelSize: 10
                            font.bold: secChip.isActive
                            font.family: theme.uiFont
                        }
                    }
                }
            }
        }
    }
}
