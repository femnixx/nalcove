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
    property bool chargeLimit80: false
    property bool hasChargeThreshold: false
    property string batSysPath: ""

    readonly property var bat: UPower.displayDevice
    readonly property bool hasBattery: bat !== null && bat.isLaptopBattery
    readonly property int batPct: hasBattery ? Math.round(bat.percentage * 100) : 100
    readonly property bool isCharging: hasBattery && bat.state === UPowerDeviceState.Charging
    readonly property bool isDischarging: hasBattery && bat.state === UPowerDeviceState.Discharging

    Component.onCompleted: powerHwReadProc.running = true

    onVisibleChanged: {
        if (visible) {
            powerHwReadProc.running = false;
            powerHwReadProc.running = true;
        }
    }

    function formatDuration(secs) {
        if (!secs || secs <= 0 || isNaN(secs)) return "--";
        var h = Math.floor(secs / 3600);
        var m = Math.floor((secs % 3600) / 60);
        return h + "h " + m + "m";
    }

    function exec(cmd, args) {
        Quickshell.execDetached([cmd].concat(args || []));
    }

    // Read actual hardware state on tab open (profile + charge threshold + conservation mode)
    Process {
        id: powerHwReadProc
        running: false
        command: [
            "sh", "-c",
            "printf 'PROF\\n'; powerprofilesctl get 2>/dev/null || cat /sys/firmware/acpi/platform_profile 2>/dev/null || echo balanced; " +
            "printf 'THRESH\\n'; cat /sys/class/power_supply/BAT*/charge_control_end_threshold 2>/dev/null | head -n1; " +
            "printf 'CONS\\n'; cat /sys/bus/platform/drivers/ideapad_acpi/VPC2004:00/conservation_mode 2>/dev/null | head -n1"
        ]
        stdout: StdioCollector {
            onStreamFinished: {
                var lines = text.split(/\r?\n/);
                var section = "";
                for (var i = 0; i < lines.length; i++) {
                    var l = lines[i].trim();
                    if (l === "PROF" || l === "THRESH" || l === "CONS") { section = l; continue; }
                    if (section === "PROF" && l !== "") {
                        powerTab.currentProfile = (l === "power-saver" || l === "low-power") ? "Saver"
                                               : (l === "performance") ? "Turbo" : "Balanced";
                    } else if (section === "THRESH" && l !== "") {
                        powerTab.chargeLimit = parseInt(l, 10) || 100;
                        powerTab.chargeLimit80 = (powerTab.chargeLimit <= 85);
                        powerTab.hasChargeThreshold = true;
                    } else if (section === "CONS" && l !== "") {
                        powerTab.chargeLimit80 = (l === "1");
                        powerTab.chargeLimit = l === "1" ? 80 : 100;
                        powerTab.hasChargeThreshold = true;
                    }
                }
            }
        }
    }

    function setPerformanceProfile(label) {
        powerTab.currentProfile = label;
        var ppd = (label === "Saver") ? "power-saver" : (label === "Turbo" ? "performance" : "balanced");
        var acpi = (label === "Saver") ? "low-power" : (label === "Turbo" ? "performance" : "balanced");
        var cmd = "if command -v powerprofilesctl >/dev/null 2>&1; then powerprofilesctl set " + ppd + "; " +
                  "elif [ -w /sys/firmware/acpi/platform_profile ]; then echo " + acpi + " > /sys/firmware/acpi/platform_profile; fi";
        Quickshell.execDetached(["sh", "-c", cmd]);
    }

    function setChargeLimit(limit80) {
        powerTab.chargeLimit80 = limit80;
        var pct = limit80 ? "80" : "100";
        var cons = limit80 ? "1" : "0";
        var cmd =
            "for f in /sys/class/power_supply/BAT*/charge_control_end_threshold; do " +
            "  [ -e \"$f\" ] && (echo " + pct + " > \"$f\" 2>/dev/null || pkexec sh -c \"echo " + pct + " > '$f'\"); " +
            "done; " +
            "for c in /sys/bus/platform/drivers/ideapad_acpi/VPC2004:00/conservation_mode; do " +
            "  [ -e \"$c\" ] && (echo " + cons + " > \"$c\" 2>/dev/null || pkexec sh -c \"echo " + cons + " > '$c'\"); " +
            "done";
        Quickshell.execDetached(["sh", "-c", cmd]);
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
                        color: powerTab.isCharging ? theme.chipActiveBg : (!powerTab.isDischarging ? "#13241C" : theme.cardInner)
                        border.color: powerTab.isCharging ? theme.accent : (!powerTab.isDischarging ? "#34D399" : theme.cardBorder)
                        border.width: 1

                        Text {
                            id: stateTxt
                            anchors.centerIn: parent
                            text: powerTab.isCharging ? "Charging"
                                : powerTab.isDischarging ? "Discharging"
                                : "Normal · AC"
                            color: powerTab.isCharging ? theme.accent : (!powerTab.isDischarging ? "#34D399" : theme.textMuted)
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
                        color: powerTab.batPct <= 20 && powerTab.isDischarging ? "#F87171" : theme.text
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
                        color: powerTab.batPct <= 20 && powerTab.isDischarging ? "#F87171" : theme.accent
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
                                text: powerTab.isCharging ? powerTab.formatDuration(powerTab.bat.timeToFull)
                                    : powerTab.isDischarging ? powerTab.formatDuration(powerTab.bat.timeToEmpty)
                                    : "Plugged"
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
                            readonly property bool active: powerTab.currentProfile === modelData.label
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
                                    font.pixelSize: 16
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
                                onClicked: powerTab.setPerformanceProfile(modelData.label)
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
                                        ? (powerTab.chargeLimit80 ? "80% Conservation active" : "100% Full Charge active")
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
                                Layout.fillWidth: true
                                height: 28
                                radius: 8
                                color: powerTab.chargeLimit80 ? theme.accent : theme.controlBg
                                border.color: powerTab.chargeLimit80 ? theme.accent : theme.rimLight
                                Text {
                                    anchors.centerIn: parent
                                    text: "80% Conservation"
                                    color: powerTab.chargeLimit80 ? "#050505" : theme.text
                                    font.pixelSize: 11
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: powerTab.setChargeLimit(true)
                                }
                            }
                            Rectangle {
                                Layout.fillWidth: true
                                height: 28
                                radius: 8
                                color: !powerTab.chargeLimit80 ? theme.accent : theme.controlBg
                                border.color: !powerTab.chargeLimit80 ? theme.accent : theme.rimLight
                                Text {
                                    anchors.centerIn: parent
                                    text: "100% Full Charge"
                                    color: !powerTab.chargeLimit80 ? "#050505" : theme.text
                                    font.pixelSize: 11
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: powerTab.setChargeLimit(false)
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
                            { label: "Lock",     icon: "\uf023", accentColor: theme.accent, action: "lock" },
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
                                onClicked: {
                                    if (modelData.action === "lock") {
                                        shell.lockSession();
                                    } else {
                                        powerTab.exec(modelData.cmd[0], modelData.cmd.slice(1));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
