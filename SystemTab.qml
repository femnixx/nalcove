import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io

Item {
    id: systemTab

    width: parent.width
    height: parent.height

    property int cpuUsage: 0
    property int cpuUserPct: 0
    property int cpuSysPct: 0
    property int cpuIdlePct: 100

    property int memUsage: 0
    property string memUsedStr: "0 GB"
    property string memTotalStr: "0 GB"
    property int swapUsage: 0

    property real netRxRate: 0
    property real netTxRate: 0
    property real netTotalBytes: 0
    property string netIface: ""

    property var diskUsage: []
    property bool cpuError: false
    property bool memError: false
    property bool netError: false
    property bool diskError: false

    property real _prevTotal: 0
    property real _prevIdle: 0
    property real _prevUser: 0
    property real _prevSys: 0
    property real _prevRx: -1
    property real _prevTx: -1

    Timer {
        id: pollTimer
        interval: 2000
        repeat: true
        running: systemTab.visible
        onTriggered: refreshAll()
    }

    onVisibleChanged: {
        if (visible) {
            refreshAll();
        }
    }

    function refreshAll() {
        cpuProc.running = true;
        memProc.running = true;
        netProc.running = true;
        diskProc.running = true;
    }

    Process {
        id: cpuProc
        running: false
        command: ["sh", "-c", "grep '^cpu ' /proc/stat"]
        stdout: StdioCollector {
            onStreamFinished: {
                var parts = text.trim().split(/\s+/);
                if (parts.length >= 8) {
                    var user = parseInt(parts[1], 10) + parseInt(parts[2], 10);
                    var sys = parseInt(parts[3], 10) + parseInt(parts[6], 10) + parseInt(parts[7], 10);
                    var idle = parseInt(parts[4], 10) + parseInt(parts[5], 10);
                    var total = user + sys + idle;

                    var totalDelta = total - systemTab._prevTotal;
                    if (systemTab._prevTotal > 0 && totalDelta > 0) {
                        var idleDelta = idle - systemTab._prevIdle;
                        var userDelta = user - systemTab._prevUser;
                        var sysDelta = sys - systemTab._prevSys;

                        systemTab.cpuUsage = Math.max(0, Math.min(100, Math.round(100 * (totalDelta - idleDelta) / totalDelta)));
                        systemTab.cpuUserPct = Math.max(0, Math.round(100 * userDelta / totalDelta));
                        systemTab.cpuSysPct = Math.max(0, Math.round(100 * sysDelta / totalDelta));
                        systemTab.cpuIdlePct = Math.max(0, Math.round(100 * idleDelta / totalDelta));
                        systemTab.cpuError = false;
                    }
                    systemTab._prevTotal = total;
                    systemTab._prevIdle = idle;
                    systemTab._prevUser = user;
                    systemTab._prevSys = sys;
                } else {
                    systemTab.cpuError = true;
                }
            }
        }
    }

    Process {
        id: memProc
        running: false
        command: ["sh", "-c", "free -b | awk '/^Mem:/ {printf \"%d|%d\", $3, $2} /^Swap:/ {printf \"|%d|%d\", $3, $2}'"]
        stdout: StdioCollector {
            onStreamFinished: {
                var parts = text.trim().split("|");
                if (parts.length >= 4) {
                    var memUsed = parseInt(parts[0], 10);
                    var memTotal = parseInt(parts[1], 10);
                    var swapUsed = parseInt(parts[2], 10);
                    var swapTotal = parseInt(parts[3], 10);

                    if (memTotal > 0) {
                        systemTab.memUsage = Math.round(100 * memUsed / memTotal);
                        systemTab.memUsedStr = systemTab.formatBytes(memUsed);
                        systemTab.memTotalStr = systemTab.formatBytes(memTotal);
                        systemTab.memError = false;
                    } else {
                        systemTab.memError = true;
                    }
                    systemTab.swapUsage = swapTotal > 0 ? Math.round(100 * swapUsed / swapTotal) : 0;
                } else {
                    systemTab.memError = true;
                }
            }
        }
    }

    Process {
        id: netProc
        running: false
        command: ["sh", "-c", "awk '/^[^ ]+:/ {iface=$1; gsub(/:$/, \"\", iface); rx[$1]=$2; tx[$1]=$10} END {for (i in rx) if (i!=\"lo\") print i \"|\" rx[i] \"|\" tx[i]}' /proc/net/dev"]
        stdout: StdioCollector {
            onStreamFinished: {
                var lines = text.trim().split("\n");
                var bestIface = "";
                var bestRx = 0, bestTx = 0;
                for (var i = 0; i < lines.length; i++) {
                    var parts = lines[i].split("|");
                    if (parts.length >= 3) {
                        var rx = parseInt(parts[1], 10);
                        var tx = parseInt(parts[2], 10);
                        if (rx + tx >= bestRx + bestTx) {
                            bestRx = rx;
                            bestTx = tx;
                            bestIface = parts[0];
                        }
                    }
                }
                if (bestIface !== "") {
                    if (systemTab._prevRx >= 0 && bestIface === systemTab.netIface) {
                        systemTab.netRxRate = Math.max(0, (bestRx - systemTab._prevRx) / 2.0);
                        systemTab.netTxRate = Math.max(0, (bestTx - systemTab._prevTx) / 2.0);
                    }
                    systemTab._prevRx = bestRx;
                    systemTab._prevTx = bestTx;
                    systemTab.netIface = bestIface;
                    systemTab.netTotalBytes = bestRx + bestTx;
                    systemTab.netError = false;
                } else {
                    systemTab.netError = true;
                }
            }
        }
    }

    Process {
        id: diskProc
        running: false
        command: ["sh", "-c", "df -h --output=target,pcent,used,avail,size -x tmpfs -x devtmpfs -x squashfs -x efivarfs 2>/dev/null | tail -n +2"]
        stdout: StdioCollector {
            onStreamFinished: {
                var lines = text.trim().split("\n");
                var next = [];
                for (var i = 0; i < lines.length; i++) {
                    var parts = lines[i].trim().split(/\s+/);
                    if (parts.length >= 5) {
                        var pct = parseInt(parts[1].replace("%", ""), 10);
                        if (!isNaN(pct)) {
                            next.push({
                                mount: parts[0],
                                used: parts[2],
                                avail: parts[3],
                                size: parts[4],
                                pct: pct
                            });
                        }
                    }
                }
                systemTab.diskUsage = next;
                systemTab.diskError = (next.length === 0);
            }
        }
    }

    function formatBytes(bytes) {
        if (bytes >= 1099511627776) return (bytes / 1099511627776).toFixed(1) + " TB";
        if (bytes >= 1073741824) return (bytes / 1073741824).toFixed(1) + " GB";
        if (bytes >= 1048576) return (bytes / 1048576).toFixed(1) + " MB";
        if (bytes >= 1024) return (bytes / 1024).toFixed(0) + " KB";
        return bytes + " B";
    }

    function formatSpeed(bps) {
        if (bps >= 1073741824) return (bps / 1073741824).toFixed(1) + " GB/s";
        if (bps >= 1048576) return (bps / 1048576).toFixed(1) + " MB/s";
        if (bps >= 1024) return (bps / 1024).toFixed(1) + " KB/s";
        return Math.round(bps) + " B/s";
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 8
        anchors.bottomMargin: 14
        spacing: 10

        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: 108
            spacing: 10

            Rectangle {
                Layout.fillWidth: true
                Layout.fillHeight: true
                radius: 14
                color: "#131317"
                border.color: "#222228"
                border.width: 1

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 14
                    spacing: 8

                    RowLayout {
                        Layout.fillWidth: true
                        Row {
                            spacing: 6
                            Text { text: "\uf2db"; color: theme.accent; font.pixelSize: 12; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                            Text { text: "CPU"; color: theme.textMuted; font.pixelSize: 11; font.bold: true; font.family: theme.uiFont; anchors.verticalCenter: parent.verticalCenter }
                        }
                        Item { Layout.fillWidth: true }
                        Text {
                            text: systemTab.cpuError ? "N/A" : (systemTab.cpuUsage + "%")
                            color: systemTab.cpuError ? theme.warn : theme.text
                            font.pixelSize: 16
                            font.bold: true
                            font.family: theme.uiFont
                        }
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        height: 6
                        radius: 3
                        color: "#1E1E24"
                        clip: true

                        Rectangle {
                            width: parent.width * (systemTab.cpuUsage / 100.0)
                            height: parent.height
                            radius: 3
                            color: systemTab.cpuUsage >= 80 ? "#F87171" : (systemTab.cpuUsage >= 50 ? "#FBBF24" : theme.accent)
                            Behavior on width { NumberAnimation { duration: 400; easing.type: Easing.OutCubic } }
                        }
                    }

                    Item { Layout.fillHeight: true }
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 8
                        Repeater {
                            model: [
                                { label: "USER", val: systemTab.cpuUserPct + "%" },
                                { label: "SYS", val: systemTab.cpuSysPct + "%" },
                                { label: "IDLE", val: systemTab.cpuIdlePct + "%" }
                            ]
                            Row {
                                spacing: 4
                                Layout.fillWidth: true
                                Text { text: modelData.label; color: theme.textDim; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont }
                                Text { text: modelData.val; color: theme.textMuted; font.pixelSize: 10; font.family: theme.uiFont }
                            }
                        }
                    }
                }
            }

            Rectangle {
                Layout.fillWidth: true
                Layout.fillHeight: true
                radius: 14
                color: "#131317"
                border.color: "#222228"
                border.width: 1

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 14
                    spacing: 8

                    RowLayout {
                        Layout.fillWidth: true
                        Row {
                            spacing: 6
                            Text { text: "\uf538"; color: "#60A5FA"; font.pixelSize: 12; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                            Text { text: "MEMORY"; color: theme.textMuted; font.pixelSize: 11; font.bold: true; font.family: theme.uiFont; anchors.verticalCenter: parent.verticalCenter }
                        }
                        Item { Layout.fillWidth: true }
                        Text {
                            text: systemTab.memError ? "N/A" : (systemTab.memUsage + "%")
                            color: systemTab.memError ? theme.warn : theme.text
                            font.pixelSize: 16
                            font.bold: true
                            font.family: theme.uiFont
                        }
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        height: 6
                        radius: 3
                        color: "#1E1E24"
                        clip: true
                        Rectangle {
                            width: parent.width * (systemTab.memUsage / 100.0)
                            height: parent.height
                            radius: 3
                            color: systemTab.memUsage >= 85 ? "#F87171" : (systemTab.memUsage >= 60 ? "#FBBF24" : "#60A5FA")
                            Behavior on width { NumberAnimation { duration: 400; easing.type: Easing.OutCubic } }
                        }
                    }

                    Item { Layout.fillHeight: true }
                    RowLayout {
                        Layout.fillWidth: true
                        Text {
                            text: systemTab.memUsedStr + " / " + systemTab.memTotalStr
                            color: theme.textMuted
                            font.pixelSize: 10
                            font.family: theme.uiFont
                        }
                        Item { Layout.fillWidth: true }
                        Row {
                            spacing: 4
                            Text { text: "SWAP"; color: theme.textDim; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont }
                            Text { text: systemTab.swapUsage + "%"; color: theme.textMuted; font.pixelSize: 10; font.family: theme.uiFont }
                        }
                    }
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 62
            radius: 14
            color: "#131317"
            border.color: "#222228"
            border.width: 1

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 14
                anchors.rightMargin: 14
                spacing: 14

                Row {
                    spacing: 8
                    Rectangle {
                        width: 30; height: 30; radius: 8
                        color: "#1A1A22"
                        anchors.verticalCenter: parent.verticalCenter
                        Text {
                            anchors.centerIn: parent
                            text: "\uf1eb"
                            color: theme.accent
                            font.pixelSize: 12
                            font.family: theme.iconFont
                        }
                    }
                    Column {
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: 1
                        Text { text: "NETWORK"; color: theme.textDim; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont }
                        Text { text: systemTab.netIface || "Offline"; color: theme.text; font.pixelSize: 11; font.bold: true; font.family: theme.uiFont }
                    }
                }

                Item { Layout.fillWidth: true }

                Row {
                    spacing: 6
                    Text { text: "\uf063"; color: "#34D399"; font.pixelSize: 11; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                    Column {
                        Text { text: "DOWN"; color: theme.textDim; font.pixelSize: 8; font.bold: true; font.family: theme.uiFont }
                        Text { text: systemTab.formatSpeed(systemTab.netRxRate); color: theme.text; font.pixelSize: 12; font.bold: true; font.family: theme.uiFont }
                    }
                }

                Rectangle { width: 1; height: 24; color: "#222228" }

                Row {
                    spacing: 6
                    Text { text: "\uf062"; color: "#FBBF24"; font.pixelSize: 11; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                    Column {
                        Text { text: "UP"; color: theme.textDim; font.pixelSize: 8; font.bold: true; font.family: theme.uiFont }
                        Text { text: systemTab.formatSpeed(systemTab.netTxRate); color: theme.text; font.pixelSize: 12; font.bold: true; font.family: theme.uiFont }
                    }
                }

                Rectangle { width: 1; height: 24; color: "#222228" }

                Column {
                    Text { text: "SESSION"; color: theme.textDim; font.pixelSize: 8; font.bold: true; font.family: theme.uiFont }
                    Text { text: systemTab.formatBytes(systemTab.netTotalBytes); color: theme.textMuted; font.pixelSize: 11; font.bold: true; font.family: theme.uiFont }
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            radius: 14
            color: "#131317"
            border.color: "#222228"
            border.width: 1

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 14
                spacing: 8

                RowLayout {
                    Layout.fillWidth: true
                    Row {
                        spacing: 6
                        Text { text: "\uf0a0"; color: theme.textMuted; font.pixelSize: 11; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                        Text { text: "STORAGE"; color: theme.textMuted; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont; anchors.verticalCenter: parent.verticalCenter }
                    }
                    Item { Layout.fillWidth: true }
                    Text {
                        text: systemTab.diskUsage.length + (systemTab.diskUsage.length === 1 ? " mount" : " mounts")
                        color: theme.textDim
                        font.pixelSize: 10
                        font.family: theme.uiFont
                    }
                }

                ListView {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 6
                    clip: true
                    boundsBehavior: Flickable.StopAtBounds
                    model: systemTab.diskUsage
                    ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
                    delegate: Rectangle {
                        width: ListView.view.width
                        height: 36
                        radius: 10
                        color: "#18181E"
                        border.color: "#24242C"
                        border.width: 1

                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 12
                            anchors.rightMargin: 12
                            spacing: 12

                            Text {
                                text: modelData.mount
                                color: theme.text
                                font.pixelSize: 11
                                font.bold: true
                                font.family: theme.uiFont
                                elide: Text.ElideRight
                                Layout.preferredWidth: 85
                            }

                            Rectangle {
                                Layout.fillWidth: true
                                height: 6
                                radius: 3
                                color: "#25252E"
                                Layout.alignment: Qt.AlignVCenter
                                clip: true

                                Rectangle {
                                    width: parent.width * (modelData.pct / 100.0)
                                    height: parent.height
                                    radius: 3
                                    color: modelData.pct >= 90 ? "#F87171" : (modelData.pct >= 70 ? "#FBBF24" : theme.accent)
                                }
                            }

                            Text {
                                text: modelData.used + " / " + modelData.size + " (" + modelData.pct + "%)"
                                color: theme.textMuted
                                font.pixelSize: 10
                                font.family: theme.uiFont
                                Layout.preferredWidth: 135
                                horizontalAlignment: Text.AlignRight
                            }
                        }
                    }
                }
            }
        }
    }
}