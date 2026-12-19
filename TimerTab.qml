import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io

Item {
    id: timerTab
    width: parent.width
    height: parent.height

    property string mode: "Focus" // "Focus" | "Short" | "Long" | "Custom" | "Stopwatch"
    property bool running: false
    property int totalSeconds: 1500
    property int remainingSeconds: 1500
    property int elapsedSeconds: 0
    property int sessionsThisRun: 0
    property var dailyMinutes: ({})
    property int dailyGoalMins: 120

    property int customHours: 0
    property int customMinutes: 10
    property int customSeconds: 0
    property int hoveredDayIndex: -1

    readonly property string statsPath: Quickshell.env("HOME") + "/.config/notch-niri/focus-stats.json"

    readonly property real targetProgress: {
        if (mode === "Stopwatch") return (elapsedSeconds % 60) / 60.0;
        if (totalSeconds <= 0) return 0.0;
        return Math.max(0.0, Math.min(1.0, remainingSeconds / totalSeconds));
    }

    property real smoothProgress: targetProgress
    Behavior on smoothProgress {
        NumberAnimation { duration: 240; easing.type: Easing.OutCubic }
    }

    function formatClock(secs) {
        var s = Math.max(0, Math.floor(secs));
        var h = Math.floor(s / 3600);
        var m = Math.floor((s % 3600) / 60);
        var rem = s % 60;
        var mm = (m < 10 ? "0" : "") + m;
        var ss = (rem < 10 ? "0" : "") + rem;
        return h > 0 ? (h + ":" + mm + ":" + ss) : (mm + ":" + ss);
    }

    FileView {
        id: statsFile
        path: timerTab.statsPath
        blockWrites: false
        onLoaded: {
            try {
                var obj = JSON.parse(text());
                if (obj && typeof obj === "object") timerTab.dailyMinutes = obj;
            } catch (e) {}
        }
    }

    function saveStats() {
        Quickshell.execDetached(["mkdir", "-p", Quickshell.env("HOME") + "/.config/notch-niri"]);
        statsFile.setText(JSON.stringify(dailyMinutes));
    }

    function applyCustomDuration() {
        var secs = customHours * 3600 + customMinutes * 60 + customSeconds;
        if (secs <= 0) secs = 60;
        totalSeconds = secs;
        remainingSeconds = secs;
    }

    function selectMode(m) {
        running = false;
        mode = m;
        if (m === "Focus") { totalSeconds = 25 * 60; remainingSeconds = totalSeconds; }
        else if (m === "Short") { totalSeconds = 5 * 60; remainingSeconds = totalSeconds; }
        else if (m === "Long") { totalSeconds = 15 * 60; remainingSeconds = totalSeconds; }
        else if (m === "Custom") { applyCustomDuration(); }
        else if (m === "Stopwatch") { elapsedSeconds = 0; }
    }

    function resetTimer() {
        running = false;
        if (mode === "Stopwatch") elapsedSeconds = 0;
        else remainingSeconds = totalSeconds;
    }

    function completeSession() {
        running = false;
        var title = mode + " Complete!";
        var body = mode === "Focus"
            ? "Focus session finished. Time for a short break!"
            : (mode + " countdown reached 00:00.");

        if (mode === "Focus") {
            sessionsThisRun++;
            var today = Qt.formatDate(new Date(), "yyyy-MM-dd");
            var next = Object.assign({}, dailyMinutes);
            next[today] = (next[today] || 0) + Math.max(1, Math.round(totalSeconds / 60));
            dailyMinutes = next;
            saveStats();
        }

        if (typeof shell.pushNotification === "function") {
            shell.pushNotification("Notch Timer", title, body, 1);
        }
        Quickshell.execDetached(["notify-send", "-a", "Notch Timer", title, body]);
        resetTimer();
    }

    Timer {
        id: tickTimer
        interval: 1000
        repeat: true
        running: timerTab.running && timerTab.visible
        onTriggered: {
            if (timerTab.mode === "Stopwatch") {
                timerTab.elapsedSeconds++;
            } else if (timerTab.remainingSeconds > 1) {
                timerTab.remainingSeconds--;
            } else {
                timerTab.remainingSeconds = 0;
                timerTab.completeSession();
            }
        }
    }

    readonly property var last7Days: {
        var now = new Date();
        var names = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];
        var out = [];
        for (var offset = -6; offset <= 0; offset++) {
            var d = new Date(now.getFullYear(), now.getMonth(), now.getDate() + offset);
            var key = Qt.formatDate(d, "yyyy-MM-dd");
            out.push({
                label: names[d.getDay()],
                dateStr: Qt.formatDate(d, "d MMM"),
                mins: dailyMinutes[key] || 0,
                isToday: offset === 0
            });
        }
        return out;
    }

    readonly property int todayMinutes: dailyMinutes[Qt.formatDate(new Date(), "yyyy-MM-dd")] || 0
    readonly property int weekMinutes: {
        var sum = 0;
        for (var i = 0; i < last7Days.length; i++) sum += last7Days[i].mins;
        return sum;
    }
    readonly property int currentStreak: {
        var now = new Date();
        var streak = 0;
        for (var offset = 0; offset >= -30; offset--) {
            var d = new Date(now.getFullYear(), now.getMonth(), now.getDate() + offset);
            var key = Qt.formatDate(d, "yyyy-MM-dd");
            if ((dailyMinutes[key] || 0) > 0) streak++;
            else if (offset < 0) break;
        }
        return streak;
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 16; anchors.rightMargin: 16; anchors.topMargin: 8; anchors.bottomMargin: 12
        spacing: 14

        // LEFT COLUMN: Centered Mode Pills + Progress Ring + Transport Controls
        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true

            ColumnLayout {
                anchors.centerIn: parent
                spacing: 8

                // 5 Clean Mode Pills
                Row {
                    id: modeRow
                    Layout.alignment: Qt.AlignHCenter
                    spacing: 6

                    Repeater {
                        model: ["Focus", "Short", "Long", "Custom", "Stopwatch"]
                        Rectangle {
                            readonly property bool active: timerTab.mode === modelData
                            width: mTxt.implicitWidth + 18
                            height: 26
                            radius: 13
                            color: active ? "#E7E7EC" : "#18181D"
                            border.color: active ? "#F2F2F5" : "#2C2C33"
                            border.width: 1

                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: timerTab.selectMode(modelData) }

                            Text {
                                id: mTxt
                                anchors.centerIn: parent
                                text: modelData
                                color: active ? "#111114" : theme.textMuted
                                font.pixelSize: 11
                                font.bold: active
                                font.family: theme.uiFont
                            }
                        }
                    }
                }

                // Center Circular Progress Ring (Canvas renders reliably on Wayland)
                Item {
                    Layout.alignment: Qt.AlignHCenter
                    readonly property int ringSize: (timerTab.mode === "Custom" && !timerTab.running) ? 126 : 146
                    width: ringSize
                    height: ringSize

                    Canvas {
                        id: ringCanvas
                        anchors.fill: parent
                        antialiasing: true

                        readonly property real progress: timerTab.smoothProgress
                        readonly property color ringAccent: theme.accent
                        onProgressChanged: { if (timerTab.visible) requestPaint(); }
                        onRingAccentChanged: { if (timerTab.visible) requestPaint(); }
                        onWidthChanged: { if (timerTab.visible) requestPaint(); }
                        onHeightChanged: { if (timerTab.visible) requestPaint(); }
                        Component.onCompleted: { if (timerTab.visible) requestPaint(); }

                        onPaint: {
                            var ctx = getContext("2d");
                            ctx.clearRect(0, 0, width, height);

                            var cx = width / 2;
                            var cy = height / 2;
                            var radius = (Math.min(width, height) / 2) - 8;
                            var start = -Math.PI / 2;

                            // Background Track
                            ctx.beginPath();
                            ctx.arc(cx, cy, radius, 0, Math.PI * 2, false);
                            ctx.strokeStyle = "#26262E";
                            ctx.lineWidth = 6;
                            ctx.lineCap = "round";
                            ctx.stroke();

                            // Active Progress Arc
                            if (progress > 0.001) {
                                ctx.beginPath();
                                ctx.arc(cx, cy, radius, start, start + (Math.PI * 2 * progress), false);
                                ctx.strokeStyle = ringAccent;
                                ctx.lineWidth = 6;
                                ctx.lineCap = "round";
                                ctx.stroke();
                            }
                        }
                    }

                    Column {
                        anchors.centerIn: parent
                        spacing: 2

                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: timerTab.mode === "Stopwatch"
                                  ? timerTab.formatClock(timerTab.elapsedSeconds)
                                  : timerTab.formatClock(timerTab.remainingSeconds)
                            color: theme.text
                            font.pixelSize: (timerTab.mode === "Custom" && !timerTab.running) ? 24 : 28
                            font.bold: true
                            font.family: theme.uiFont
                            font.features: ({ "tnum": 1 })
                        }

                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: timerTab.mode + " · " + (timerTab.running ? "running" : "paused")
                            color: theme.textMuted
                            font.pixelSize: 10
                            font.family: theme.uiFont
                        }
                    }
                }

                // Compact Scroll/Click Custom Duration Bar (Shown only in Custom mode when paused)
                Row {
                    visible: timerTab.mode === "Custom" && !timerTab.running
                    Layout.alignment: Qt.AlignHCenter
                    spacing: 6
                    Repeater {
                        model: [
                            { unit: "h", step: 1,  max: 23, getVal: function() { return timerTab.customHours; },   setVal: function(v) { timerTab.customHours = v; } },
                            { unit: "m", step: 5,  max: 59, getVal: function() { return timerTab.customMinutes; }, setVal: function(v) { timerTab.customMinutes = v; } },
                            { unit: "s", step: 15, max: 59, getVal: function() { return timerTab.customSeconds; }, setVal: function(v) { timerTab.customSeconds = v; } }
                        ]
                        Rectangle {
                            width: 76; height: 24; radius: 8
                            color: "#18181E"; border.color: "#2A2A34"; border.width: 1
                            WheelHandler {
                                onWheel: (ev) => {
                                    var dir = ev.angleDelta.y > 0 ? 1 : -1;
                                    var next = (modelData.getVal() + dir + (modelData.max + 1)) % (modelData.max + 1);
                                    modelData.setVal(next);
                                    timerTab.applyCustomDuration();
                                    ev.accepted = true;
                                }
                            }
                            RowLayout {
                                anchors.fill: parent; anchors.leftMargin: 6; anchors.rightMargin: 6; spacing: 2
                                Text {
                                    text: "−"; color: theme.textMuted; font.pixelSize: 11; font.bold: true
                                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                                    TapHandler {
                                        onTapped: {
                                            var next = (modelData.getVal() - modelData.step + (modelData.max + 1)) % (modelData.max + 1);
                                            modelData.setVal(next);
                                            timerTab.applyCustomDuration();
                                        }
                                    }
                                }
                                Text {
                                    Layout.fillWidth: true
                                    horizontalAlignment: Text.AlignHCenter
                                    text: (modelData.getVal() < 10 ? "0" : "") + modelData.getVal() + modelData.unit
                                    color: theme.accent
                                    font.pixelSize: 11; font.bold: true; font.family: theme.uiFont
                                }
                                Text {
                                    text: "+"; color: theme.textMuted; font.pixelSize: 11; font.bold: true
                                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                                    TapHandler {
                                        onTapped: {
                                            var next = (modelData.getVal() + modelData.step) % (modelData.max + 1);
                                            modelData.setVal(next);
                                            timerTab.applyCustomDuration();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Vertically Centered Transport Buttons
                Row {
                    Layout.alignment: Qt.AlignHCenter
                    spacing: 20
                    Rectangle {
                        width: 32; height: 32; radius: 16
                        anchors.verticalCenter: parent.verticalCenter
                        color: rstHov.hovered ? "#22222A" : "transparent"
                        HoverHandler { id: rstHov; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: timerTab.resetTimer() }
                        Text { anchors.centerIn: parent; text: "\uf021"; color: theme.textMuted; font.pixelSize: 13; font.family: theme.iconFont }
                    }
                    Rectangle {
                        width: 42; height: 42; radius: 21
                        anchors.verticalCenter: parent.verticalCenter
                        color: timerTab.running ? theme.accent : (playHov.hovered ? "#34343E" : "#26262E")
                        border.color: timerTab.running ? theme.accent : "#383844"
                        border.width: 1
                        HoverHandler { id: playHov; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: timerTab.running = !timerTab.running }
                        Text {
                            anchors.centerIn: parent
                            anchors.horizontalCenterOffset: timerTab.running ? 0 : 1
                            text: timerTab.running ? "\uf04c" : "\uf04b"
                            color: timerTab.running ? "#050505" : theme.text
                            font.pixelSize: 16
                            font.family: theme.iconFont
                        }
                    }
                    Rectangle {
                        width: 32; height: 32; radius: 16
                        anchors.verticalCenter: parent.verticalCenter
                        color: skpHov.hovered ? "#22222A" : "transparent"
                        HoverHandler { id: skpHov; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: timerTab.completeSession() }
                        Text { anchors.centerIn: parent; text: "\uf051"; color: theme.textMuted; font.pixelSize: 13; font.family: theme.iconFont }
                    }
                }
            }
        }
        // RIGHT COLUMN: Interactive 7-Day Focus Analytics & Goal Card
        Rectangle {
            Layout.preferredWidth: 320
            Layout.fillHeight: true
            radius: 16
            color: theme.cardBg
            border.color: theme.cardBorder
            border.width: 1
            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 14
                spacing: 8
                RowLayout {
                    Layout.fillWidth: true
                    Text {
                        text: "FOCUS · LAST 7 DAYS"
                        color: theme.textMuted
                        font.pixelSize: 10
                        font.bold: true
                        font.family: theme.uiFont
                    }
                    Item { Layout.fillWidth: true }
                    Text {
                        visible: timerTab.hoveredDayIndex >= 0 && timerTab.hoveredDayIndex < timerTab.last7Days.length
                        text: timerTab.hoveredDayIndex >= 0
                            ? (timerTab.last7Days[timerTab.hoveredDayIndex].dateStr + ": " + timerTab.last7Days[timerTab.hoveredDayIndex].mins + "m")
                            : ""
                        color: theme.accent
                        font.pixelSize: 10
                        font.bold: true
                        font.family: theme.uiFont
                    }
                }
                Row {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 82
                    spacing: 12
                    Repeater {
                        model: timerTab.last7Days
                        Column {
                            width: 30
                            spacing: 4
                            HoverHandler {
                                onHoveredChanged: {
                                    if (hovered) timerTab.hoveredDayIndex = index;
                                    else if (timerTab.hoveredDayIndex === index) timerTab.hoveredDayIndex = -1;
                                }
                            }
                            Rectangle {
                                width: 14
                                height: 60
                                radius: 5
                                anchors.horizontalCenter: parent.horizontalCenter
                                color: timerTab.hoveredDayIndex === index ? "#383844" : "#2D2D35"
                                Rectangle {
                                    width: parent.width
                                    height: modelData.mins > 0
                                        ? Math.max(6, Math.min(parent.height, Math.round((modelData.mins / timerTab.dailyGoalMins) * parent.height)))
                                        : 0
                                    radius: 5
                                    anchors.bottom: parent.bottom
                                    color: theme.accent
                                }
                            }
                            Text {
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: modelData.label
                                color: modelData.isToday ? theme.accent : theme.textMuted
                                font.pixelSize: 10
                                font.bold: modelData.isToday
                                font.family: theme.uiFont
                            }
                        }
                    }
                }
                // Daily Goal Progress Bar
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 4
                    RowLayout {
                        Layout.fillWidth: true
                        Text {
                            text: "Today: " + timerTab.todayMinutes + " / " + timerTab.dailyGoalMins + " min"
                            color: theme.text
                            font.pixelSize: 11
                            font.bold: true
                            font.family: theme.uiFont
                        }
                        Item { Layout.fillWidth: true }
                        Text {
                            text: Math.min(100, Math.round((timerTab.todayMinutes / timerTab.dailyGoalMins) * 100)) + "%"
                            color: theme.accent
                            font.pixelSize: 10
                            font.bold: true
                            font.family: theme.uiFont
                        }
                    }
                    Rectangle {
                        Layout.fillWidth: true
                        height: 5
                        radius: 3
                        color: "#26262E"
                        Rectangle {
                            width: parent.width * Math.min(1.0, timerTab.todayMinutes / timerTab.dailyGoalMins)
                            height: parent.height
                            radius: 3
                            color: theme.accent
                        }
                    }
                }
                RowLayout {
                    Layout.fillWidth: true
                    Text { text: "Streak: " + timerTab.currentStreak + "d \uf06d"; color: theme.textMuted; font.pixelSize: 10; font.family: theme.uiFont }
                    Item { Layout.fillWidth: true }
                    Text { text: "Run: " + timerTab.sessionsThisRun + " · Week: " + (timerTab.weekMinutes / 60.0).toFixed(1) + "h"; color: theme.textMuted; font.pixelSize: 10; font.family: theme.uiFont }
                }
            }
        }
    }
}