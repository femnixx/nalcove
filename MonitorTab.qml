import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import Quickshell.Wayland

Item {
    id: monitorTab

    width: parent.width
    height: parent.height

    property var monitors: []
    property int selectedMonitorIdx: 0
    property bool refreshing: false
    property var brightnessMap: ({})

    function refreshMonitors() {
        refreshing = true;
        niriProc.running = false;
        niriProc.running = true;
        brightnessProc.running = false;
        brightnessProc.running = true;
    }

    Component.onCompleted: {
        refreshMonitors();
        monitorRefreshTimer.running = true;
    }
    onVisibleChanged: { if (visible) refreshMonitors(); }

    Timer {
        id: monitorRefreshTimer
        interval: 10000
        repeat: true
        running: false
        onTriggered: refreshMonitors()
    }

    Process {
        id: niriProc
        running: false
        command: ["niri", "msg", "-j", "outputs"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    var obj = JSON.parse(text);
                    var next = [];
                    var keys = Object.keys(obj);
                    for (var i = 0; i < keys.length; i++) {
                        var key = keys[i];
                        var o = obj[key];
                        var logical = o.logical || null;
                        var modes = o.modes || [];
                        var curIdx = (typeof o.current_mode === "number") ? o.current_mode : 0;
                        var curMode = (modes.length > 0 && modes[curIdx]) ? modes[curIdx] : { width: 1920, height: 1080, refresh_rate: 60000 };
                        var curHz = curMode.refresh_rate ? (curMode.refresh_rate / 1000.0).toFixed(2) : "60.00";

                        var formattedModes = [];
                        for (var m = 0; m < modes.length; m++) {
                            var md = modes[m];
                            var hz = md.refresh_rate ? (md.refresh_rate / 1000.0).toFixed(2) : "60.00";
                            formattedModes.push({
                                width: md.width,
                                height: md.height,
                                hz: hz,
                                label: md.width + " × " + md.height + " @ " + hz + " Hz",
                                modeArg: md.width + "x" + md.height + "@" + hz,
                                isCurrent: m === curIdx
                            });
                        }

                        var bKeys = Object.keys(monitorTab.brightnessMap);
                        var bInfo = null;
                        for (var b = 0; b < bKeys.length; b++) {
                            var dev = bKeys[b];
                            if (dev.toLowerCase().indexOf((o.name || key).toLowerCase().replace(/[^a-z0-9]/gi, "")) !== -1 ||
                                (o.name || key).toLowerCase().indexOf(dev.toLowerCase().replace(/[^a-z0-9]/gi, "")) !== -1 ||
                                bKeys.length === 1) {
                                bInfo = monitorTab.brightnessMap[dev];
                                break;
                            }
                        }

                        next.push({
                            name: o.name || key,
                            make: o.make || "",
                            modelName: o.model || "",
                            serial: o.serial || "",
                            enabled: logical !== null,
                            x: logical ? (logical.x || 0) : 0,
                            y: logical ? (logical.y || 0) : 0,
                            width: logical ? (logical.width || curMode.width) : curMode.width,
                            height: logical ? (logical.height || curMode.height) : curMode.height,
                            scale: logical ? (logical.scale || 1.0) : 1.0,
                            transform: logical ? (logical.transform || "Normal") : "Normal",
                            currentModeLabel: curMode.width + " × " + curMode.height + " @ " + curHz + " Hz",
                            modes: formattedModes,
                            brightnessDev: bInfo ? bInfo.dev : "",
                            brightness: bInfo ? bInfo.pct : -1
                        });
                    }
                    monitorTab.monitors = next;
                    if (next.length === 0) {
                        monitorTab.selectedMonitorIdx = -1;
                    } else if (monitorTab.selectedMonitorIdx < 0 || monitorTab.selectedMonitorIdx >= next.length) {
                        monitorTab.selectedMonitorIdx = 0;
                    }
                } catch (e) {
                    console.warn("[MonitorTab] JSON parse error: " + e);
                    monitorTab.monitors = [];
                }
                monitorTab.refreshing = false;
            }
        }
        stderr: StdioCollector {
            onStreamFinished: {
                if (text && text.trim()) console.warn("[MonitorTab] niriProc stderr: " + text);
                monitorTab.refreshing = false;
            }
        }
    }

    Process {
        id: brightnessProc
        running: false
        command: ["sh", "-c", "for d in /sys/class/backlight/*; do [ -f \"$d/brightness\" ] && [ -f \"$d/max_brightness\" ] && printf '%s|%s|%s\\n' \"$(basename \"$d\")\" \"$(cat \"$d/brightness\")\" \"$(cat \"$d/max_brightness\")\"; done"]
        stdout: StdioCollector {
            onStreamFinished: {
                var lines = text.trim().split("\n");
                var map = {};
                for (var i = 0; i < lines.length; i++) {
                    var parts = lines[i].split("|");
                    if (parts.length === 3) {
                        var cur = parseInt(parts[1], 10);
                        var max = parseInt(parts[2], 10);
                        if (max > 0) {
                            map[parts[0]] = { dev: parts[0], pct: Math.round(100 * cur / max) };
                        }
                    }
                }
                monitorTab.brightnessMap = map;
            }
        }
    }

    Timer {
        id: postActionRefresh
        interval: 300
        repeat: false
        onTriggered: monitorTab.refreshMonitors()
    }

    function runNiriOutput(args) {
        Quickshell.execDetached(["niri", "msg", "output"].concat(args));
        postActionRefresh.restart();
    }

    function setBrightness(dev, pct) {
        if (!dev) return;
        var cmd = "brightnessctl -d '" + dev + "' set " + Math.round(pct) + "% 2>/dev/null";
        Quickshell.execDetached(["sh", "-c", cmd]);
        // Also try sysfs fallback
        var sysfsCmd = "echo " + Math.round(pct / 100.0 * 255) + " > /sys/class/backlight/" + dev + "/brightness 2>/dev/null";
        Quickshell.execDetached(["sh", "-c", sysfsCmd]);
        postActionRefresh.restart();
    }

    property int positionVersion: 0

    function updatePositionLocally(idx, newX, newY) {
        var copy = monitors.slice();
        var m = Object.assign({}, copy[idx]);
        m.x = Math.round(newX);
        m.y = Math.round(newY);
        copy[idx] = m;
        monitors = copy;
        positionVersion++;
    }

    readonly property var selectedMon: (selectedMonitorIdx >= 0 && selectedMonitorIdx < monitors.length) ? monitors[selectedMonitorIdx] : null

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 8
        anchors.bottomMargin: 14
        spacing: 12

        // ============================================================
        // LEFT PANEL: wdisplays Arrangement Canvas + Output Selector
        // ============================================================
        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            radius: 14
            color: "#131317"
            border.color: "#222228"
            border.width: 1

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 12
                spacing: 8

                RowLayout {
                    Layout.fillWidth: true
                    Row {
                        spacing: 6
                        Text { text: "\uf108"; color: theme.accent; font.pixelSize: 11; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                        Text { text: "DISPLAYS"; color: theme.textMuted; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont; anchors.verticalCenter: parent.verticalCenter }
                        Text { text: monitorTab.monitors.length; color: theme.textDim; font.pixelSize: 10; font.family: theme.uiFont; anchors.verticalCenter: parent.verticalCenter }
                    }
                    Item { Layout.fillWidth: true }
                    Text { text: "Drag screens to arrange"; color: theme.textDim; font.pixelSize: 9; font.family: theme.uiFont }
                    Rectangle {
                        width: 24; height: 24; radius: 7
                        color: "#18181E"
                        border.color: monitorTab.refreshing ? theme.accent : "#26262C"
                        border.width: 1
                        HoverHandler { id: refHov; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: monitorTab.refreshMonitors() }
                        Text { anchors.centerIn: parent; text: "\uf021"; color: refHov.hovered ? theme.accent : theme.textMuted; font.pixelSize: 10; font.family: theme.iconFont }
                    }
                }

                // Interactive wdisplays Arrangement Canvas
                Rectangle {
                    id: canvasBox
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    radius: 10
                    color: "#0C0C10"
                    border.color: "#1E1E26"
                    border.width: 1
                    clip: true

                    readonly property var bounds: {
                        if (monitorTab.monitors.length === 0) return { minX: 0, minY: 0, maxX: 1920, maxY: 1080 };
                        var minX = 999999, minY = 999999, maxX = -999999, maxY = -999999;
                        for (var i = 0; i < monitorTab.monitors.length; i++) {
                            var m = monitorTab.monitors[i];
                            minX = Math.min(minX, m.x);
                            minY = Math.min(minY, m.y);
                            maxX = Math.max(maxX, m.x + m.width);
                            maxY = Math.max(maxY, m.y + m.height);
                        }
                        return { minX: minX, minY: minY, maxX: maxX, maxY: maxY };
                    }
                    readonly property real fitScale: {
                        var totalW = Math.max(1, bounds.maxX - bounds.minX);
                        var totalH = Math.max(1, bounds.maxY - bounds.minY);
                        return Math.max(0.02, Math.min((width - 40) / totalW, (height - 40) / totalH, 0.14));
                    }
                    readonly property real offsetX: (width - (bounds.maxX - bounds.minX) * fitScale) / 2 - bounds.minX * fitScale
                    readonly property real offsetY: (height - (bounds.maxY - bounds.minY) * fitScale) / 2 - bounds.minY * fitScale
                    Repeater {
                        model: monitorTab.monitors
                        delegate: Rectangle {
                            id: screenCard
                            required property var modelData
                            required property int index
                            readonly property bool isSelected: index === monitorTab.selectedMonitorIdx
                            property bool dragging: false

                            // Base position properties
                            property real posX: canvasBox.offsetX + modelData.x * canvasBox.fitScale
                            property real posY: canvasBox.offsetY + modelData.y * canvasBox.fitScale
                            x: posX
                            y: posY

                            // Update position when positionVersion changes
                            Connections {
                                target: monitorTab
                                function onPositionVersionChanged() {
                                    screenCard.posX = canvasBox.offsetX + modelData.x * canvasBox.fitScale;
                                    screenCard.posY = canvasBox.offsetY + modelData.y * canvasBox.fitScale;
                                    screenCard.x = screenCard.posX;
                                    screenCard.y = screenCard.posY;
                                }
                            }

                            // Sync modelData with visual position during drag
                            onXChanged: {
                                if (screenCard.dragging) {
                                    var visualX = x - canvasBox.offsetX;
                                    modelData.x = visualX / canvasBox.fitScale;
                                }
                            }
                            onYChanged: {
                                if (screenCard.dragging) {
                                    var visualY = y - canvasBox.offsetY;
                                    modelData.y = y / canvasBox.fitScale;
                                }
                            }

                            width: Math.max(58, modelData.width * canvasBox.fitScale)
                            height: Math.max(38, modelData.height * canvasBox.fitScale)
                            radius: 7
                            color: isSelected ? "#1F1D30" : "#16161D"
                            border.color: isSelected ? theme.accent : "#32323E"
                            border.width: isSelected ? 2 : 1
                            opacity: modelData.enabled ? 1.0 : 0.45
                            z: isSelected ? 10 : 1
                            Column {
                                anchors.centerIn: parent
                                spacing: 2
                                Rectangle {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    width: tagLbl.implicitWidth + 10
                                    height: 16
                                    radius: 4
                                    color: isSelected ? theme.accent : "#252530"
                                    Text {
                                        id: tagLbl
                                        anchors.centerIn: parent
                                        text: modelData.name
                                        color: isSelected ? "#050505" : theme.text
                                        font.pixelSize: 9
                                        font.bold: true
                                        font.family: theme.uiFont
                                    }
                                }
                                Text {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    text: modelData.width + "×" + modelData.height
                                    color: theme.textMuted
                                    font.pixelSize: 8
                                    font.family: theme.uiFont
                                }
                            }
                            MouseArea {
                                anchors.fill: parent
                                cursorShape: Qt.OpenHandCursor
                                drag.target: screenCard
                                drag.axis: Drag.XAndYAxis
                                drag.minimumX: -canvasBox.width * 2
                                drag.maximumX: canvasBox.width * 2
                                drag.minimumY: -canvasBox.height * 2
                                drag.maximumY: canvasBox.height * 2
                                drag.filterChildren: true

                                onPressed: (mouse) => {
                                    monitorTab.selectedMonitorIdx = index;
                                    screenCard.dragging = true;
                                    cursorShape = Qt.ClosedHandCursor;
                                }

                                onReleased: {
                                    if (!screenCard.dragging) return;
                                    screenCard.dragging = false;
                                    cursorShape = Qt.OpenHandCursor;

                                    // Convert visual position back to model coordinates
                                    var visualX = screenCard.x - canvasBox.offsetX;
                                    var visualY = screenCard.y - canvasBox.offsetY;
                                    var cx = Math.round((visualX / canvasBox.fitScale) / 10) * 10;
                                    var cy = Math.round((visualY / canvasBox.fitScale) / 10) * 10;

                                    // Magnetic snapping to other monitors
                                    for (var j = 0; j < monitorTab.monitors.length; j++) {
                                        if (j === index) continue;
                                        var o = monitorTab.monitors[j];
                                        if (Math.abs(cx - (o.x + o.width)) < 60) cx = o.x + o.width;
                                        if (Math.abs((cx + modelData.width) - o.x) < 60) cx = o.x - modelData.width;
                                        if (Math.abs(cx - o.x) < 60) cx = o.x;
                                        if (Math.abs(cy - o.y) < 60) cy = o.y;
                                        if (Math.abs(cy - (o.y + o.height)) < 60) cy = o.y + o.height;
                                        if (Math.abs((cy + modelData.height) - o.y) < 60) cy = o.y - modelData.height;
                                    }

                                    monitorTab.updatePositionLocally(index, cx, cy);
                                    monitorTab.runNiriOutput([modelData.name, "position", "set", cx.toString(), cy.toString()]);
                                }
                            }
                        }
                    }
                }

                // Output Selector Tabs (wdisplays style)
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    Repeater {
                        model: monitorTab.monitors
                        delegate: Rectangle {
                            required property var modelData
                            required property int index
                            readonly property bool active: index === monitorTab.selectedMonitorIdx
                            Layout.fillWidth: true
                            height: 28
                            radius: 8
                            color: active ? theme.accent : "#18181E"
                            border.color: active ? theme.accent : "#262630"
                            border.width: 1
                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: monitorTab.selectedMonitorIdx = index }
                            Row {
                                anchors.centerIn: parent
                                spacing: 5
                                Rectangle {
                                    width: 6; height: 6; radius: 3
                                    anchors.verticalCenter: parent.verticalCenter
                                    color: active ? "#050505" : (modelData.enabled ? "#34D399" : "#6E6E76")
                                }
                                Text {
                                    text: modelData.name
                                    color: active ? "#050505" : theme.text
                                    font.pixelSize: 10
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                            }
                        }
                    }
                }
            }
        }

        // ============================================================
        // RIGHT PANEL: Monitor Properties & Controls
        // ============================================================
        Rectangle {
            visible: monitorTab.selectedMon !== null
            Layout.preferredWidth: 345
            Layout.fillHeight: true
            radius: 14
            color: "#131317"
            border.color: "#222228"
            border.width: 1

            property var mon: monitorTab.selectedMon

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 12
                spacing: 8

                // Monitor Header + Power Toggle
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8
                    Rectangle {
                        width: 28; height: 28; radius: 8
                        color: mon && mon.enabled ? "#1A3A2A" : "#3A1A1A"
                        border.color: mon && mon.enabled ? "#34D399" : "#F87171"
                        border.width: 1
                        Text { anchors.centerIn: parent; text: "\uf108"; color: mon && mon.enabled ? "#34D399" : "#F87171"; font.pixelSize: 12; font.family: theme.iconFont }
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0
                        Text {
                            Layout.fillWidth: true
                            text: mon ? mon.name : ""
                            color: theme.text
                            font.pixelSize: 12
                            font.bold: true
                            font.family: theme.uiFont
                            elide: Text.ElideRight
                        }
                        Text {
                            Layout.fillWidth: true
                            text: mon ? ((mon.make ? mon.make + " " : "") + (mon.modelName || mon.name)) : ""
                            color: theme.textMuted
                            font.pixelSize: 9
                            font.family: theme.uiFont
                            elide: Text.ElideRight
                        }
                    }
                    Rectangle {
                        width: 56; height: 24; radius: 12
                        color: mon && mon.enabled ? "#162E24" : "#26181B"
                        border.color: mon && mon.enabled ? "#34D399" : "#F87171"
                        border.width: 1
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: if (mon) monitorTab.runNiriOutput([mon.name, mon.enabled ? "off" : "on"]) }
                        Text {
                            anchors.centerIn: parent
                            text: mon && mon.enabled ? "Active" : "Off"
                            color: mon && mon.enabled ? "#34D399" : "#F87171"
                            font.pixelSize: 9
                            font.bold: true
                            font.family: theme.uiFont
                        }
                    }
                }

                // Compact Brightness Bar (when supported)
                Rectangle {
                    visible: mon && mon.brightness >= 0
                    Layout.fillWidth: true
                    Layout.preferredHeight: 30
                    radius: 8
                    color: "#18181E"
                    border.color: "#24242C"
                    border.width: 1
                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 10
                        anchors.rightMargin: 10
                        spacing: 8
                        Text { text: "\uf185"; color: theme.accent; font.pixelSize: 11; font.family: theme.iconFont }
                        Slider {
                            id: bSlider
                            Layout.fillWidth: true
                            implicitHeight: 18
                            from: 1; to: 100
                            value: mon ? Math.max(1, mon.brightness) : 50
                            onPressedChanged: if (!pressed && mon) monitorTab.setBrightness(mon.brightnessDev, value)
                            background: Rectangle {
                                x: parent.leftPadding; y: parent.topPadding + parent.availableHeight / 2 - height / 2
                                width: parent.availableWidth; height: 4; radius: 2; color: "#26262E"
                                Rectangle { width: parent.visualPosition * parent.width; height: parent.height; radius: 2; color: theme.accent }
                            }
                            handle: Rectangle {
                                x: parent.leftPadding + parent.visualPosition * (parent.availableWidth - width)
                                y: parent.topPadding + parent.availableHeight / 2 - height / 2
                                width: 12; height: 12; radius: 6; color: "#FFFFFF"
                            }
                        }
                        Text { text: Math.round(bSlider.value) + "%"; color: theme.text; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont }
                    }
                }

                // Resolution & Refresh Dropdown
                Rectangle {
                    id: modeBox
                    Layout.fillWidth: true
                    Layout.preferredHeight: 32
                    radius: 8
                    color: "#18181E"
                    border.color: resPopup.visible ? theme.accent : "#26262C"
                    border.width: 1
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: resPopup.visible ? resPopup.close() : resPopup.open() }
                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 10
                        anchors.rightMargin: 10
                        spacing: 8
                        Text { text: "\uf108"; color: theme.textMuted; font.pixelSize: 10; font.family: theme.iconFont }
                        Text {
                            Layout.fillWidth: true
                            text: mon ? mon.currentModeLabel : "Select mode..."
                            color: theme.text
                            font.pixelSize: 10
                            font.bold: true
                            font.family: theme.uiFont
                            elide: Text.ElideRight
                        }
                        Text { text: "\uf078"; color: theme.textMuted; font.pixelSize: 9; font.family: theme.iconFont }
                    }
                    Popup {
                        id: resPopup
                        y: parent.height + 4
                        width: modeBox.width
                        height: Math.min(180, (mon ? mon.modes.length : 1) * 30 + 12)
                        padding: 6
                        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent
                        background: Rectangle { color: "#14141A"; radius: 10; border.color: theme.accent; border.width: 1 }
                        contentItem: ListView {
                            clip: true
                            spacing: 2
                            model: mon ? mon.modes : []
                            delegate: Rectangle {
                                required property var modelData
                                width: ListView.view.width
                                height: 26
                                radius: 6
                                color: modelData.isCurrent ? theme.chipActiveBg : (mHov.hovered ? "#1E1E26" : "transparent")
                                HoverHandler { id: mHov; cursorShape: Qt.PointingHandCursor }
                                TapHandler {
                                    onTapped: {
                                        if (mon) monitorTab.runNiriOutput([mon.name, "mode", modelData.modeArg]);
                                        resPopup.close();
                                    }
                                }
                                Text {
                                    anchors.fill: parent
                                    anchors.leftMargin: 8; anchors.rightMargin: 8
                                    verticalAlignment: Text.AlignVCenter
                                    text: modelData.label
                                    color: modelData.isCurrent ? theme.accent : theme.text
                                    font.pixelSize: 10
                                    font.family: theme.uiFont
                                }
                            }
                        }
                    }
                }

                // Orientation Row
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 5
                    Text { text: "ORIENTATION"; color: theme.textMuted; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont; Layout.preferredWidth: 74 }
                    Repeater {
                        model: [
                            { label: "Normal", val: "normal", match: "Normal" },
                            { label: "90°", val: "90", match: "90" },
                            { label: "180°", val: "180", match: "180" },
                            { label: "270°", val: "270", match: "270" }
                        ]
                        Rectangle {
                            required property var modelData
                            readonly property bool active: mon && (mon.transform === modelData.match || mon.transform.toLowerCase() === modelData.val)
                            Layout.fillWidth: true
                            height: 24
                            radius: 7
                            color: active ? theme.accent : "#18181E"
                            border.color: active ? theme.accent : "#262630"
                            border.width: 1
                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: if (mon) monitorTab.runNiriOutput([mon.name, "transform", modelData.val]) }
                            Text {
                                anchors.centerIn: parent
                                text: modelData.label
                                color: active ? "#050505" : theme.textMuted
                                font.pixelSize: 9
                                font.bold: active
                                font.family: theme.uiFont
                            }
                        }
                    }
                }

                // Scale Row
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 4
                    Text { text: "SCALE"; color: theme.textMuted; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont; Layout.preferredWidth: 74 }
                    Repeater {
                        model: [1.0, 1.25, 1.5, 1.75, 2.0]
                        Rectangle {
                            required property real modelData
                            readonly property bool active: mon && Math.abs(mon.scale - modelData) < 0.01
                            Layout.fillWidth: true
                            height: 24
                            radius: 7
                            color: active ? theme.accent : "#18181E"
                            border.color: active ? theme.accent : "#262630"
                            border.width: 1
                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: if (mon) monitorTab.runNiriOutput([mon.name, "scale", modelData.toString()]) }
                            Text {
                                anchors.centerIn: parent
                                text: modelData + "×"
                                color: active ? "#050505" : theme.textMuted
                                font.pixelSize: 9
                                font.bold: active
                                font.family: theme.uiFont
                            }
                        }
                    }
                }

                // Position (X / Y) + Apply Row
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    Text { text: "POSITION"; color: theme.textMuted; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont; Layout.preferredWidth: 74 }
                    Rectangle {
                        Layout.fillWidth: true
                        height: 26
                        radius: 7
                        color: "#18181E"
                        border.color: posXInput.activeFocus ? theme.accent : "#262630"
                        border.width: 1
                        RowLayout {
                            anchors.fill: parent; anchors.leftMargin: 7; anchors.rightMargin: 7; spacing: 4
                            Text { text: "X"; color: theme.textDim; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont }
                            TextInput {
                                id: posXInput
                                Layout.fillWidth: true
                                color: theme.text
                                font.pixelSize: 10
                                font.bold: true
                                font.family: theme.uiFont
                                text: mon ? mon.x.toString() : "0"
                                selectByMouse: true
                                Keys.onReturnPressed: if (mon) monitorTab.runNiriOutput([mon.name, "position", "set", posXInput.text, posYInput.text])
                            }
                        }
                    }
                    Rectangle {
                        Layout.fillWidth: true
                        height: 26
                        radius: 7
                        color: "#18181E"
                        border.color: posYInput.activeFocus ? theme.accent : "#262630"
                        border.width: 1
                        RowLayout {
                            anchors.fill: parent; anchors.leftMargin: 7; anchors.rightMargin: 7; spacing: 4
                            Text { text: "Y"; color: theme.textDim; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont }
                            TextInput {
                                id: posYInput
                                Layout.fillWidth: true
                                color: theme.text
                                font.pixelSize: 10
                                font.bold: true
                                font.family: theme.uiFont
                                text: mon ? mon.y.toString() : "0"
                                selectByMouse: true
                                Keys.onReturnPressed: if (mon) monitorTab.runNiriOutput([mon.name, "position", "set", posXInput.text, posYInput.text])
                            }
                        }
                    }
                    Rectangle {
                        width: 56; height: 26; radius: 7
                        color: theme.accent
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: if (mon) monitorTab.runNiriOutput([mon.name, "position", "set", posXInput.text, posYInput.text]) }
                        Text { anchors.centerIn: parent; text: "Apply"; color: "#050505"; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont }
                }
            }
        }
    }
}
    // ============================================================
    // ON-SCREEN CORNER IDENTIFICATION OSD (Shown while MonitorTab is open)
    // ============================================================
    Variants {
        model: Quickshell.screens

        PanelWindow {
            id: idOverlay
            required property var modelData
            screen: modelData

            visible: monitorTab.visible
            anchors.bottom: true
            anchors.left: true
            margins.bottom: 24
            margins.left: 24

            WlrLayershell.layer: WlrLayer.Overlay
            WlrLayershell.namespace: "notch-monitor-id"
            exclusionMode: ExclusionMode.Ignore
            color: "transparent"

            implicitWidth: idPill.width + 8
            implicitHeight: idPill.height + 8

            // Click-through so it never blocks desktop interaction
            mask: Region {}

            readonly property var matchedMon: {
                var sName = modelData ? modelData.name : "";
                for (var i = 0; i < monitorTab.monitors.length; i++) {
                    if (monitorTab.monitors[i].name === sName) {
                        return { data: monitorTab.monitors[i], index: i };
                    }
                }
                return null;
            }

            readonly property bool isSelected: matchedMon !== null && matchedMon.index === monitorTab.selectedMonitorIdx

            Rectangle {
                id: idPill
                anchors.centerIn: parent
                width: idRow.implicitWidth + 24
                height: 44
                radius: 13
                color: "#E8131317"
                border.color: idOverlay.isSelected ? theme.accent : "#2E2E3A"
                border.width: idOverlay.isSelected ? 2 : 1

                RowLayout {
                    id: idRow
                    anchors.centerIn: parent
                    spacing: 10

                    // Monitor Number Badge (1, 2, 3...)
                    Rectangle {
                        width: 26
                        height: 26
                        radius: 8
                        color: idOverlay.isSelected ? theme.accent : "#24242E"

                        Text {
                            anchors.centerIn: parent
                            text: idOverlay.matchedMon ? String(idOverlay.matchedMon.index + 1) : "?"
                            color: idOverlay.isSelected ? "#050505" : theme.text
                            font.pixelSize: 13
                            font.bold: true
                            font.family: theme.uiFont
                        }
                    }

                    // Connector Name + Resolution
                    Column {
                        spacing: 1
                        Text {
                            text: idOverlay.modelData ? idOverlay.modelData.name : "Unknown"
                            color: idOverlay.isSelected ? theme.accent : theme.text
                            font.pixelSize: 12
                            font.bold: true
                            font.family: theme.uiFont
                        }
                        Text {
                            text: idOverlay.matchedMon
                                  ? (idOverlay.matchedMon.data.width + "×" + idOverlay.matchedMon.data.height + " · " + idOverlay.matchedMon.data.scale + "×")
                                  : ""
                            color: theme.textMuted
                            font.pixelSize: 9
                            font.family: theme.uiFont
                        }
                    }
                }
            }
        }
    }
}