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

    readonly property int maxSamples: 30
    property var cpuHistory: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    property var memHistory: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    property var netRxHistory: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    property var netTxHistory: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]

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

    function pushHistory(arr, val) {
        var next = arr.slice(1);
        next.push(val);
        return next;
    }

    Timer {
        id: pollTimer
        interval: 1500
        repeat: true
        running: systemTab.visible
        triggeredOnStart: true
        onTriggered: refreshAll()
    }

    Timer {
        id: diskPollTimer
        interval: 30000
        repeat: true
        running: systemTab.visible
        triggeredOnStart: true
        onTriggered: diskProc.running = true
    }

    onVisibleChanged: {
        if (visible) {
            refreshAll();
            diskPollTimer.running = true;
        } else {
            diskPollTimer.running = false;
        }
    }

    function refreshAll() {
        cpuProc.running = true;
        memProc.running = true;
        netProc.running = true;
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

                        var pct = Math.max(0, Math.min(100, Math.round(100 * (totalDelta - idleDelta) / totalDelta)));
                        systemTab.cpuUsage = pct;
                        systemTab.cpuUserPct = Math.max(0, Math.round(100 * userDelta / totalDelta));
                        systemTab.cpuSysPct = Math.max(0, Math.round(100 * sysDelta / totalDelta));
                        systemTab.cpuIdlePct = Math.max(0, Math.round(100 * idleDelta / totalDelta));
                        systemTab.cpuHistory = systemTab.pushHistory(systemTab.cpuHistory, pct);
                        systemTab.cpuError = false;
                        if (systemTab.visible) cpuGraph.requestPaint();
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
                        var pct = Math.round(100 * memUsed / memTotal);
                        systemTab.memUsage = pct;
                        systemTab.memUsedStr = systemTab.formatBytes(memUsed);
                        systemTab.memTotalStr = systemTab.formatBytes(memTotal);
                        systemTab.memHistory = systemTab.pushHistory(systemTab.memHistory, pct);
                        systemTab.memError = false;
                        if (systemTab.visible) memGraph.requestPaint();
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
        command: ["sh", "-c", "awk '/^[^ ]+:/ {iface=$1; gsub(/:$/, \"\", iface); rx[iface]=$2; tx[iface]=$10} END {for (i in rx) if (i!=\"lo\") print i \"|\" rx[i] \"|\" tx[i]}' /proc/net/dev"]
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
                            bestIface = parts[0].replace(":", "");
                        }
                    }
                }
                if (bestIface !== "") {
                    var rxRate = 0;
                    var txRate = 0;
                    if (systemTab._prevRx >= 0 && bestIface === systemTab.netIface) {
                        rxRate = Math.max(0, (bestRx - systemTab._prevRx) / 1.5);
                        txRate = Math.max(0, (bestTx - systemTab._prevTx) / 1.5);
                    }
                    systemTab.netRxRate = rxRate;
                    systemTab.netTxRate = txRate;
                    systemTab.netRxHistory = systemTab.pushHistory(systemTab.netRxHistory, rxRate);
                    systemTab.netTxHistory = systemTab.pushHistory(systemTab.netTxHistory, txRate);
                    systemTab._prevRx = bestRx;
                    systemTab._prevTx = bestTx;
                    systemTab.netIface = bestIface;
                    systemTab.netTotalBytes = bestRx + bestTx;
                    systemTab.netError = false;
                    if (systemTab.visible) netGraph.requestPaint();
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

    function paintSparkline(ctx, w, h, data, maxVal, lineColor, fillTop, fillBottom) {
        if (!data || data.length < 2) return;
        var stepX = w / (data.length - 1);
        var padY = 3;
        var drawH = Math.max(1, h - padY * 2);

        function yFor(v) {
            var norm = Math.max(0, Math.min(1, v / maxVal));
            return h - padY - (norm * drawH);
        }

        if (fillTop) {
            var grad = ctx.createLinearGradient(0, 0, 0, h);
            grad.addColorStop(0, fillTop);
            grad.addColorStop(1, fillBottom || "transparent");
            ctx.beginPath();
            ctx.moveTo(0, h);
            ctx.lineTo(0, yFor(data[0]));
            for (var i = 1; i < data.length; i++) {
                var prevX = (i - 1) * stepX;
                var prevY = yFor(data[i - 1]);
                var curX = i * stepX;
                var curY = yFor(data[i]);
                var midX = (prevX + curX) / 2;
                ctx.bezierCurveTo(midX, prevY, midX, curY, curX, curY);
            }
            ctx.lineTo(w, h);
            ctx.closePath();
            ctx.fillStyle = grad;
            ctx.fill();
        }

        ctx.beginPath();
        ctx.moveTo(0, yFor(data[0]));
        for (var j = 1; j < data.length; j++) {
            var px = (j - 1) * stepX;
            var py = yFor(data[j - 1]);
            var cx = j * stepX;
            var cy = yFor(data[j]);
            var mx = (px + cx) / 2;
            ctx.bezierCurveTo(mx, py, mx, cy, cx, cy);
        }
        ctx.strokeStyle = lineColor;
        ctx.lineWidth = 1.8;
        ctx.lineCap = "round";
        ctx.lineJoin = "round";
        ctx.stroke();
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 6
        anchors.bottomMargin: 10
        spacing: 8

        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: 96
            spacing: 8

            Rectangle {
                Layout.fillWidth: true
                Layout.fillHeight: true
                radius: 13
                color: "#131317"
                border.color: "#222228"
                border.width: 1

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 10
                    spacing: 4

                    RowLayout {
                        Layout.fillWidth: true
                        Row {
                            spacing: 6
                            Text { text: "\uf2db"; color: theme.accent; font.pixelSize: 11; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                            Text { text: "CPU"; color: theme.textMuted; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont; anchors.verticalCenter: parent.verticalCenter }
                        }
                        Item { Layout.fillWidth: true }
                        Text {
                            text: systemTab.cpuError ? "N/A" : (systemTab.cpuUsage + "%")
                            color: systemTab.cpuError ? theme.warn : theme.text
                            font.pixelSize: 14
                            font.bold: true
                            font.family: theme.uiFont
                        }
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        radius: 7
                        color: "#0E0E12"
                        border.color: "#1C1C23"
                        border.width: 1
                        clip: true

                        Canvas {
                            id: cpuGraph
                            anchors.fill: parent
                            antialiasing: true
                            onWidthChanged: requestPaint()
                            onHeightChanged: requestPaint()
                            onPaint: {
                                var ctx = getContext("2d");
                                ctx.clearRect(0, 0, width, height);
                                var c = systemTab.cpuUsage >= 80 ? "#F87171" : (systemTab.cpuUsage >= 50 ? "#FBBF24" : theme.accent);
                                systemTab.paintSparkline(ctx, width, height, systemTab.cpuHistory, 100, c, Qt.rgba(c.r, c.g, c.b, 0.25), "transparent");
                            }
                        }
                    }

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
                                Text { text: modelData.label; color: theme.textDim; font.pixelSize: 8; font.bold: true; font.family: theme.uiFont }
                                Text { text: modelData.val; color: theme.textMuted; font.pixelSize: 9; font.family: theme.uiFont }
                            }
                        }
                    }
                }
            }

            Rectangle {
                Layout.fillWidth: true
                Layout.fillHeight: true
                radius: 13
                color: "#131317"
                border.color: "#222228"
                border.width: 1

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 10
                    spacing: 4

                    RowLayout {
                        Layout.fillWidth: true
                        Row {
                            spacing: 6
                            Text { text: "\uf538"; color: "#60A5FA"; font.pixelSize: 11; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                            Text { text: "MEMORY"; color: theme.textMuted; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont; anchors.verticalCenter: parent.verticalCenter }
                        }
                        Item { Layout.fillWidth: true }
                        Text {
                            text: systemTab.memError ? "N/A" : (systemTab.memUsage + "%")
                            color: systemTab.memError ? theme.warn : theme.text
                            font.pixelSize: 14
                            font.bold: true
                            font.family: theme.uiFont
                        }
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        radius: 7
                        color: "#0E0E12"
                        border.color: "#1C1C23"
                        border.width: 1
                        clip: true

                        Canvas {
                            id: memGraph
                            anchors.fill: parent
                            antialiasing: true
                            onWidthChanged: requestPaint()
                            onHeightChanged: requestPaint()
                            onPaint: {
                                var ctx = getContext("2d");
                                ctx.clearRect(0, 0, width, height);
                                var c = systemTab.memUsage >= 85 ? "#F87171" : (systemTab.memUsage >= 60 ? "#FBBF24" : "#60A5FA");
                                systemTab.paintSparkline(ctx, width, height, systemTab.memHistory, 100, c, Qt.rgba(0.38, 0.65, 0.98, 0.25), "transparent");
                            }
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        Text {
                            text: systemTab.memUsedStr + " / " + systemTab.memTotalStr
                            color: theme.textMuted
                            font.pixelSize: 9
                            font.family: theme.uiFont
                        }
                        Item { Layout.fillWidth: true }
                        Row {
                            spacing: 4
                            Text { text: "SWAP"; color: theme.textDim; font.pixelSize: 8; font.bold: true; font.family: theme.uiFont }
                            Text { text: systemTab.swapUsage + "%"; color: theme.textMuted; font.pixelSize: 9; font.family: theme.uiFont }
                        }
                    }
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 52
            radius: 13
            color: "#131317"
            border.color: "#222228"
            border.width: 1

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 12
                anchors.rightMargin: 12
                spacing: 12

                Row {
                    spacing: 8
                    Rectangle {
                        width: 28; height: 28; radius: 8
                        color: "#1A1A22"
                        anchors.verticalCenter: parent.verticalCenter
                        Text {
                            anchors.centerIn: parent
                            text: "\uf1eb"
                            color: theme.accent
                            font.pixelSize: 11
                            font.family: theme.iconFont
                        }
                    }
                    Column {
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: 1
                        Text { text: "NETWORK"; color: theme.textDim; font.pixelSize: 8; font.bold: true; font.family: theme.uiFont }
                        Text { text: systemTab.netIface || "Offline"; color: theme.text; font.pixelSize: 11; font.bold: true; font.family: theme.uiFont }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 34
                    radius: 7
                    color: "#0E0E12"
                    border.color: "#1C1C23"
                    border.width: 1
                    clip: true

                    Canvas {
                        id: netGraph
                        anchors.fill: parent
                        antialiasing: true
                        onWidthChanged: requestPaint()
                        onHeightChanged: requestPaint()
                        onPaint: {
                            var ctx = getContext("2d");
                            ctx.clearRect(0, 0, width, height);
                            var peak = 10240;
                            for (var i = 0; i < systemTab.netRxHistory.length; i++) {
                                peak = Math.max(peak, systemTab.netRxHistory[i], systemTab.netTxHistory[i]);
                            }
                            systemTab.paintSparkline(ctx, width, height, systemTab.netRxHistory, peak, "#34D399", "rgba(52, 211, 153, 0.22)", "transparent");
                            systemTab.paintSparkline(ctx, width, height, systemTab.netTxHistory, peak, "#FBBF24", "rgba(251, 191, 36, 0.16)", "transparent");
                        }
                    }
                }

                Row {
                    spacing: 5
                    Text { text: "\uf063"; color: "#34D399"; font.pixelSize: 10; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                    Column {
                        Text { text: "DOWN"; color: theme.textDim; font.pixelSize: 8; font.bold: true; font.family: theme.uiFont }
                        Text { text: systemTab.formatSpeed(systemTab.netRxRate); color: theme.text; font.pixelSize: 11; font.bold: true; font.family: theme.uiFont }
                    }
                }

                Rectangle { width: 1; height: 22; color: "#222228" }

                Row {
                    spacing: 5
                    Text { text: "\uf062"; color: "#FBBF24"; font.pixelSize: 10; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                    Column {
                        Text { text: "UP"; color: theme.textDim; font.pixelSize: 8; font.bold: true; font.family: theme.uiFont }
                        Text { text: systemTab.formatSpeed(systemTab.netTxRate); color: theme.text; font.pixelSize: 11; font.bold: true; font.family: theme.uiFont }
                    }
                }

                Rectangle { width: 1; height: 22; color: "#222228" }

                Column {
                    Text { text: "SESSION"; color: theme.textDim; font.pixelSize: 8; font.bold: true; font.family: theme.uiFont }
                    Text { text: systemTab.formatBytes(systemTab.netTotalBytes); color: theme.textMuted; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont }
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            radius: 13
            color: "#131317"
            border.color: "#222228"
            border.width: 1

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 10
                spacing: 6

                RowLayout {
                    Layout.fillWidth: true
                    Row {
                        spacing: 6
                        Text { text: "\uf0a0"; color: theme.textMuted; font.pixelSize: 10; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                        Text { text: "STORAGE"; color: theme.textMuted; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont; anchors.verticalCenter: parent.verticalCenter }
                    }
                    Item { Layout.fillWidth: true }
                    Text {
                        text: systemTab.diskUsage.length + (systemTab.diskUsage.length === 1 ? " mount" : " mounts")
                        color: theme.textDim
                        font.pixelSize: 9
                        font.family: theme.uiFont
                    }
                }

                ListView {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 5
                    clip: true
                    boundsBehavior: Flickable.StopAtBounds
                    model: systemTab.diskUsage
                    ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
                    delegate: Rectangle {
                        width: ListView.view.width
                        height: 28
                        radius: 8
                        color: "#18181E"
                        border.color: "#24242C"
                        border.width: 1

                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 10
                            anchors.rightMargin: 10
                            spacing: 10

                            Text {
                                text: modelData.mount
                                color: theme.text
                                font.pixelSize: 10
                                font.bold: true
                                font.family: theme.uiFont
                                elide: Text.ElideRight
                                Layout.preferredWidth: 80
                            }

                            Rectangle {
                                Layout.fillWidth: true
                                height: 5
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
                                font.pixelSize: 9
                                font.family: theme.uiFont
                                Layout.preferredWidth: 125
                                horizontalAlignment: Text.AlignRight
                            }
                        }
                    }
                }
            }
        }
    }
}