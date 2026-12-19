import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io

Item {
    id: monitorTab

    width: parent.width
    height: parent.height

    property var monitors: []
    property int selectedMonitorIdx: -1
    property bool refreshing: false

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
                    var arr = JSON.parse(text);
                    var next = [];
                    for (var i = 0; i < arr.length; i++) {
                        var o = arr[i];
                        next.push({
                            name: o.name || "Unknown",
                            make: o.make || "",
                            model: o.model || "",
                            serial: o.serial || "",
                            currentMode: o.current_mode || {},
                            modes: o.modes || [],
                            scale: o.scale || 1.0,
                            transform: o.transform || "normal",
                            enabled: o.enabled !== false,
                            x: o.logical.x || 0,
                            y: o.logical.y || 0,
                            width: o.logical.width || 0,
                            height: o.logical.height || 0,
                            physicalWidth: o.physical_width || 0,
                            physicalHeight: o.physical_height || 0
                        });
                    }
                    monitorTab.monitors = next;
                    if (monitorTab.selectedMonitorIdx >= next.length) {
                        monitorTab.selectedMonitorIdx = next.length > 0 ? 0 : -1;
                    } else if (monitorTab.selectedMonitorIdx === -1 && next.length > 0) {
                        monitorTab.selectedMonitorIdx = 0;
                    }
                } catch (e) {
                    console.warn("[MonitorTab] niriProc JSON parse error: " + e);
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
                var brightnessMap = {};
                for (var i = 0; i < lines.length; i++) {
                    var parts = lines[i].split("|");
                    if (parts.length === 3) {
                        brightnessMap[parts[0]] = {
                            current: parseInt(parts[1], 10),
                            max: parseInt(parts[2], 10)
                        };
                    }
                }
                var updated = monitorTab.monitors.slice();
                for (var j = 0; j < updated.length; j++) {
                    var m = updated[j];
                    var matched = false;
                    for (var dev in brightnessMap) {
                        if (dev.toLowerCase().indexOf(m.name.toLowerCase().replace(/[^a-z0-9]/gi, "")) !== -1 ||
                            m.name.toLowerCase().indexOf(dev.toLowerCase().replace(/[^a-z0-9]/gi, "")) !== -1) {
                            m.brightnessDev = dev;
                            m.brightness = Math.round(100 * brightnessMap[dev].current / brightnessMap[dev].max);
                            matched = true;
                            break;
                        }
                    }
                    if (!matched && Object.keys(brightnessMap).length === 1) {
                        var dev = Object.keys(brightnessMap)[0];
                        m.brightnessDev = dev;
                        m.brightness = Math.round(100 * brightnessMap[dev].current / brightnessMap[dev].max);
                    }
                }
                monitorTab.monitors = updated;
            }
        }
        stderr: StdioCollector {
            onStreamFinished: {
                if (text && text.trim()) console.warn("[MonitorTab] brightnessProc stderr: " + text);
            }
        }
    }

    function setBrightness(dev, pct) {
        var p = Qt.createQmlObject('import Quickshell.Io; Process {}', monitorTab);
        p.command = ["sh", "-c", "echo " + Math.round(pct / 100.0 * 255) + " > /sys/class/backlight/" + dev + "/brightness 2>/dev/null || brightnessctl -d " + dev + " set " + pct + "% 2>/dev/null"];
        p.startDetached();
        p.stdout = Qt.createQmlObject('import Quickshell.Io; StdioCollector {}', p);
        p.stdout.onStreamFinished.connect(function() {
            monitorTab.refreshMonitors();
        });
    }

    function setMode(monitor, mode) {
        var p = Qt.createQmlObject('import Quickshell.Io; Process {}', monitorTab);
        var cmd = "niri msg action set-output-mode " + monitor.name + " " + mode.width + "x" + mode.height + "@" + mode.refresh;
        p.command = ["sh", "-c", cmd];
        p.startDetached();
        p.stdout = Qt.createQmlObject('import Quickshell.Io; StdioCollector {}', p);
        p.stdout.onStreamFinished.connect(function() {
            monitorTab.refreshMonitors();
        });
    }

    function setTransform(monitor, transform) {
        var p = Qt.createQmlObject('import Quickshell.Io; Process {}', monitorTab);
        var cmd = "niri msg action set-output-transform " + monitor.name + " " + transform;
        p.command = ["sh", "-c", cmd];
        p.startDetached();
        p.stdout = Qt.createQmlObject('import Quickshell.Io; StdioCollector {}', p);
        p.stdout.onStreamFinished.connect(function() {
            monitorTab.refreshMonitors();
        });
    }

    function setScale(monitor, scale) {
        var p = Qt.createQmlObject('import Quickshell.Io; Process {}', monitorTab);
        var cmd = "niri msg action set-output-scale " + monitor.name + " " + scale;
        p.command = ["sh", "-c", cmd];
        p.startDetached();
        p.stdout = Qt.createQmlObject('import Quickshell.Io; StdioCollector {}', p);
        p.stdout.onStreamFinished.connect(function() {
            monitorTab.refreshMonitors();
        });
    }

    function setPosition(monitor, x, y) {
        var p = Qt.createQmlObject('import Quickshell.Io; Process {}', monitorTab);
        var cmd = "niri msg action set-output-position " + monitor.name + " " + x + " " + y;
        p.command = ["sh", "-c", cmd];
        p.startDetached();
        p.stdout = Qt.createQmlObject('import Quickshell.Io; StdioCollector {}', p);
        p.stdout.onStreamFinished.connect(function() {
            monitorTab.refreshMonitors();
        });
    }

    function toggleEnabled(monitor) {
        var p = Qt.createQmlObject('import Quickshell.Io; Process {}', monitorTab);
        var cmd = monitor.enabled
            ? "niri msg action disable-output " + monitor.name
            : "niri msg action enable-output " + monitor.name;
        p.command = ["sh", "-c", cmd];
        p.startDetached();
        p.stdout = Qt.createQmlObject('import Quickshell.Io; StdioCollector {}', p);
        p.stdout.onStreamFinished.connect(function() {
            monitorTab.refreshMonitors();
        });
    }

    function transformLabel(t) {
        if (t === "normal") return "Normal";
        if (t === "90") return "90°";
        if (t === "180") return "180°";
        if (t === "270") return "270°";
        if (t === "flipped") return "Flipped";
        if (t === "flipped-90") return "Flipped 90°";
        if (t === "flipped-180") return "Flipped 180°";
        if (t === "flipped-270") return "Flipped 270°";
        return t;
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 8
        anchors.bottomMargin: 14
        spacing: 10

        // Header with refresh button
        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: 36
            spacing: 10

            Row {
                spacing: 6
                Text { text: "\uf108"; color: theme.accent; font.pixelSize: 12; font.family: theme.iconFont; Layout.alignment: Qt.AlignVCenter }
                Text { text: "DISPLAYS"; color: theme.textMuted; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont; Layout.alignment: Qt.AlignVCenter }
                Text { text: monitorTab.monitors.length; color: theme.textDim; font.pixelSize: 10; font.family: theme.uiFont; Layout.alignment: Qt.AlignVCenter }
            }

            Item { Layout.fillWidth: true }

            Rectangle {
                width: 32; height: 32; radius: 10
                color: "#151519"
                border.color: monitorTab.refreshing ? theme.accent : "#26262C"
                border.width: 1
                HoverHandler { id: refHov; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: monitorTab.refreshMonitors() }
                NumberAnimation on rotation { running: monitorTab.refreshing; loops: Animation.Infinite; from: 0; to: -360; duration: 1000 }
                Text { anchors.centerIn: parent; text: "\uf021"; color: refHov.hovered ? theme.accent : theme.textMuted; font.pixelSize: 12; font.family: theme.iconFont }
            }
        }

        Item {
            visible: monitorTab.monitors.length === 0
            Layout.fillWidth: true
            Layout.fillHeight: true
            Text {
                anchors.centerIn: parent
                text: monitorTab.refreshing ? "Detecting displays..." : "No displays found"
                color: theme.textDim
                font.pixelSize: 12
                font.family: theme.uiFont
            }
        }

        RowLayout {
            visible: monitorTab.monitors.length > 0
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 12

            // Monitor List Sidebar
            Rectangle {
                Layout.preferredWidth: 200
                Layout.fillHeight: true
                radius: 14
                color: "#131317"
                border.color: "#222228"
                border.width: 1

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 14
                    spacing: 8

                    Text { text: "MONITORS (" + monitorTab.monitors.length + ")"; color: theme.textMuted; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont }

                    ListView {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        spacing: 6
                        clip: true
                        model: monitorTab.monitors
                        delegate: Rectangle {
                            width: ListView.view.width
                            height: 48
                            radius: 10
                            color: index === monitorTab.selectedMonitorIdx ? theme.chipActiveBg : (monHov.hovered ? "#1A1A20" : "#18181E")
                            border.color: index === monitorTab.selectedMonitorIdx ? theme.accent : "#24242C"
                            border.width: 1
                            HoverHandler { id: monHov; cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: monitorTab.selectedMonitorIdx = index }

                            RowLayout {
                                anchors.fill: parent
                                anchors.leftMargin: 10
                                anchors.rightMargin: 10
                                spacing: 8

                                Rectangle {
                                    width: 28; height: 28; radius: 7
                                    color: model.enabled ? "#34D399" : "#4A4A52"
                                    Text { anchors.centerIn: parent; text: "\uf108"; color: model.enabled ? "#050505" : theme.textDim; font.pixelSize: 11; font.family: theme.iconFont }
                                }

                                ColumnLayout {
                                    Layout.fillWidth: true
                                    spacing: 0
                                    Text {
                                        Layout.fillWidth: true
                                        text: model.name
                                        color: theme.text
                                        font.pixelSize: 11
                                        font.bold: true
                                        font.family: theme.uiFont
                                        elide: Text.ElideRight
                                    }
                                    Text {
                                        text: (model.currentMode.width || model.width) + "×" + (model.currentMode.height || model.height) + (model.currentMode.refresh ? "@" + model.currentMode.refresh + "Hz" : "")
                                        color: theme.textDim
                                        font.pixelSize: 9
                                        font.family: theme.uiFont
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Monitor Details Panel
            Rectangle {
                visible: monitorTab.selectedMonitorIdx >= 0 && monitorTab.selectedMonitorIdx < monitorTab.monitors.length
                Layout.fillWidth: true
                Layout.fillHeight: true
                radius: 14
                color: "#131317"
                border.color: "#222228"
                border.width: 1

                property var mon: monitorTab.monitors[monitorTab.selectedMonitorIdx]

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 16
                    spacing: 12

                    // Monitor Header
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10

                        Rectangle {
                            width: 48; height: 48; radius: 12
                            color: mon.enabled ? "#1A3A2A" : "#3A1A1A"
                            border.color: mon.enabled ? "#34D399" : "#F87171"
                            border.width: 1
                            Text { anchors.centerIn: parent; text: "\uf108"; color: mon.enabled ? "#34D399" : "#F87171"; font.pixelSize: 18; font.family: theme.iconFont }
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 2
                            Text {
                                Layout.fillWidth: true
                                text: mon.name
                                color: theme.text
                                font.pixelSize: 16
                                font.bold: true
                                font.family: theme.uiFont
                                elide: Text.ElideRight
                            }
                            Text {
                                text: (mon.make ? mon.make + " " : "") + (mon.model || "Unknown Model") + (mon.serial ? " (" + mon.serial + ")" : "")
                                color: theme.textMuted
                                font.pixelSize: 11
                                font.family: theme.uiFont
                                elide: Text.ElideRight
                            }
                        }

                        Rectangle {
                            width: 32; height: 32; radius: 8
                            color: "#151519"
                            border.color: "#26262C"
                            border.width: 1
                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: monitorTab.toggleEnabled(mon) }
                            Text { anchors.centerIn: parent; text: mon.enabled ? "\uf2ed" : "\uf04b"; color: mon.enabled ? theme.accent : theme.textMuted; font.pixelSize: 11; font.family: theme.iconFont }
                        }
                    }

                    // Brightness Slider (if available)
                    Rectangle {
                        visible: mon.brightness !== undefined
                        Layout.fillWidth: true
                        radius: 12
                        color: "#18181E"
                        border.color: "#24242C"
                        border.width: 1

                        ColumnLayout {
                            anchors.fill: parent
                            anchors.margins: 12
                            spacing: 8

                            RowLayout {
                                Layout.fillWidth: true
                                spacing: 8
                                Text { text: "\uf185"; color: theme.accent; font.pixelSize: 12; font.family: theme.iconFont }
                                Text { text: "BRIGHTNESS"; color: theme.textMuted; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont }
                                Item { Layout.fillWidth: true }
                                Text { text: mon.brightness + "%"; color: theme.text; font.pixelSize: 12; font.bold: true; font.family: theme.uiFont }
                            }

                            Slider {
                                Layout.fillWidth: true
                                implicitHeight: 20
                                from: 1; to: 100; value: mon.brightness
                                onMoved: {
                                }
                                onPressedChanged: {
                                    if (!pressed) {
                                        monitorTab.setBrightness(mon.brightnessDev, value);
                                    }
                                }
                                background: Rectangle {
                                    x: parent.leftPadding
                                    y: parent.topPadding + parent.availableHeight / 2 - height / 2
                                    width: parent.availableWidth; height: 6; radius: 3; color: "#242429"
                                    Rectangle { width: parent.visualPosition * parent.width; height: parent.height; radius: 3; color: theme.accent }
                                }
                                handle: Rectangle {
                                    x: parent.leftPadding + parent.visualPosition * (parent.availableWidth - width)
                                    y: parent.topPadding + parent.availableHeight / 2 - height / 2
                                    width: 16; height: 16; radius: 8; color: "#FFFFFF"
                                }
                            }
                        }
                    }

                    // Resolution & Refresh Rate
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 12

                        Rectangle {
                            Layout.fillWidth: true
                            Layout.preferredHeight: 44
                            radius: 10
                            color: "#151519"
                            border.color: resPopup.visible ? theme.accent : "#26262C"
                            border.width: 1
                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: resPopup.visible ? resPopup.close() : resPopup.open() }

                            RowLayout {
                                anchors.fill: parent
                                anchors.leftMargin: 12
                                anchors.rightMargin: 12
                                spacing: 8
                                Text { text: "\uf108"; color: theme.textMuted; font.pixelSize: 11; font.family: theme.iconFont }
                                Text {
                                    Layout.fillWidth: true
                                    text: (mon.currentMode.width || mon.width) + "×" + (mon.currentMode.height || mon.height)
                                    color: theme.text
                                    font.pixelSize: 11
                                    font.bold: true
                                    font.family: theme.uiFont
                                    elide: Text.ElideRight
                                }
                                Text { text: "\uf078"; color: theme.textMuted; font.pixelSize: 9; font.family: theme.iconFont }
                            }

                            Popup {
                                id: resPopup
                                y: parent.height + 4
                                width: 220
                                padding: 6
                                closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent
                                background: Rectangle { color: "#14141A"; radius: 10; border.color: theme.accent; border.width: 1 }
                                contentItem: Column {
                                    spacing: 3
                                    Repeater {
                                        model: mon.modes
                                        Rectangle {
                                            width: 208; height: 28; radius: 7
                                            color: (mon.currentMode.width === modelData.width && mon.currentMode.height === modelData.height && mon.currentMode.refresh === modelData.refresh) ? theme.chipActiveBg : (resHov.hovered ? "#1E1E26" : "transparent")
                                            HoverHandler { id: resHov; cursorShape: Qt.PointingHandCursor }
                                            TapHandler {
                                                onTapped: {
                                                    monitorTab.setMode(mon, modelData);
                                                    resPopup.close();
                                                }
                                            }
                                            Text {
                                                anchors.fill: parent
                                                anchors.leftMargin: 8; anchors.rightMargin: 8
                                                verticalAlignment: Text.AlignVCenter
                                                text: modelData.width + "×" + modelData.height + "@" + modelData.refresh + "Hz"
                                                color: (mon.currentMode.width === modelData.width && mon.currentMode.height === modelData.height && mon.currentMode.refresh === modelData.refresh) ? theme.accent : theme.text
                                                font.pixelSize: 10
                                                font.family: theme.uiFont
                                                elide: Text.ElideRight
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Transform / Orientation
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 12

                        Text { text: "\uf047"; color: theme.textMuted; font.pixelSize: 12; font.family: theme.iconFont; Layout.alignment: Qt.AlignVCenter }
                        Text { text: "ORIENTATION"; color: theme.textMuted; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont; Layout.alignment: Qt.AlignVCenter }
                        Item { Layout.fillWidth: true }

                        Row {
                            spacing: 6
                            Repeater {
                                model: ["normal", "90", "180", "270"]
                                Rectangle {
                                    width: 44; height: 30; radius: 8
                                    color: mon.transform === modelData ? theme.accent : "#16161C"
                                    border.color: mon.transform === modelData ? theme.accent : "transparent"
                                    border.width: 1
                                    Text { anchors.centerIn: parent; text: monitorTab.transformLabel(modelData); color: mon.transform === modelData ? "#050505" : theme.textMuted; font.pixelSize: 10; font.bold: mon.transform === modelData; font.family: theme.uiFont }
                                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: monitorTab.setTransform(mon, modelData) }
                                }
                            }
                        }
                    }

                    // Scale
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 12

                        Text { text: "\uf065"; color: theme.textMuted; font.pixelSize: 12; font.family: theme.iconFont; Layout.alignment: Qt.AlignVCenter }
                        Text { text: "SCALE"; color: theme.textMuted; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont; Layout.alignment: Qt.AlignVCenter }
                        Item { Layout.fillWidth: true }

                        Row {
                            spacing: 6
                            Repeater {
                                model: [1.0, 1.25, 1.5, 1.75, 2.0]
                                Rectangle {
                                    width: 44; height: 30; radius: 8
                                    color: Math.abs(mon.scale - modelData) < 0.01 ? theme.accent : "#16161C"
                                    border.color: Math.abs(mon.scale - modelData) < 0.01 ? theme.accent : "transparent"
                                    border.width: 1
                                    Text { anchors.centerIn: parent; text: modelData + "×"; color: Math.abs(mon.scale - modelData) < 0.01 ? "#050505" : theme.textMuted; font.pixelSize: 10; font.bold: Math.abs(mon.scale - modelData) < 0.01; font.family: theme.uiFont }
                                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: monitorTab.setScale(mon, modelData) }
                                }
                            }
                        }
                    }

                    // Position (for multi-monitor layout)
                    RowLayout {
                        visible: monitorTab.monitors.length > 1
                        Layout.fillWidth: true
                        spacing: 12

                        Text { text: "\uf041"; color: theme.textMuted; font.pixelSize: 12; font.family: theme.iconFont; Layout.alignment: Qt.AlignVCenter }
                        Text { text: "POSITION"; color: theme.textMuted; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont; Layout.alignment: Qt.AlignVCenter }
                        Item { Layout.fillWidth: true }

                        Row {
                            spacing: 8
                            Rectangle {
                                width: 60; height: 30; radius: 8
                                color: "#16161C"
                                border.color: "#32323E"
                                border.width: 1
                                RowLayout { anchors.fill: parent; anchors.margins: 4; spacing: 4
                                    Text { text: "X"; color: theme.textDim; font.pixelSize: 9; font.family: theme.uiFont }
                                    TextInput {
                                        id: posXInput
                                        Layout.fillWidth: true
                                        color: theme.text
                                        font.pixelSize: 10
                                        font.family: theme.uiFont
                                        text: mon.x
                                        selectByMouse: true
                                        Keys.onReturnPressed: monitorTab.setPosition(mon, parseInt(text), mon.y)
                                    }
                                }
                            }
                            Rectangle {
                                width: 60; height: 30; radius: 8
                                color: "#16161C"
                                border.color: "#32323E"
                                border.width: 1
                                RowLayout { anchors.fill: parent; anchors.margins: 4; spacing: 4
                                    Text { text: "Y"; color: theme.textDim; font.pixelSize: 9; font.family: theme.uiFont }
                                    TextInput {
                                        id: posYInput
                                        Layout.fillWidth: true
                                        color: theme.text
                                        font.pixelSize: 10
                                        font.family: theme.uiFont
                                        text: mon.y
                                        selectByMouse: true
                                        Keys.onReturnPressed: monitorTab.setPosition(mon, mon.x, parseInt(text))
                                    }
                                }
                            }
                            Rectangle {
                                Layout.preferredWidth: 90; height: 30; radius: 8
                                color: theme.accent
                                HoverHandler { cursorShape: Qt.PointingHandCursor }
                                TapHandler { onTapped: monitorTab.setPosition(mon, parseInt(posXInput.text), parseInt(posYInput.text)) }
                                Text { anchors.centerIn: parent; text: "Apply"; color: "#050505"; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont }
                            }
                        }
                    }

                    Item { Layout.fillHeight: true }
                }
            }

            // Placeholder when no monitor selected
            Rectangle {
                visible: monitorTab.selectedMonitorIdx < 0 || monitorTab.selectedMonitorIdx >= monitorTab.monitors.length
                Layout.fillWidth: true
                Layout.fillHeight: true
                radius: 14
                color: "#131317"
                border.color: "#222228"
                border.width: 1

                Text {
                    anchors.centerIn: parent
                    text: "Select a monitor to configure"
                    color: theme.textDim
                    font.pixelSize: 12
                    font.family: theme.uiFont
                }
            }
        }
    }
}