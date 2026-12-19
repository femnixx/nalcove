import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.UPower
import Quickshell.Io

Item {
    id: notchHeader

    signal collapse()

    property bool moreExpanded: true
    property int sysBatPct: -1
    property bool sysBatCharging: false
    property bool sysAcOnline: false

    readonly property real btnSize: 24

    readonly property var uBat: UPower.displayDevice
    readonly property int batPct: (uBat && uBat.percentage > 0)
                                ? Math.round(uBat.percentage * 100)
                                : sysBatPct
    readonly property bool batCharging: (uBat && uBat.state === UPowerDeviceState.Charging) || sysBatCharging
    readonly property bool onAc: batCharging || sysAcOnline || (uBat && uBat.state === UPowerDeviceState.FullyCharged)
    readonly property bool hasBattery: batPct >= 0

    width: parent.width
    implicitHeight: moreExpanded ? 68 : 38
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

    // AC online detection so the pill turns green whenever on AC (e.g. held at charge limit)
    Process {
        id: acProc
        running: true
        command: ["sh", "-c", "for f in /sys/class/power_supply/AC*/online /sys/class/power_supply/ACAD/online; do [ -f \"$f\" ] && cat \"$f\" && break; done; echo 0"]
        stdout: StdioCollector {
            onStreamFinished: {
                var v = parseInt(text.trim(), 10);
                if (!isNaN(v)) notchHeader.sysAcOnline = (v === 1);
            }
        }
    }

    Timer {
        id: batRefreshTimer
        interval: 5000
        repeat: true
        running: true
        onTriggered: {
            sysBatProc.running = false;
            sysBatProc.running = true;
            acProc.running = false;
            acProc.running = true;
        }
    }

    function iconForTab(name) {
        if (name === "Home")      return "\uf015";
        if (name === "Media")     return "\uf001";
        if (name === "Shelf")     return "\uf07c";
        if (name === "Notes")     return "\uf02d";
        if (name === "Calendar")  return "\uf073";
        if (name === "Audio")     return "\uf1de";
        if (name === "Timer")     return "\uf017";
        if (name === "Apps")      return "\uf00a";
        if (name === "Wallpaper") return "\uf03e";
        if (name === "Clipboard") return "\uf0ea";
        if (name === "Network")   return "\uf1eb";
        if (name === "Power")     return "\uf0e7";
        if (name === "Notifs")    return "\uf0f3";
        if (name === "Bluetooth") return "\uf294";
        if (name === "Weather")   return "\uf0c2";
        if (name === "System")    return "\uf085";
        if (name === "Monitor")   return "\uf108";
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

    // Battery pill state color: on AC/charging = green; low battery = yellow→orange→red; discharging normal = gray
    function batColor() {
        if (notchHeader.onAc) return "#34D399";
        if (notchHeader.batPct <= 10) return "#F87171";
        if (notchHeader.batPct <= 20) return "#FBBF24";
        if (notchHeader.batPct <= 35) return "#F59E0B";
        return "#8e8e93";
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
            Layout.preferredHeight: 30
            spacing: 8

            Row {
                Layout.alignment: Qt.AlignVCenter
                spacing: 4

                Repeater {
                    model: ["Home", "Media", "Shelf", "Notes", "Calendar", "Audio", "Timer", "Apps", "Wallpaper", "System", "Monitor"]
                    Rectangle {
                        id: primaryChip
                        readonly property bool isActive: shell.currentTab === modelData
                        width: 50
                        height: 28
                        radius: 8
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
                                font.pixelSize: 10
                                font.family: theme.iconFont
                            }
                            Text {
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: modelData
                                color: primaryChip.isActive ? theme.accent : theme.chipInactiveText
                                font.pixelSize: 8
                                font.bold: primaryChip.isActive
                                font.family: theme.uiFont
                            }
                        }
                    }
                }

                // "More ▾" Button to Toggle Row 2
                Rectangle {
                    readonly property bool hasActiveSecondary: ["Clipboard", "Bluetooth", "Network", "Power", "Notifs", "Weather", "System", "Monitor"].indexOf(shell.currentTab) !== -1
                    width: 50
                    height: 28
                    radius: 9
                    color: (notchHeader.moreExpanded || hasActiveSecondary) ? "#2A2534" : (mHover.hovered ? "#1A1A20" : "transparent")
                    border.color: (notchHeader.moreExpanded || hasActiveSecondary) ? "#5A4A78" : (mHover.hovered ? "#2E2E36" : "transparent")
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

            // Right: Column with Date/Battery/ActionPill on top, SystemTray below
            ColumnLayout {
                Layout.alignment: Qt.AlignRight | Qt.AlignTop
                spacing: 6

                // Top Row: Date/Time + Battery Readout + Action Pill
                Row {
                    Layout.alignment: Qt.AlignRight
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
                        color: notchHeader.batColor()
                        border.color: notchHeader.batColor()
                        border.width: 1

                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: shell.selectTab("Power") }

                        Row {
                            id: batRow
                            anchors.centerIn: parent
                            spacing: 5
                            Text {
                                text: notchHeader.batPct + "%"
                                color: "#FFFFFF"
                                font.pixelSize: 11
                                font.bold: true
                                font.family: theme.uiFont
                                anchors.verticalCenter: parent.verticalCenter
                            }
                            Text {
                                text: notchHeader.batGlyph(notchHeader.batPct, notchHeader.batCharging)
                                color: "#FFFFFF"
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

                // Second Row: SystemTray right below Date & Battery
                SystemTray {
                    Layout.alignment: Qt.AlignRight
                }
            }
        }
        // ---- Row 2: Secondary Tabs (Revealed When "More" Is Toggled, Matching NotchX!) ----
        RowLayout {
            visible: notchHeader.moreExpanded
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.preferredHeight: 34
            spacing: 10
                Repeater {
                    model: ["Clipboard", "Bluetooth", "Network", "Power", "Notifs", "Weather", "System", "Monitor"]
                    Rectangle {
                        readonly property bool isActive: shell.currentTab === modelData
                        width: 50
                        height: 28
                        radius: 8
                        color: isActive ? theme.chipActiveBg : "transparent"
                        border.color: isActive ? Qt.rgba(0.66, 0.50, 0.98, 0.45) : "transparent"
                        border.width: 1

                        Column {
                            anchors.centerIn: parent
                            spacing: 1
                            Text {
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: notchHeader.iconForTab(modelData)
                                color: isActive ? theme.accent : theme.chipInactiveText
                                font.pixelSize: 10
                                font.family: theme.iconFont
                            }
                            Text {
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: modelData
                                color: isActive ? theme.accent : theme.chipInactiveText
                                font.pixelSize: 8
                                font.bold: isActive
                                font.family: theme.uiFont
                            }
                        }

                        TapHandler { onTapped: shell.selectTab(modelData) }
                }
            }
        }
    }
}
