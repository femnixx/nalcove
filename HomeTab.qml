import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.Pipewire
import Quickshell.Io

Item {
    id: homeTab

    property int activeWorkspace: pill.activeWorkspace
    property bool caffeineActive: false
    property real brightnessPct: 50
    property real pendingVol: -1
    property real pendingMicVol: -1
    property real pendingBright: -1
    property string currentSinkId: ""
    property string currentSinkDesc: "Default Output"
    property string currentSourceId: ""
    property string currentSourceDesc: "Default Input"

    // Used by shell.qml so the Wayland surface expands to let dropdowns float outside the notch cleanly
    readonly property bool dropdownOpen: sinkPopup.visible || sourcePopup.visible

    width: parent.width
    height: parent.height

    SystemClock {
        id: clock
        enabled: true
        precision: SystemClock.Minutes
    }

    ListModel { id: sinksModel }
    ListModel { id: sourcesModel }

    // Close floating dropdowns automatically if the notch collapses or switches tabs
    Connections {
        target: shell
        function onNotchStateChanged() {
            if (shell.notchState !== 2) {
                sinkPopup.close();
                sourcePopup.close();
            }
        }
        function onCurrentTabChanged() {
            if (shell.currentTab !== "Home") {
                sinkPopup.close();
                sourcePopup.close();
            }
        }
        function onPairedDeviceRevisionChanged() {
            refreshBt();
        }
    }

    // ---- Audio Sink & Source Scanner (Human-readable descriptions via pactl JSON) ----
    Process {
        id: scanAudioDevicesProc
        running: true
        command: ["sh", "-c", "printf 'SINKS\\n'; pactl -f json list sinks 2>/dev/null; printf '\\nSOURCES\\n'; pactl -f json list sources 2>/dev/null; printf '\\nDEFSINK\\n'; pactl get-default-sink; printf '\\nDEFSOURCE\\n'; pactl get-default-source"]
        stdout: StdioCollector {
            onStreamFinished: {
                var sections = text.split(/\n(?=SINKS|SOURCES|DEFSINK|DEFSOURCE)/);
                var sinkJson = "", sourceJson = "", defSink = "", defSource = "";
                for (var s = 0; s < sections.length; s++) {
                    var sec = sections[s];
                    if (sec.startsWith("SINKS\n")) sinkJson = sec.substring(6).trim();
                    else if (sec.startsWith("SOURCES\n")) sourceJson = sec.substring(8).trim();
                    else if (sec.startsWith("DEFSINK\n")) defSink = sec.substring(8).trim();
                    else if (sec.startsWith("DEFSOURCE\n")) defSource = sec.substring(10).trim();
                }

                homeTab.currentSinkId = defSink;
                homeTab.currentSourceId = defSource;

                sinksModel.clear();
                try {
                    var sArr = JSON.parse(sinkJson);
                    for (var i = 0; i < sArr.length; i++) {
                        var desc = sArr[i].description || sArr[i].properties["node.nick"] || sArr[i].name;
                        sinksModel.append({ sinkName: sArr[i].name, desc: desc });
                        if (sArr[i].name === defSink) homeTab.currentSinkDesc = desc;
                    }
                } catch (e) {}

                sourcesModel.clear();
                try {
                    var srcArr = JSON.parse(sourceJson);
                    for (var j = 0; j < srcArr.length; j++) {
                        if (srcArr[j].name && srcArr[j].name.endsWith(".monitor")) continue;
                        var sDesc = srcArr[j].description || srcArr[j].properties["node.nick"] || srcArr[j].name;
                        sourcesModel.append({ sourceName: srcArr[j].name, desc: sDesc });
                        if (srcArr[j].name === defSource) homeTab.currentSourceDesc = sDesc;
                    }
                } catch (e) {}
            }
        }
    }

    Process {
        id: getVolProc
        running: true
        command: ["sh", "-c", "wpctl get-volume @DEFAULT_AUDIO_SINK@ | awk '{print int($2*100)}'"]
        stdout: StdioCollector {
            onStreamFinished: {
                var v = parseInt(text.trim(), 10);
                if (!isNaN(v)) volSlider.value = v;
            }
        }
    }

    Process {
        id: getMicVolProc
        running: true
        command: ["sh", "-c", "wpctl get-volume @DEFAULT_AUDIO_SOURCE@ | awk '{print int($2*100)}'"]
        stdout: StdioCollector {
            onStreamFinished: {
                var v = parseInt(text.trim(), 10);
                if (!isNaN(v)) micSlider.value = v;
            }
        }
    }

    Process {
        id: brightnessRead
        running: true
        command: ["sh", "-c", "brightnessctl -m | cut -d, -f4 | tr -d '%'"]
        stdout: StdioCollector {
            onStreamFinished: {
                var val = parseFloat(text.trim());
                if (!isNaN(val)) homeTab.brightnessPct = val;
            }
        }
    }

    Timer {
        id: volApplyTimer
        interval: 40
        repeat: false
        onTriggered: {
            if (homeTab.pendingVol >= 0) {
                exec("wpctl", ["set-volume", "@DEFAULT_AUDIO_SINK@", Math.round(homeTab.pendingVol) + "%"]);
            }
        }
    }

    Timer {
        id: micApplyTimer
        interval: 40
        repeat: false
        onTriggered: {
            if (homeTab.pendingMicVol >= 0) {
                exec("wpctl", ["set-volume", "@DEFAULT_AUDIO_SOURCE@", Math.round(homeTab.pendingMicVol) + "%"]);
            }
        }
    }

    Timer {
        id: brightApplyTimer
        interval: 40
        repeat: false
        onTriggered: {
            if (homeTab.pendingBright >= 0) {
                exec("brightnessctl", ["set", Math.round(homeTab.pendingBright) + "%"]);
            }
        }
    }

    Process {
        id: caffeineProc
        running: homeTab.caffeineActive
        command: ["systemd-inhibit", "--what=idle:sleep", "--who=Notch", "--why=Caffeine active", "sleep", "infinity"]
    }

    Component.onCompleted: {
        exec("sh", ["-c", "mkdir -p \"$(dirname '" + theme.notesPath + "')\" && touch '" + theme.notesPath + "'"]);
    }

    function exec(cmd, args) {
        var p = Qt.createQmlObject('import Quickshell.Io; Process {}', homeTab);
        p.command = [cmd].concat(args);
        p.startDetached();
    }

    function switchGlobalOutput(sinkName, sinkDesc) {
        homeTab.currentSinkId = sinkName;
        homeTab.currentSinkDesc = sinkDesc;
        var script = "pactl set-default-sink '" + sinkName + "' && " +
                     "pactl list short sink-inputs | awk '{print $1}' | xargs -r -I{} pactl move-sink-input {} '" + sinkName + "'";
        exec("sh", ["-c", script]);
    }

    function switchGlobalInput(sourceName, sourceDesc) {
        homeTab.currentSourceId = sourceName;
        homeTab.currentSourceDesc = sourceDesc;
        var script = "pactl set-default-source '" + sourceName + "' && " +
                     "pactl list short source-outputs | awk '{print $1}' | xargs -r -I{} pactl move-source-output {} '" + sourceName + "'";
        exec("sh", ["-c", script]);
    }

    function focusWorkspace(id) {
        homeTab.activeWorkspace = id;
        exec("niri", ["msg", "action", "focus-workspace", String(id)]);
    }

    function onShieldClicked() {}
    function onPaletteClicked() {}
    function onLauncherClicked() {}

    // ---- 5-Column Bento Grid ----
    RowLayout {
        id: bento
        anchors.fill: parent
        anchors.leftMargin: 14
        anchors.rightMargin: 14
        anchors.topMargin: 8
        anchors.bottomMargin: 14
        spacing: 10

        // Card 1 — Compact Clock & Date (150px)
        Rectangle {
            Layout.preferredWidth: 150
            Layout.fillHeight: true
            color: theme.cardBg
            radius: 18
            border.color: theme.cardBorder
            border.width: 1

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 14
                spacing: 4

                Item { Layout.fillHeight: true }

                Row {
                    spacing: 4
                    Text {
                        id: bigClockText
                        text: Qt.formatTime(clock.date, "h:mm")
                        color: theme.text
                        font.pixelSize: 27
                        font.bold: true
                        font.family: theme.uiFont
                    }
                    Text {
                        text: Qt.formatTime(clock.date, "AP")
                        color: theme.accent
                        font.pixelSize: 12
                        font.bold: true
                        font.family: theme.uiFont
                        anchors.verticalCenter: bigClockText.verticalCenter
                    }
                }

                Text {
                    Layout.fillWidth: true
                    text: Qt.formatDate(clock.date, "dddd, d MMM")
                    color: theme.textMuted
                    font.pixelSize: 11
                    font.family: theme.uiFont
                    elide: Text.ElideRight
                }

                Rectangle {
                    Layout.topMargin: 8
                    width: statusRow.implicitWidth + 12
                    height: 20
                    radius: 10
                    color: theme.cardInner
                    border.color: theme.cardBorder
                    border.width: 1

                    Row {
                        id: statusRow
                        anchors.centerIn: parent
                        spacing: 5
                        Rectangle {
                            width: 6; height: 6; radius: 3
                            color: theme.accent
                            anchors.verticalCenter: parent.verticalCenter
                        }
                        Text {
                            text: "Niri · Wayland"
                            color: theme.textDim
                            font.pixelSize: 10
                            font.family: theme.uiFont
                        }
                    }
                }

                Item { Layout.fillHeight: true }
            }
        }

        // Card 2 — Output/Input Sliders, Floating Selectors & Brightness (230px)
        Rectangle {
            Layout.preferredWidth: 230
            Layout.fillHeight: true
            color: theme.cardBg
            radius: 18
            border.color: theme.cardBorder
            border.width: 1

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 13
                spacing: 8

                // Output Volume Slider
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8
                    Text { text: "\uf028"; color: theme.textMuted; font.pixelSize: 12; font.family: theme.iconFont }
                    Slider {
                        id: volSlider
                        Layout.fillWidth: true
                        implicitHeight: 18
                        from: 0; to: 100; value: 50
                        onMoved: { homeTab.pendingVol = value; volApplyTimer.restart(); }
                        onPressedChanged: {
                            if (!pressed && homeTab.pendingVol >= 0) {
                                volApplyTimer.stop();
                                exec("wpctl", ["set-volume", "@DEFAULT_AUDIO_SINK@", Math.round(value) + "%"]);
                            }
                        }
                        background: Rectangle {
                            x: volSlider.leftPadding
                            y: volSlider.topPadding + volSlider.availableHeight / 2 - height / 2
                            width: volSlider.availableWidth; height: 5; radius: 3; color: "#242429"
                            Rectangle { width: volSlider.visualPosition * parent.width; height: parent.height; radius: 3; color: theme.accent }
                        }
                        handle: Rectangle {
                            x: volSlider.leftPadding + volSlider.visualPosition * (volSlider.availableWidth - width)
                            y: volSlider.topPadding + volSlider.availableHeight / 2 - height / 2
                            width: 13; height: 13; radius: 7; color: "#FFFFFF"
                        }
                    }
                    Text {
                        text: Math.round(volSlider.value) + "%"
                        color: theme.textMuted; font.pixelSize: 10; font.family: theme.uiFont
                        Layout.preferredWidth: 30; horizontalAlignment: Text.AlignRight
                    }
                }

                // Floating Global Output Selector
                Rectangle {
                    id: sinkSelectorBtn
                    Layout.fillWidth: true
                    height: 28
                    radius: 9
                    color: theme.controlBg
                    border.color: sinkPopup.visible ? theme.accent : theme.rimLight
                    clip: true
                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 9
                        anchors.rightMargin: 8
                        spacing: 6
                        Text {
                            Layout.fillWidth: true
                            text: homeTab.currentSinkDesc
                            color: theme.text; font.pixelSize: 11; font.family: theme.uiFont; elide: Text.ElideRight
                        }
                        Text { text: "\uf078"; color: theme.textMuted; font.pixelSize: 9; font.family: theme.iconFont }
                    }
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            if (sinkPopup.visible) {
                                sinkPopup.close();
                            } else {
                                sourcePopup.close();
                                scanAudioDevicesProc.running = true;
                                sinkPopup.open();
                            }
                        }
                    }
                    Popup {
                        id: sinkPopup
                        y: parent.height + 8
                        width: 245
                        padding: 6
                        modal: false
                        focus: true
                        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent
                        background: Rectangle {
                            color: "#121216"
                            radius: 12
                            border.color: theme.accent
                            border.width: 1
                        }
                        contentItem: Column {
                            spacing: 4
                            Repeater {
                                model: sinksModel
                                Rectangle {
                                    width: 233
                                    height: 28
                                    radius: 8
                                    color: (homeTab.currentSinkId === model.sinkName) ? theme.chipActiveBg : "transparent"
                                    Text {
                                        anchors.fill: parent
                                        anchors.leftMargin: 8
                                        anchors.rightMargin: 8
                                        verticalAlignment: Text.AlignVCenter
                                        text: model.desc
                                        color: (homeTab.currentSinkId === model.sinkName) ? theme.accent : theme.text
                                        font.pixelSize: 11
                                        font.family: theme.uiFont
                                        elide: Text.ElideRight
                                    }
                                    MouseArea {
                                        anchors.fill: parent
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: {
                                            homeTab.switchGlobalOutput(model.sinkName, model.desc);
                                            sinkPopup.close();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Mic Input Volume Slider
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8
                    Text { text: "\uf130"; color: theme.textMuted; font.pixelSize: 12; font.family: theme.iconFont }
                    Slider {
                        id: micSlider
                        Layout.fillWidth: true
                        implicitHeight: 18
                        from: 0; to: 100; value: 100
                        onMoved: { homeTab.pendingMicVol = value; micApplyTimer.restart(); }
                        onPressedChanged: {
                            if (!pressed && homeTab.pendingMicVol >= 0) {
                                micApplyTimer.stop();
                                exec("wpctl", ["set-volume", "@DEFAULT_AUDIO_SOURCE@", Math.round(value) + "%"]);
                            }
                        }
                        background: Rectangle {
                            x: micSlider.leftPadding
                            y: micSlider.topPadding + micSlider.availableHeight / 2 - height / 2
                            width: micSlider.availableWidth; height: 5; radius: 3; color: "#242429"
                            Rectangle { width: micSlider.visualPosition * parent.width; height: parent.height; radius: 3; color: theme.accent }
                        }
                        handle: Rectangle {
                            x: micSlider.leftPadding + micSlider.visualPosition * (micSlider.availableWidth - width)
                            y: micSlider.topPadding + micSlider.availableHeight / 2 - height / 2
                            width: 13; height: 13; radius: 7; color: "#FFFFFF"
                        }
                    }
                    Text {
                        text: Math.round(micSlider.value) + "%"
                        color: theme.textMuted; font.pixelSize: 10; font.family: theme.uiFont
                        Layout.preferredWidth: 30; horizontalAlignment: Text.AlignRight
                    }
                }

                // Floating Global Input Selector
                Rectangle {
                    id: sourceSelectorBtn
                    Layout.fillWidth: true
                    height: 28
                    radius: 9
                    color: theme.controlBg
                    border.color: sourcePopup.visible ? theme.accent : theme.rimLight
                    clip: true
                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 9
                        anchors.rightMargin: 8
                        spacing: 6
                        Text {
                            Layout.fillWidth: true
                            text: homeTab.currentSourceDesc
                            color: theme.text; font.pixelSize: 11; font.family: theme.uiFont; elide: Text.ElideRight
                        }
                        Text { text: "\uf078"; color: theme.textMuted; font.pixelSize: 9; font.family: theme.iconFont }
                    }
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            if (sourcePopup.visible) {
                                sourcePopup.close();
                            } else {
                                sinkPopup.close();
                                scanAudioDevicesProc.running = true;
                                sourcePopup.open();
                            }
                        }
                    }
                    Popup {
                        id: sourcePopup
                        y: parent.height + 8
                        width: 245
                        padding: 6
                        modal: false
                        focus: true
                        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent
                        background: Rectangle {
                            color: "#121216"
                            radius: 12
                            border.color: theme.accent
                            border.width: 1
                        }
                        contentItem: Column {
                            spacing: 4
                            Repeater {
                                model: sourcesModel
                                Rectangle {
                                    width: 233
                                    height: 28
                                    radius: 8
                                    color: (homeTab.currentSourceId === model.sourceName) ? theme.chipActiveBg : "transparent"
                                    Text {
                                        anchors.fill: parent
                                        anchors.leftMargin: 8
                                        anchors.rightMargin: 8
                                        verticalAlignment: Text.AlignVCenter
                                        text: model.desc
                                        color: (homeTab.currentSourceId === model.sourceName) ? theme.accent : theme.text
                                        font.pixelSize: 11
                                        font.family: theme.uiFont
                                        elide: Text.ElideRight
                                    }
                                    MouseArea {
                                        anchors.fill: parent
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: {
                                            homeTab.switchGlobalInput(model.sourceName, model.desc);
                                            sourcePopup.close();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Brightness Slider
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8
                    Text { text: "\uf185"; color: theme.textMuted; font.pixelSize: 12; font.family: theme.iconFont }
                    Slider {
                        id: brightSlider
                        Layout.fillWidth: true
                        implicitHeight: 18
                        from: 1; to: 100; value: homeTab.brightnessPct
                        onMoved: {
                            homeTab.brightnessPct = value;
                            homeTab.pendingBright = value;
                            brightApplyTimer.restart();
                        }
                        onPressedChanged: {
                            if (!pressed && homeTab.pendingBright >= 0) {
                                brightApplyTimer.stop();
                                exec("brightnessctl", ["set", Math.round(value) + "%"]);
                            }
                        }
                        background: Rectangle {
                            x: brightSlider.leftPadding
                            y: brightSlider.topPadding + brightSlider.availableHeight / 2 - height / 2
                            width: brightSlider.availableWidth; height: 5; radius: 3; color: "#242429"
                            Rectangle { width: brightSlider.visualPosition * parent.width; height: parent.height; radius: 3; color: theme.accent }
                        }
                        handle: Rectangle {
                            x: brightSlider.leftPadding + brightSlider.visualPosition * (brightSlider.availableWidth - width)
                            y: brightSlider.topPadding + brightSlider.availableHeight / 2 - height / 2
                            width: 13; height: 13; radius: 7; color: "#FFFFFF"
                        }
                    }
                    Text {
                        text: Math.round(brightSlider.value) + "%"
                        color: theme.textMuted; font.pixelSize: 10; font.family: theme.uiFont
                        Layout.preferredWidth: 30; horizontalAlignment: Text.AlignRight
                    }
                }
            }
        }

        // Card 3 — Expanded Roomy Quick Notes Card (225px)
        Rectangle {
            Layout.preferredWidth: 225
            Layout.fillHeight: true
            color: theme.cardBg
            radius: 18
            border.color: theme.cardBorder
            border.width: 1

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 12
                spacing: 8

                RowLayout {
                    Layout.fillWidth: true
                    Text {
                        text: "NOTES"
                        color: theme.textMuted
                        font.pixelSize: 10
                        font.bold: true
                        font.family: theme.uiFont
                    }
                    Item { Layout.fillWidth: true }
                    Rectangle {
                        width: 22; height: 22; radius: 6
                        color: theme.controlBg
                        Text { text: "\uf08e"; anchors.centerIn: parent; color: theme.accent; font.pixelSize: 10; font.family: theme.iconFont }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: shell.selectTab("Notes") }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    color: theme.cardInner
                    radius: 13
                    border.color: theme.cardBorder
                    border.width: 1

                    ListView {
                        id: notesList
                        anchors.fill: parent
                        anchors.margins: 8
                        clip: true
                        spacing: 6
                        model: homeTab.cachedNoteItems
                        delegate: Rectangle {
                            width: notesList.width
                            height: 32
                            radius: 8
                            color: "#1A1A1E"
                            border.color: theme.cardBorder
                            border.width: 1
                            RowLayout {
                                anchors.fill: parent
                                anchors.leftMargin: 10
                                anchors.rightMargin: 10
                                anchors.verticalCenter: parent.verticalCenter
                                spacing: 8
                                Rectangle {
                                    width: 14; height: 14; radius: 7
                                    color: modelData.done ? theme.accent : "transparent"
                                    border.color: modelData.done ? theme.accent : theme.textMuted
                                    border.width: 1
                                }
                                Text {
                                    Layout.fillWidth: true
                                    text: modelData.text
                                    color: theme.text
                                    font.pixelSize: 11
                                    font.family: theme.uiFont
                                    elide: Text.ElideRight
                                }
                            }
                        }
                    }
                }
            }
        }

        // Card 4 — Bluetooth Devices Card (155px, loop-free)
        Rectangle {
            Layout.preferredWidth: 155
            Layout.fillHeight: true
            color: theme.cardBg
            radius: 18
            border.color: theme.cardBorder
            border.width: 1

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 12
                spacing: 8

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 4
                    Text {
                        Layout.fillWidth: true
                        text: "BLUETOOTH"
                        color: theme.textMuted
                        font.pixelSize: 10
                        font.bold: true
                        font.family: theme.uiFont
                        elide: Text.ElideRight
                    }
                    Rectangle {
                        width: 20; height: 20; radius: 6
                        color: theme.controlBg
                        Text { anchors.centerIn: parent; text: "\uf021"; color: theme.accent; font.pixelSize: 10; font.family: theme.iconFont }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; enabled: shell.bluetoothPowered; onClicked: homeTab.refreshBt() }
                        NumberAnimation on rotation {
                            running: btScanProc.running
                            loops: Animation.Infinite
                            from: 0; to: -360; duration: 1000
                        }
                    }
                    Rectangle {
                        width: 20; height: 20; radius: 6
                        color: theme.controlBg
                        Text { anchors.centerIn: parent; text: "\uf013"; color: theme.textMuted; font.pixelSize: 10; font.family: theme.iconFont }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; enabled: shell.bluetoothPowered; onClicked: exec("blueman-manager", []) }
                    }
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.alignment: Qt.AlignTop
                    spacing: 6

                    // Paired devices section
                    RowLayout {
                        Layout.fillWidth: true
                        visible: shell.bluetoothPowered && btModel.count > 0
                        Text {
                            text: "PAIRED (" + btModel.count + ")"
                            color: theme.textMuted
                            font.pixelSize: 9
                            font.bold: true
                            font.family: theme.uiFont
                        }
                        Item { Layout.fillWidth: true }
                    }
                    ListView {
                        Layout.fillWidth: true
                        visible: shell.bluetoothPowered && btModel.count > 0
                        clip: true
                        spacing: 4
                        implicitHeight: Math.min(32 * btModel.count, 110)
                        model: btModel
                        delegate: Rectangle {
                            width: ListView.view.width
                            height: 32
                            radius: 7
                            color: model.connected ? theme.chipActiveBg : theme.cardInner
                            border.color: model.connected ? Qt.rgba(0.66, 0.50, 0.98, 0.4) : theme.cardBorder
                            border.width: 1
                            RowLayout {
                                anchors.fill: parent
                                anchors.leftMargin: 8
                                anchors.rightMargin: 8
                                spacing: 6
                                Text {
                                    text: "\uf294"
                                    color: model.connected ? theme.accent : theme.textMuted
                                    font.pixelSize: 11
                                    font.family: theme.iconFont
                                }
                                ColumnLayout {
                                    Layout.fillWidth: true
                                    spacing: 0
                                    Text {
                                        Layout.fillWidth: true
                                        text: model.devName
                                        color: theme.text
                                        font.pixelSize: 10
                                        font.bold: true
                                        font.family: theme.uiFont
                                        elide: Text.ElideRight
                                    }
                                    Text {
                                        text: model.connected ? ("Connected · " + model.battery + "%") : "Not connected"
                                        color: model.connected ? theme.accent : theme.textDim
                                        font.pixelSize: 8
                                        font.family: theme.uiFont
                                    }
                                }
                            }
                            MouseArea {
                                anchors.fill: parent
                                cursorShape: Qt.PointingHandCursor
                                enabled: shell.bluetoothPowered
                                onClicked: {
                                    var action = model.connected ? "disconnect" : "connect";
                                    exec("sh", ["-c", "bluetoothctl " + action + " " + model.mac]);
                                    btModel.setProperty(index, "connected", !model.connected);
                                }
                            }
                        }
                    }

                    Item {
                        visible: shell.bluetoothPowered && btModel.count === 0
                        Layout.fillWidth: true
                        implicitHeight: 60
                        Text {
                            anchors.centerIn: parent
                            text: "No Bluetooth devices"
                            color: theme.textDim
                            font.pixelSize: 11
                            font.family: theme.uiFont
                        }
                    }

                    Item {
                        visible: !shell.bluetoothPowered
                        Layout.fillWidth: true
                        implicitHeight: 60
                        Text {
                            anchors.centerIn: parent
                            text: "Bluetooth off"
                            color: theme.textDim
                            font.pixelSize: 11
                            font.bold: true
                            font.family: theme.uiFont
                        }
                    }
                }
            }
        }

        // Column 5 — Split Vertically: Compact Top Workspaces Card + Roomy Bottom 3x2 Quick Actions Card
        ColumnLayout {
            Layout.preferredWidth: 195
            Layout.fillHeight: true
            spacing: 10

            // Top Card: Compact Workspaces Grid + WS (n) < + >
            Rectangle {
                Layout.fillWidth: true
                Layout.preferredHeight: 112
                color: theme.cardBg
                radius: 18
                border.color: theme.cardBorder
                border.width: 1

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 10
                    spacing: 6

                    Grid {
                        id: wsGrid
                        columns: 5
                        spacing: 4
                        Layout.fillWidth: true

                        Repeater {
                            model: 10
                            Rectangle {
                                width: Math.floor((wsGrid.width - 4 * 4) / 5)
                                height: 24
                                radius: 7
                                color: (index + 1 === homeTab.activeWorkspace) ? theme.accent : theme.cardInner
                                border.color: (index + 1 === homeTab.activeWorkspace) ? theme.accent : theme.cardBorder
                                border.width: 1

                                Text {
                                    text: index + 1
                                    anchors.centerIn: parent
                                    color: (index + 1 === homeTab.activeWorkspace) ? "#050505" : theme.textMuted
                                    font.pixelSize: 11
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: focusWorkspace(index + 1)
                                }
                            }
                        }
                    }

                    // WS (n) < + > directly below numbers
                    RowLayout {
                        Layout.fillWidth: true
                        height: 24
                        spacing: 4

                        Text {
                            text: "WS " + homeTab.activeWorkspace
                            color: theme.text
                            font.pixelSize: 11
                            font.bold: true
                            font.family: theme.uiFont
                        }

                        Item { Layout.fillWidth: true }

                        Rectangle {
                            width: 24; height: 22; radius: 6
                            color: theme.controlBg; border.color: theme.rimLight
                            Text { text: "\uf053"; anchors.centerIn: parent; color: theme.text; font.pixelSize: 10; font.family: theme.iconFont }
                            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: focusWorkspace(Math.max(1, homeTab.activeWorkspace - 1)) }
                        }
                        Rectangle {
                            width: 24; height: 22; radius: 6
                            color: theme.controlBg; border.color: theme.rimLight
                            Text { text: "\uf067"; anchors.centerIn: parent; color: theme.accent; font.pixelSize: 10; font.family: theme.iconFont }
                            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: exec("niri", ["msg", "action", "focus-workspace-down"]) }
                        }
                        Rectangle {
                            width: 24; height: 22; radius: 6
                            color: theme.controlBg; border.color: theme.rimLight
                            Text { text: "\uf054"; anchors.centerIn: parent; color: theme.text; font.pixelSize: 10; font.family: theme.uiFont }
                            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: focusWorkspace(homeTab.activeWorkspace + 1) }
                        }
                    }
                }
            }

            // Bottom Card: Roomy 3x2 Quick-Action Grid Card
            Rectangle {
                Layout.fillWidth: true
                Layout.fillHeight: true
                color: theme.cardBg
                radius: 18
                border.color: theme.cardBorder
                border.width: 1

                GridLayout {
                    id: actionsGrid
                    anchors.fill: parent
                    anchors.margins: 10
                    columns: 3
                    rowSpacing: 6
                    columnSpacing: 6

                    property bool micMuted: false

                    // 1. Caffeine
                    Rectangle {
                        Layout.fillWidth: true; Layout.fillHeight: true; radius: 11
                        color: homeTab.caffeineActive ? theme.chipActiveBg : theme.cardInner
                        border.color: homeTab.caffeineActive ? theme.accent : theme.cardBorder
                        border.width: 1
                        Text { anchors.centerIn: parent; text: "\uf0e7"; color: homeTab.caffeineActive ? theme.accent : theme.text; font.pixelSize: 13; font.family: theme.iconFont }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: homeTab.caffeineActive = !homeTab.caffeineActive }
                    }

                    // 2. Global Mic Mute
                    Rectangle {
                        Layout.fillWidth: true; Layout.fillHeight: true; radius: 11
                        color: actionsGrid.micMuted ? "#2E151B" : theme.cardInner
                        border.color: actionsGrid.micMuted ? "#F87171" : theme.cardBorder
                        border.width: 1
                        Text { anchors.centerIn: parent; text: actionsGrid.micMuted ? "\uf131" : "\uf130"; color: actionsGrid.micMuted ? "#F87171" : theme.text; font.pixelSize: 13; font.family: theme.iconFont }
                        MouseArea {
                            anchors.fill: parent; cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                actionsGrid.micMuted = !actionsGrid.micMuted;
                                exec("wpctl", ["set-mute", "@DEFAULT_AUDIO_SOURCE@", "toggle"]);
                            }
                        }
                    }

                    // 3. Shield (Empty function)
                    Rectangle {
                        Layout.fillWidth: true; Layout.fillHeight: true; radius: 11
                        color: theme.cardInner; border.color: theme.cardBorder; border.width: 1
                        Text { anchors.centerIn: parent; text: "\uf132"; color: theme.text; font.pixelSize: 13; font.family: theme.iconFont }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: homeTab.onShieldClicked() }
                    }

                    // 4. Region Screenshot
                    Rectangle {
                        Layout.fillWidth: true; Layout.fillHeight: true; radius: 11
                        color: theme.cardInner; border.color: theme.cardBorder; border.width: 1
                        Text { anchors.centerIn: parent; text: "\uf0c4"; color: theme.text; font.pixelSize: 13; font.family: theme.iconFont }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: exec("sh", ["-c", "grim -g \"$(slurp)\" - | wl-copy"]) }
                    }

                    // 5. Color Palette / Brush (Empty function)
                    Rectangle {
                        Layout.fillWidth: true; Layout.fillHeight: true; radius: 11
                        color: theme.cardInner; border.color: theme.cardBorder; border.width: 1
                        Text { anchors.centerIn: parent; text: "\uf1fc"; color: theme.text; font.pixelSize: 13; font.family: theme.iconFont }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: homeTab.onPaletteClicked() }
                    }

                    // 6. Search / App Launcher (Empty function)
                    Rectangle {
                        Layout.fillWidth: true; Layout.fillHeight: true; radius: 11
                        color: theme.cardInner; border.color: theme.cardBorder; border.width: 1
                        Text { anchors.centerIn: parent; text: "\uf002"; color: theme.text; font.pixelSize: 13; font.family: theme.iconFont }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: homeTab.onLauncherClicked() }
                    }
                }
            }
        }
    }

    ListModel { id: btModel }
    ListModel { id: btAvailModel }
    property string btSection: ""

    Process {
        id: btScanProc
        running: true
        command: ["sh", "-c",
            "printf 'PAIRED\\n'; bluetoothctl devices Paired | while read -r _ mac name; do " +
            "conn=$(bluetoothctl info \"$mac\" | grep -q 'Connected: yes' && echo 1 || echo 0); " +
            "bat=$(bluetoothctl info \"$mac\" | sed -n 's/.*Battery Percentage:.*(\\([0-9]*\\)).*/\\1/p' | head -n1); " +
            "printf '%s|%s|%s|%s\\n' \"$mac\" \"$conn\" \"$name\" \"$bat\"; done; " +
            "printf 'AVAILABLE\\n'; bluetoothctl devices | while read -r _ mac name; do " +
            "printf '%s|%s\\n' \"$mac\" \"$name\"; done"
        ]
        stdout: SplitParser {
            splitMarker: "\n"
            onRead: (line) => {
                if (line === "PAIRED") { btSection = "PAIRED"; return; }
                if (line === "AVAILABLE") { btSection = "AVAILABLE"; return; }
                var p = line.split("|");
                if (btSection === "PAIRED" && p.length >= 4) {
                    var bat = parseInt(p[3], 10);
                    btModel.append({ mac: p[0], connected: p[1] === "1", devName: p[2], battery: isNaN(bat) ? -1 : bat });
                } else if (btSection === "AVAILABLE" && p.length >= 2) {
                    btAvailModel.append({ mac: p[0], devName: p[1] });
                }
            }
        }
    }

    function refreshBt() {
        btModel.clear();
        btAvailModel.clear();
        btSection = "";
        btScanProc.running = true;
    }

    property var cachedNoteItems: []

    FileView {
        id: sharedNotesFile
        path: theme.notesPath
        blockWrites: false
        onLoaded: {
            var raw = text().trim();
            var parsedArr = [];

            if (raw !== "") {
                try {
                    var arr = JSON.parse(raw);
                    if (Array.isArray(arr)) {
                        parsedArr = arr;
                    }
                } catch (e) {
                    var lines = raw.split(/\r?\n/);
                    for (var i = 0; i < lines.length; i++) {
                        var t = lines[i].trim();
                        if (t !== "") {
                            parsedArr.push({ id: String(Date.now() + i), text: t, done: false });
                        }
                    }
                }
            }

            homeTab.cachedNoteItems = parsedArr;
        }
    }
}
