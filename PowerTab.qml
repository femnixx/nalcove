import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.UPower
import Quickshell.Io

Item {
    id: powerTab

    width: parent.width
    height: parent.height

    property string currentProfile: "balanced"
    property int chargeLimit: 100
    property bool hasChargeThreshold: false
    property string batSysPath: ""

    readonly property var bat: UPower.displayDevice
    readonly property bool hasBattery: bat !== null && bat.isLaptopBattery
    readonly property int batPct: hasBattery ? Math.round(bat.percentage * 100) : 100
    readonly property bool isCharging: hasBattery && bat.state === UPowerDeviceState.Charging
    readonly property bool isDischarging: hasBattery && bat.state === UPowerDeviceState.Discharging

    function formatDuration(secs) {
        if (!secs || secs <= 0 || isNaN(secs)) return "--";
        var h = Math.floor(secs / 3600);
        var m = Math.floor((secs % 3600) / 60);
        return h + "h " + m + "m";
    }

    function exec(cmd, args) {
        Quickshell.execDetached(cmd, args);
    }

    // Read active power-profiles-daemon mode on tab open
    Process {
        id: profileReadProc
        running: true
        command: ["powerprofilesctl", "get"]
        stdout: StdioCollector {
            onStreamFinished: {
                var p = text.trim();
                if (p !== "") powerTab.currentProfile = p;
            }
        }
    }

    // Detect sysfs charge_control_end_threshold (BAT0 / BAT1)
    Process {
        id: thresholdReadProc
        running: true
        command: ["sh", "-c", "for f in /sys/class/power_supply/BAT*/charge_control_end_threshold; do if [ -e \"$f\" ]; then printf '%s|%s\\n' \"$f\" \"$(cat \"$f\")\"; break; fi; done"]
        stdout: StdioCollector {
            onStreamFinished: {
                var line = text.trim();
                if (line.indexOf("|") !== -1) {
                    var parts = line.split("|");
                    powerTab.batSysPath = parts[0];
                    powerTab.chargeLimit = parseInt(parts[1], 10) || 100;
                    powerTab.hasChargeThreshold = true;
                }
            }
        }
    }

    function setPowerProfile(profile) {
        powerTab.currentProfile = profile;
        exec("powerprofilesctl", ["set", profile]);
    }

    function setChargeThreshold(limit) {
        if (!powerTab.hasChargeThreshold || powerTab.batSysPath === "") return;
        powerTab.chargeLimit = limit;
        var cmd = "echo " + limit + " > '" + powerTab.batSysPath + "' 2>/dev/null || pkexec sh -c 'echo " + limit + " > \"" + powerTab.batSysPath + "\"'";
        exec("sh", ["-c", cmd]);
    }

    // ---- 3-Column Power & Battery Bento Layout ----
    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 8
        anchors.bottomMargin: 16
        spacing: 12

        // Column 1 — Battery Telemetry Card (280px)
        Rectangle {
            Layout.preferredWidth: 280
            Layout.fillHeight: true
            color: theme.cardBg
            radius: 18
            border.color: theme.cardBorder
            border.width: 1

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 16
                spacing: 10

                RowLayout {
                    Layout.fillWidth: true
                    Text {
                        text: "BATTERY"
                        color: theme.textMuted
                        font.pixelSize: 10
                        font.bold: true
                        font.family: theme.uiFont
                    }
                    Item { Layout.fillWidth: true }
                    Rectangle {
                        width: stateTxt.implicitWidth + 14
                        height: 22
                        radius: 11
                        color: powerTab.isCharging ? theme.chipActiveBg : theme.cardInner
                        border.color: powerTab.isCharging ? theme.accent : theme.cardBorder
                        border.width: 1

                        Text {
                            id: stateTxt
                            anchors.centerIn: parent
                            text: !powerTab.hasBattery ? "AC Power"
                                : powerTab.isCharging ? "Charging"
                                : powerTab.isDischarging ? "On Battery"
                                : "Full"
                            color: powerTab.isCharging ? theme.accent : theme.textMuted
                            font.pixelSize: 10
                            font.bold: true
                            font.family: theme.uiFont
                        }
                    }
                }

                Row {
                    spacing: 8
                    Text {
                        text: powerTab.batPct + "%"
                        color: powerTab.batPct <= 20 && !powerTab.isCharging ? "#F87171" : theme.text
                        font.pixelSize: 36
                        font.bold: true
                        font.family: theme.uiFont
                    }
                    Text {
                        visible: powerTab.isCharging
                        text: "\uf0e7"
                        color: theme.accent
                        font.pixelSize: 18
                        font.family: theme.iconFont
                        anchors.verticalCenter: parent.verticalCenter
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 8
                    radius: 4
                    color: "#242429"
                    clip: true

                    Rectangle {
                        width: parent.width * Math.max(0, Math.min(1, powerTab.batPct / 100.0))
                        height: parent.height
                        radius: 4
                        color: powerTab.batPct <= 20 && !powerTab.isCharging ? "#F87171" : theme.accent
                    }
                }

                Item { Layout.fillHeight: true }

                Rectangle {
                    Layout.fillWidth: true
                    height: 62
                    radius: 12
                    color: theme.cardInner
                    border.color: theme.cardBorder
                    border.width: 1

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 12
                        anchors.rightMargin: 12
                        spacing: 8

                        Column {
                            Layout.fillWidth: true
                            spacing: 2
                            Text { text: "RATE"; color: theme.textDim; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont }
                            Text {
                                text: (powerTab.hasBattery && powerTab.bat.changeRate > 0)
                                      ? powerTab.bat.changeRate.toFixed(1) + " W" : "-- W"
                                color: theme.text
                                font.pixelSize: 12
                                font.bold: true
                                font.family: theme.uiFont
                            }
                        }

                        Column {
                            Layout.fillWidth: true
                            spacing: 2
                            Text {
                                text: powerTab.isCharging ? "TO FULL" : "REMAINING"
                                color: theme.textDim; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont
                            }
                            Text {
                                text: !powerTab.hasBattery ? "Plugged"
                                    : powerTab.isCharging ? powerTab.formatDuration(powerTab.bat.timeToFull)
                                    : powerTab.formatDuration(powerTab.bat.timeToEmpty)
                                color: theme.text
                                font.pixelSize: 12
                                font.bold: true
                                font.family: theme.uiFont
                            }
                        }

                        Column {
                            Layout.fillWidth: true
                            spacing: 2
                            Text { text: "HEALTH"; color: theme.textDim; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont }
                            Text {
                                text: (powerTab.hasBattery && powerTab.bat.healthPercentage > 0)
                                      ? Math.round(powerTab.bat.healthPercentage) + "%" : "Good"
                                color: theme.accent
                                font.pixelSize: 12
                                font.bold: true
                                font.family: theme.uiFont
                            }
                        }
                    }
                }
            }
        }

        // Column 2 — Power Profiles & Max Charge Limiter (350px)
        Rectangle {
            Layout.preferredWidth: 350
            Layout.fillHeight: true
            color: theme.cardBg
            radius: 18
            border.color: theme.cardBorder
            border.width: 1

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 16
                spacing: 12

                Text {
                    text: "PERFORMANCE PROFILE"
                    color: theme.textMuted
                    font.pixelSize: 10
                    font.bold: true
                    font.family: theme.uiFont
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8
                    Repeater {
                        model: [
                            { id: "power-saver", label: "Saver", icon: "\uf06c" },
                            { id: "balanced",    label: "Balanced", icon: "\uf24e" },
                            { id: "performance", label: "Turbo", icon: "\uf0e7" }
                        ]
                        Rectangle {
                            readonly property bool active: powerTab.currentProfile === modelData.id
                            Layout.fillWidth: true
                            height: 64
                            radius: 13
                            color: active ? theme.chipActiveBg : theme.cardInner
                            border.color: active ? theme.accent : theme.cardBorder
                            border.width: active ? 2 : 1
                            Column {
                                anchors.centerIn: parent
                                spacing: 5
                                Text {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    text: modelData.icon
                                    color: active ? theme.accent : theme.textMuted
                                    font.pixelSize: 15
                                    font.family: theme.iconFont
                                }
                                Text {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    text: modelData.label
                                    color: active ? theme.text : theme.textMuted
                                    font.pixelSize: 11
                                    font.bold: active
                                    font.family: theme.uiFont
                                }
                            }
                            MouseArea {
                                anchors.fill: parent
                                cursorShape: Qt.PointingHandCursor
                                onClicked: powerTab.setPowerProfile(modelData.id)
                            }
                        }
                    }
                }

                Item { Layout.fillHeight: true }

                Rectangle {
                    Layout.fillWidth: true
                    height: 82
                    radius: 13
                    color: theme.cardInner
                    border.color: theme.cardBorder
                    border.width: 1
                    ColumnLayout {
                        anchors.fill: parent
                        anchors.margins: 12
                        spacing: 8
                        RowLayout {
                            Layout.fillWidth: true
                            Column {
                                spacing: 1
                                Text {
                                    text: "MAX CHARGE LIMIT"
                                    color: theme.text
                                    font.pixelSize: 11
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                                Text {
                                    text: powerTab.hasChargeThreshold
                                        ? "Protects battery lifespan when plugged in"
                                        : "Sysfs charge threshold not exposed by kernel"
                                    color: theme.textDim
                                    font.pixelSize: 10
                                    font.family: theme.uiFont
                                }
                            }
                            Item { Layout.fillWidth: true }
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 8
                            enabled: powerTab.hasChargeThreshold
                            opacity: enabled ? 1.0 : 0.45
                            Rectangle {
                                readonly property bool is80: powerTab.chargeLimit <= 80
                                Layout.fillWidth: true
                                height: 28
                                radius: 8
                                color: is80 ? theme.accent : theme.controlBg
                                border.color: is80 ? theme.accent : theme.rimLight
                                Text {
                                    anchors.centerIn: parent
                                    text: "80% Conservation"
                                    color: is80 ? "#050505" : theme.text
                                    font.pixelSize: 11
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: powerTab.setChargeThreshold(80)
                                }
                            }
                            Rectangle {
                                readonly property bool is100: powerTab.chargeLimit > 80
                                Layout.fillWidth: true
                                height: 28
                                radius: 8
                                color: is100 ? theme.accent : theme.controlBg
                                border.color: is100 ? theme.accent : theme.rimLight
                                Text {
                                    anchors.centerIn: parent
                                    text: "100% Full Charge"
                                    color: is100 ? "#050505" : theme.text
                                    font.pixelSize: 11
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: powerTab.setChargeThreshold(100)
                                }
                            }
                        }
                    }
                }
            }
        }

        // Column 3 — Session & System Power Actions (2x2 Grid)
        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            color: theme.cardBg
            radius: 18
            border.color: theme.cardBorder
            border.width: 1
            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 16
                spacing: 10

                Text {
                    text: "SESSION"
                    color: theme.textMuted
                    font.pixelSize: 10
                    font.bold: true
                    font.family: theme.uiFont
                }

                GridLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    columns: 2
                    rowSpacing: 8
                    columnSpacing: 8
                    Repeater {
                        model: [
                            { label: "Lock",     icon: "\uf023", accentColor: theme.accent, cmd: ["loginctl", "lock-session"] },
                            { label: "Suspend",  icon: "\uf186", accentColor: theme.text,   cmd: ["systemctl", "suspend"] },
                            { label: "Reboot",   icon: "\uf01e", accentColor: "#FBBF24",    cmd: ["systemctl", "reboot"] },
                            { label: "Shutdown", icon: "\uf011", accentColor: "#F87171",    cmd: ["systemctl", "poweroff"] }
                        ]
                        Rectangle {
                            Layout.fillWidth: true
                            Layout.fillHeight: true
                            radius: 13
                            color: theme.cardInner
                            border.color: theme.cardBorder
                            border.width: 1

                            Column {
                                anchors.centerIn: parent
                                spacing: 6
                                Text {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    text: modelData.icon
                                    color: modelData.accentColor
                                    font.pixelSize: 16
                                    font.family: theme.iconFont
                                }
                                Text {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    text: modelData.label
                                    color: theme.text
                                    font.pixelSize: 11
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                            }
                            MouseArea {
                                anchors.fill: parent
                                cursorShape: Qt.PointingHandCursor
                                onClicked: exec(modelData.cmd[0], modelData.cmd.slice(1))
                            }
                        }
                    }
                }
            }
        }
    }
}
