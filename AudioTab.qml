import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Shapes
import Quickshell
import Quickshell.Io

Item {
    id: audioTab

    width: parent.width
    height: parent.height

    property string defaultSinkName: ""
    property string defaultSinkDesc: "Default Output"
    property string defaultSourceName: ""
    property string defaultSourceDesc: "Default Input"
    property bool globalOutMuted: false
    property bool globalMicMuted: false
    property real pendingOutVol: -1
    property real pendingMicVol: -1

    property var expandedApps: ({})
    property var appStreamsMap: ({}) // appName -> [ { type: "out"|"in", streamId, tabTitle, vol, muted, deviceName, deviceDesc } ]
    property var sinksList: []       // [ { name, desc } ]
    property var sourcesList: []     // [ { name, desc } ]

    readonly property bool dropdownOpen: globalOutPopup.visible || globalInPopup.visible

    ListModel { id: groupedAppsModel }

    Connections {
        target: shell
        function onNotchStateChanged() {
            if (shell.notchState !== 2) {
                globalOutPopup.close();
                globalInPopup.close();
            }
        }
        function onCurrentTabChanged() {
            if (shell.currentTab !== "Audio") {
                globalOutPopup.close();
                globalInPopup.close();
            }
        }
    }

    Component.onCompleted: refreshAll()
    onVisibleChanged: {
        if (visible) refreshAll();
        else {
            globalOutPopup.close();
            globalInPopup.close();
        }
    }

    function refreshAll() {
        scanAudioProc.running = false;
        scanAudioProc.running = true;
    }

    function shortDevName(desc) {
        if (!desc) return "Default";
        return desc.replace(/^Built-in Audio\s*/i, "").replace(/^Family \d+h.*Controller\s*/i, "");
    }

    function toggleAppExpand(appName) {
        var next = Object.assign({}, expandedApps);
        if (next[appName]) delete next[appName];
        else next[appName] = true;
        expandedApps = next;
    }

    // ---- Global Output & Input Control ----
    function switchGlobalSink(sinkName, sinkDesc) {
        defaultSinkName = sinkName;
        defaultSinkDesc = sinkDesc;
        var script = "pactl set-default-sink '" + sinkName + "' && " +
                     "pactl list short sink-inputs | awk '{print $1}' | xargs -r -I{} pactl move-sink-input {} '" + sinkName + "'";
        Quickshell.execDetached(["sh", "-c", script]);
    }

    function switchGlobalSource(srcName, srcDesc) {
        defaultSourceName = srcName;
        defaultSourceDesc = srcDesc;
        var script = "pactl set-default-source '" + srcName + "' && " +
                     "pactl list short source-outputs | awk '{print $1}' | xargs -r -I{} pactl move-source-output {} '" + srcName + "'";
        Quickshell.execDetached(["sh", "-c", script]);
    }

    // ---- Per-App & Per-Stream Control (Both Output "out" & Input "in") ----
    function setStreamVolume(groupIdx, appName, streamIdx, pct) {
        var list = appStreamsMap[appName] || [];
        if (streamIdx < 0 || streamIdx >= list.length) return;
        var rounded = Math.round(pct);
        var st = list[streamIdx];
        st.vol = rounded;

        // Recompute parent app's average Output & Input volumes
        var outSum = 0, outCnt = 0, inSum = 0, inCnt = 0;
        for (var i = 0; i < list.length; i++) {
            if (list[i].type === "out") { outSum += list[i].vol; outCnt++; }
            else { inSum += list[i].vol; inCnt++; }
        }
        if (groupIdx >= 0 && groupIdx < groupedAppsModel.count) {
            if (outCnt > 0) groupedAppsModel.setProperty(groupIdx, "outVol", Math.round(outSum / outCnt));
            if (inCnt > 0) groupedAppsModel.setProperty(groupIdx, "inVol", Math.round(inSum / inCnt));
        }

        var copy = Object.assign({}, appStreamsMap);
        copy[appName] = list.slice();
        appStreamsMap = copy;

        var cmd = (st.type === "out") ? "set-sink-input-volume" : "set-source-output-volume";
        Quickshell.execDetached(["pactl", cmd, String(st.streamId), rounded + "%"]);
    }

    function setWholeAppTypeVolume(groupIdx, appName, streamType, pct) {
        var list = appStreamsMap[appName] || [];
        var rounded = Math.round(pct);
        var hasReal = false;
        for (var i = 0; i < list.length; i++) {
            if (list[i].type === streamType) { hasReal = true; break; }
        }
        if (!hasReal) return;
        if (groupIdx >= 0 && groupIdx < groupedAppsModel.count) {
            groupedAppsModel.setProperty(groupIdx, streamType === "out" ? "outVol" : "inVol", rounded);
        }
        var cmds = [];
        var pactlCmd = (streamType === "out") ? "set-sink-input-volume" : "set-source-output-volume";
        for (var i = 0; i < list.length; i++) {
            if (list[i].type === streamType) {
                list[i].vol = rounded;
                cmds.push("pactl " + pactlCmd + " " + list[i].streamId + " " + rounded + "%");
            }
        }
        var copy = Object.assign({}, appStreamsMap);
        copy[appName] = list.slice();
        appStreamsMap = copy;
        if (cmds.length > 0) Quickshell.execDetached(["sh", "-c", cmds.join(" && ")]);
    }

    function toggleStreamMute(appName, streamIdx) {
        var list = appStreamsMap[appName] || [];
        if (streamIdx < 0 || streamIdx >= list.length) return;
        var st = list[streamIdx];
        st.muted = !st.muted;

        var copy = Object.assign({}, appStreamsMap);
        copy[appName] = list.slice();
        appStreamsMap = copy;

        var cmd = (st.type === "out") ? "set-sink-input-mute" : "set-source-output-mute";
        Quickshell.execDetached(["pactl", cmd, String(st.streamId), st.muted ? "1" : "0"]);
    }

    function moveStreamDevice(appName, streamIdx, devName, devDesc) {
        var list = appStreamsMap[appName] || [];
        if (streamIdx < 0 || streamIdx >= list.length) return;
        var st = list[streamIdx];
        st.deviceName = devName;
        st.deviceDesc = devDesc;

        var copy = Object.assign({}, appStreamsMap);
        copy[appName] = list.slice();
        appStreamsMap = copy;

        var cmd = (st.type === "out") ? "move-sink-input" : "move-source-output";
        Quickshell.execDetached(["pactl", cmd, String(st.streamId), devName]);
    }

    function moveWholeAppDevice(appName, streamType, devName, devDesc) {
        var list = appStreamsMap[appName] || [];
        var hasReal = false;
        for (var i = 0; i < list.length; i++) {
            if (list[i].type === streamType) { hasReal = true; break; }
        }
        if (!hasReal) return;
        var cmds = [];
        var cmd = (streamType === "out") ? "move-sink-input" : "move-source-output";
        for (var i = 0; i < list.length; i++) {
            if (list[i].type === streamType) {
                list[i].deviceName = devName;
                list[i].deviceDesc = devDesc;
                cmds.push("pactl " + cmd + " " + list[i].streamId + " '" + devName + "'");
            }
        }
        var copy = Object.assign({}, appStreamsMap);
        copy[appName] = list.slice();
        appStreamsMap = copy;
        if (cmds.length > 0) Quickshell.execDetached(["sh", "-c", cmds.join(" && ")]);
    }

    Timer {
        id: outVolTimer
        interval: 40
        repeat: false
        onTriggered: {
            if (audioTab.pendingOutVol >= 0) {
                Quickshell.execDetached(["wpctl", "set-volume", "@DEFAULT_AUDIO_SINK@", Math.round(audioTab.pendingOutVol) + "%"]);
            }
        }
    }

    Timer {
        id: micVolTimer
        interval: 40
        repeat: false
        onTriggered: {
            if (audioTab.pendingMicVol >= 0) {
                Quickshell.execDetached(["wpctl", "set-volume", "@DEFAULT_AUDIO_SOURCE@", Math.round(audioTab.pendingMicVol) + "%"]);
            }
        }
    }

    // Single unified PipeWire/PulseAudio snapshot (sinks, sources, sink-inputs, source-outputs)
    Process {
        id: scanAudioProc
        running: false
        command: [
            "sh", "-c",
            "printf 'SINKS\\n'; pactl -f json list sinks 2>/dev/null; " +
            "printf '\\nSOURCES\\n'; pactl -f json list sources 2>/dev/null; " +
            "printf '\\nDEFSINK\\n'; pactl get-default-sink; " +
            "printf '\\nDEFSRC\\n'; pactl get-default-source; " +
            "printf '\\nOUTVOL\\n'; wpctl get-volume @DEFAULT_AUDIO_SINK@; " +
            "printf '\\nINVOL\\n'; wpctl get-volume @DEFAULT_AUDIO_SOURCE@; " +
            "printf '\\nSINKIN\\n'; pactl -f json list sink-inputs 2>/dev/null; " +
            "printf '\\nSRCOUT\\n'; pactl -f json list source-outputs 2>/dev/null"
        ]
        stdout: StdioCollector {
            onStreamFinished: {
                var blocks = text.split(/\n(?=SINKS|SOURCES|DEFSINK|DEFSRC|OUTVOL|INVOL|SINKIN|SRCOUT)/);
                var raw = {};
                for (var b = 0; b < blocks.length; b++) {
                    var nl = blocks[b].indexOf("\n");
                    if (nl !== -1) raw[blocks[b].substring(0, nl)] = blocks[b].substring(nl + 1).trim();
                }

                audioTab.defaultSinkName = raw["DEFSINK"] || "";
                audioTab.defaultSourceName = raw["DEFSRC"] || "";

                var sinkMap = {};
                var nextSinks = [];
                try {
                    var sArr = JSON.parse(raw["SINKS"] || "[]");
                    for (var i = 0; i < sArr.length; i++) {
                        var sDesc = sArr[i].description || sArr[i].name;
                        sinkMap[sArr[i].index] = { name: sArr[i].name, desc: sDesc };
                        nextSinks.push({ name: sArr[i].name, desc: sDesc });
                        if (sArr[i].name === audioTab.defaultSinkName) audioTab.defaultSinkDesc = sDesc;
                    }
                } catch (e) {}
                audioTab.sinksList = nextSinks;

                var srcMap = {};
                var nextSources = [];
                try {
                    var mArr = JSON.parse(raw["SOURCES"] || "[]");
                    for (var j = 0; j < mArr.length; j++) {
                        if (mArr[j].name && mArr[j].name.endsWith(".monitor") && mArr.length > 1) continue;
                        var mDesc = mArr[j].description || mArr[j].name;
                        srcMap[mArr[j].index] = { name: mArr[j].name, desc: mDesc };
                        nextSources.push({ name: mArr[j].name, desc: mDesc });
                        if (mArr[j].name === audioTab.defaultSourceName) audioTab.defaultSourceDesc = mDesc;
                    }
                } catch (e) {}
                audioTab.sourcesList = nextSources;
                var ov = (raw["OUTVOL"] || "").match(/Volume:\s*([0-9.]+)/);
                if (ov) globalOutSlider.value = Math.round(parseFloat(ov[1]) * 100);
                audioTab.globalOutMuted = (raw["OUTVOL"] || "").indexOf("[MUTED]") !== -1;
                var iv = (raw["INVOL"] || "").match(/Volume:\s*([0-9.]+)/);
                if (iv) globalMicSlider.value = Math.round(parseFloat(iv[1]) * 100);
                audioTab.globalMicMuted = (raw["INVOL"] || "").indexOf("[MUTED]") !== -1;
                // Group both Playback ("out") and Recording/Mic ("in") streams per application
                groupedAppsModel.clear();
                var groups = {};
                var order = [];
                function ingestStreams(jsonStr, kind, devLookup, fallbackDesc) {
                    try {
                        var arr = JSON.parse(jsonStr || "[]");
                        for (var k = 0; k < arr.length; k++) {
                            var st = arr[k];
                            var props = st.properties || {};
                            var rawApp = props["application.name"] || props["application.process.binary"] || "Application";
                            if (rawApp === "pactl" || rawApp === "wpctl" || rawApp === "PulseAudio Volume Control") continue;

                            var bin = (props["application.process.binary"] || "").toLowerCase();
                            var appName = rawApp;
                            if (bin.indexOf("vesktop") !== -1 || rawApp.toLowerCase().indexOf("vesktop") !== -1) appName = "vesktop";
                            else if (bin.indexOf("waterfox") !== -1 || rawApp.toLowerCase().indexOf("waterfox") !== -1) appName = "Waterfox";
                            else if (rawApp === "WEBRTC VoiceEngine" && bin !== "") appName = bin;
                            var iconName = props["application.icon-name"] || bin || appName.toLowerCase();
                            var tabTitle = props["media.name"] || (kind === "in" ? "Microphone Input" : appName);

                            var pct = 100;
                            if (st.volume) {
                                var vKeys = Object.keys(st.volume);
                                if (vKeys.length > 0 && st.volume[vKeys[0]].value_percent) {
                                    pct = parseInt(st.volume[vKeys[0]].value_percent.replace("%", ""), 10) || 0;
                                }
                            }

                            var devId = (kind === "out") ? st.sink : st.source;
                            var devInfo = devLookup[devId] || { name: "", desc: fallbackDesc };

                            // Case-insensitive merge so "vesktop" and "Vesktop" combine into one card
                            var matchKey = appName;
                            for (var existing in groups) {
                                if (existing.toLowerCase() === appName.toLowerCase()) {
                                    matchKey = existing;
                                    break;
                                }
                            }

                            if (!groups[matchKey]) {
                                groups[matchKey] = {
                                    appName: matchKey,
                                    iconName: iconName,
                                    streams: [],
                                    outVol: 100, hasOut: false,
                                    inVol: 100, hasIn: false,
                                    inDeviceDesc: ""
                                };
                                order.push(matchKey);
                            }

                            groups[matchKey].streams.push({
                                type: kind,
                                streamId: st.index,
                                tabTitle: tabTitle,
                                vol: pct,
                                muted: !!st.mute,
                                deviceName: devInfo.name,
                                deviceDesc: devInfo.desc
                            });

                            if (kind === "out") { groups[matchKey].outVol = pct; groups[matchKey].hasOut = true; }
                            else { groups[matchKey].inVol = pct; groups[matchKey].hasIn = true; groups[matchKey].inDeviceDesc = devInfo.desc; }
                        }
                    } catch (e) {}
                }
                ingestStreams(raw["SINKIN"], "out", sinkMap, audioTab.defaultSinkDesc);
                ingestStreams(raw["SRCOUT"], "in", srcMap, audioTab.defaultSourceDesc);
                var nextMap = {};
                for (var g = 0; g < order.length; g++) {
                    var nm = order[g];
                    var grp = groups[nm];
                    nextMap[nm] = grp.streams;
                    groupedAppsModel.append({
                        appName: nm,
                        iconName: grp.iconName,
                        outVol: grp.outVol,
                        hasOut: grp.hasOut,
                        inVol: grp.hasIn ? grp.inVol : 100,
                        hasIn: grp.hasIn || grp.hasOut,
                        inDeviceDesc: grp.inDeviceDesc || audioTab.defaultSourceDesc
                    });
                }
                audioTab.appStreamsMap = nextMap;
            }
        }
    }
    // ---- Main Audio Mixer Layout ----
    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 8
        anchors.bottomMargin: 12
        spacing: 10
        // ---- Top Global Bar (Output Dropdown + Input Dropdown + Visible Output & Mic Sliders) ----
        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: 46
            Layout.maximumHeight: 46
            spacing: 10
            // 1. Global Output Device Selector
            Rectangle {
                Layout.preferredWidth: 215
                Layout.fillHeight: true
                radius: 11
                color: "#151519"
                border.color: globalOutPopup.visible ? theme.accent : "#26262C"
                border.width: 1
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: globalOutPopup.visible ? globalOutPopup.close() : globalOutPopup.open() }
                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 10
                    anchors.rightMargin: 10
                    spacing: 6
                    Text { text: "\uf028"; color: theme.accent; font.pixelSize: 11; font.family: theme.iconFont }
                    Text {
                        Layout.fillWidth: true
                        text: audioTab.shortDevName(audioTab.defaultSinkDesc)
                        color: theme.text
                        font.pixelSize: 11
                        font.bold: true
                        font.family: theme.uiFont
                        elide: Text.ElideRight
                    }
                    Text { text: "\uf078"; color: theme.textMuted; font.pixelSize: 9; font.family: theme.iconFont }
                }
                Popup {
                    id: globalOutPopup
                    y: parent.height + 4
                    width: 260
                    padding: 6
                    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent
                    background: Rectangle { color: "#14141A"; radius: 11; border.color: theme.accent; border.width: 1 }
                    contentItem: Column {
                        spacing: 3
                        Repeater {
                            model: audioTab.sinksList
                            Rectangle {
                                width: 248
                                height: 28
                                radius: 7
                                color: (audioTab.defaultSinkName === modelData.name) ? theme.chipActiveBg : (soHov.hovered ? "#1E1E26" : "transparent")
                                HoverHandler { id: soHov; cursorShape: Qt.PointingHandCursor }
                                TapHandler {
                                    onTapped: {
                                        audioTab.switchGlobalSink(modelData.name, modelData.desc);
                                        globalOutPopup.close();
                                    }
                                }
                                Text {
                                    anchors.fill: parent
                                    anchors.leftMargin: 8; anchors.rightMargin: 8
                                    verticalAlignment: Text.AlignVCenter
                                    text: modelData.desc
                                    color: (audioTab.defaultSinkName === modelData.name) ? theme.accent : theme.text
                                    font.pixelSize: 11
                                    font.family: theme.uiFont
                                    elide: Text.ElideRight
                                }
                            }
                        }
                    }
                }
            }
            // 2. Global Input (Mic) Device Selector
            Rectangle {
                Layout.preferredWidth: 195
                Layout.fillHeight: true
                radius: 11
                color: "#151519"
                border.color: globalInPopup.visible ? theme.accent : "#26262C"
                border.width: 1
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: globalInPopup.visible ? globalInPopup.close() : globalInPopup.open() }
                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 10
                    anchors.rightMargin: 10
                    spacing: 6
                    Text { text: "\uf130"; color: theme.accent; font.pixelSize: 11; font.family: theme.iconFont }
                    Text {
                        Layout.fillWidth: true
                        text: audioTab.shortDevName(audioTab.defaultSourceDesc)
                        color: theme.text
                        font.pixelSize: 11
                        font.bold: true
                        font.family: theme.uiFont
                        elide: Text.ElideRight
                    }
                    Text { text: "\uf078"; color: theme.textMuted; font.pixelSize: 9; font.family: theme.iconFont }
                }
                Popup {
                    id: globalInPopup
                    y: parent.height + 4
                    width: 260
                    padding: 6
                    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent
                    background: Rectangle { color: "#14141A"; radius: 11; border.color: theme.accent; border.width: 1 }
                    contentItem: Column {
                        spacing: 3
                        Repeater {
                            model: audioTab.sourcesList
                            Rectangle {
                                width: 248
                                height: 28
                                radius: 7
                                color: (audioTab.defaultSourceName === modelData.name) ? theme.chipActiveBg : (siHov.hovered ? "#1E1E26" : "transparent")
                                HoverHandler { id: siHov; cursorShape: Qt.PointingHandCursor }
                                TapHandler {
                                    onTapped: {
                                        audioTab.switchGlobalSource(modelData.name, modelData.desc);
                                        globalInPopup.close();
                                    }
                                }
                                Text {
                                    anchors.fill: parent
                                    anchors.leftMargin: 8; anchors.rightMargin: 8
                                    verticalAlignment: Text.AlignVCenter
                                    text: modelData.desc
                                    color: (audioTab.defaultSourceName === modelData.name) ? theme.accent : theme.text
                                    font.pixelSize: 11
                                    font.family: theme.uiFont
                                    elide: Text.ElideRight
                                }
                            }
                        }
                    }
                }
            }
            // 3. Global Output & Mic Sliders (Properly Given Layout.fillWidth: true so they NEVER collapse!)
            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 2
                // Global Output Row
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    Item {
                        width: 18; height: 18
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler {
                            onTapped: {
                                audioTab.globalOutMuted = !audioTab.globalOutMuted;
                                Quickshell.execDetached(["wpctl", "set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"]);
                            }
                        }
                        Text {
                            anchors.centerIn: parent
                            text: audioTab.globalOutMuted ? "\uf6a9" : "\uf028"
                            color: audioTab.globalOutMuted ? "#F87171" : theme.text
                            font.pixelSize: 11
                            font.family: theme.iconFont
                        }
                    }
                    Slider {
                        id: globalOutSlider
                        Layout.fillWidth: true
                        implicitHeight: 16
                        from: 0; to: 100; value: 50
                        onMoved: {
                            audioTab.pendingOutVol = value;
                            outVolTimer.restart();
                        }
                        onPressedChanged: {
                            if (!pressed && audioTab.pendingOutVol >= 0) {
                                outVolTimer.stop();
                                Quickshell.execDetached(["wpctl", "set-volume", "@DEFAULT_AUDIO_SINK@", Math.round(value) + "%"]);
                            }
                        }
                        background: Rectangle {
                            x: globalOutSlider.leftPadding
                            y: globalOutSlider.topPadding + globalOutSlider.availableHeight / 2 - height / 2
                            width: globalOutSlider.availableWidth
                            height: 4; radius: 2; color: "#242429"
                            Rectangle {
                                width: globalOutSlider.visualPosition * parent.width
                                height: parent.height; radius: 2
                                color: audioTab.globalOutMuted ? "#555560" : theme.accent
                            }
                        }
                        handle: Rectangle {
                            x: globalOutSlider.leftPadding + globalOutSlider.visualPosition * (globalOutSlider.availableWidth - width)
                            y: globalOutSlider.topPadding + globalOutSlider.availableHeight / 2 - height / 2
                            width: 12; height: 12; radius: 6; color: "#FFFFFF"
                        }
                    }
                    Text {
                        text: Math.round(globalOutSlider.value) + "%"
                        color: theme.textMuted
                        font.pixelSize: 10; font.bold: true; font.family: theme.uiFont
                        Layout.preferredWidth: 30
                        horizontalAlignment: Text.AlignRight
                    }
                }
                // Global Mic Input Row
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    Item {
                        width: 18; height: 18
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler {
                            onTapped: {
                                audioTab.globalMicMuted = !audioTab.globalMicMuted;
                                Quickshell.execDetached(["wpctl", "set-mute", "@DEFAULT_AUDIO_SOURCE@", "toggle"]);
                            }
                        }
                        Text {
                            anchors.centerIn: parent
                            text: audioTab.globalMicMuted ? "\uf131" : "\uf130"
                            color: audioTab.globalMicMuted ? "#F87171" : theme.text
                            font.pixelSize: 11
                            font.family: theme.iconFont
                        }
                    }
                    Slider {
                        id: globalMicSlider
                        Layout.fillWidth: true
                        implicitHeight: 16
                        from: 0; to: 100; value: 100
                        onMoved: {
                            audioTab.pendingMicVol = value;
                            micVolTimer.restart();
                        }
                        onPressedChanged: {
                            if (!pressed && audioTab.pendingMicVol >= 0) {
                                micVolTimer.stop();
                                Quickshell.execDetached(["wpctl", "set-volume", "@DEFAULT_AUDIO_SOURCE@", Math.round(value) + "%"]);
                            }
                        }
                        background: Rectangle {
                            x: globalMicSlider.leftPadding
                            y: globalMicSlider.topPadding + globalMicSlider.availableHeight / 2 - height / 2
                            width: globalMicSlider.availableWidth
                            height: 4; radius: 2; color: "#242429"
                            Rectangle {
                                width: globalMicSlider.visualPosition * parent.width
                                height: parent.height; radius: 2
                                color: audioTab.globalMicMuted ? "#555560" : "#60A5FA"
                            }
                        }
                        handle: Rectangle {
                            x: globalMicSlider.leftPadding + globalMicSlider.visualPosition * (globalMicSlider.availableWidth - width)
                            y: globalMicSlider.topPadding + globalMicSlider.availableHeight / 2 - height / 2
                            width: 12; height: 12; radius: 6; color: "#FFFFFF"
                        }
                    }
                    Text {
                        text: Math.round(globalMicSlider.value) + "%"
                        color: theme.textMuted
                        font.pixelSize: 10; font.bold: true; font.family: theme.uiFont
                        Layout.preferredWidth: 30
                        horizontalAlignment: Text.AlignRight
                    }
                }
            }
            // 4. Refresh & Pavucontrol Buttons
            Row {
                spacing: 8
                Layout.alignment: Qt.AlignVCenter
                Item {
                    width: 26; height: 26
                    HoverHandler { id: rHov; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: audioTab.refreshAll() }
                    Text { anchors.centerIn: parent; text: "\uf021"; color: rHov.hovered ? theme.accent : theme.textMuted; font.pixelSize: 12; font.family: theme.iconFont }
                }
                Item {
                    width: 26; height: 26
                    HoverHandler { id: sHov; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: Quickshell.execDetached(["pavucontrol"]) }
                    Text { anchors.centerIn: parent; text: "\uf013"; color: sHov.hovered ? theme.accent : theme.textMuted; font.pixelSize: 12; font.family: theme.iconFont }
                }
            }
        }
        // Empty State
        Rectangle {
            visible: groupedAppsModel.count === 0
            Layout.fillWidth: true
            Layout.fillHeight: true
            radius: 14
            color: theme.cardBg
            border.color: theme.cardBorder
            border.width: 1
            Text {
                anchors.centerIn: parent
                text: "No applications currently using audio output or microphone"
                color: theme.textMuted
                font.pixelSize: 12
                font.family: theme.uiFont
            }
        }
        // ---- Per-App & Per-Tab Audio Mixer (With Output & Input Sliders + Device Routing + Vampire Sub-Notch) ----
        ListView {
            id: appsList
            visible: groupedAppsModel.count > 0
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 8
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: groupedAppsModel
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
            delegate: Rectangle {
                id: appGroupDelegate
                width: appsList.width
                height: groupCol.implicitHeight
                radius: 12
                color: "#111115"
                border.color: isExpanded ? Qt.rgba(0.66, 0.50, 0.98, 0.45) : "#222228"
                border.width: 1
                clip: true
                readonly property int groupIdx: index
                readonly property string delegateAppName: model.appName
                readonly property var subStreams: audioTab.appStreamsMap[delegateAppName] || []
                readonly property bool isMultiStream: subStreams.length > 1
                readonly property bool isExpanded: isMultiStream && !!audioTab.expandedApps[delegateAppName]
                readonly property color barFill: "#1A1A20"
                readonly property real insetX: 28
                readonly property real flare: 16
                Column {
                    id: groupCol
                    width: parent.width
                    spacing: 0
                    // ---- Parent Application Bar ----
                    Rectangle {
                        width: parent.width
                        height: 46
                        color: appGroupDelegate.barFill
                        topLeftRadius: 11
                        topRightRadius: 11
                        bottomLeftRadius: appGroupDelegate.isExpanded ? 0 : 11
                        bottomRightRadius: appGroupDelegate.isExpanded ? 0 : 11
                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 12
                            anchors.rightMargin: 12
                            spacing: 10
                            // App Icon
                            Rectangle {
                                Layout.preferredWidth: 28
                                Layout.preferredHeight: 28
                                radius: 7
                                color: "#24242C"
                                clip: true
                                Image {
                                    id: appIco
                                    anchors.fill: parent
                                    anchors.margins: 2
                                    source: Quickshell.iconPath(model.iconName, true)
                                    sourceSize: Qt.size(48, 48)
                                    fillMode: Image.PreserveAspectFit
                                    visible: source.toString() !== "" && status !== Image.Error
                                }
                                Text {
                                    visible: !appIco.visible
                                    anchors.centerIn: parent
                                    text: "\uf001"
                                    color: theme.accent
                                    font.pixelSize: 12
                                    font.family: theme.iconFont
                                }
                            }
                            // App Name + Stream Count Pill
                            Row {
                                Layout.preferredWidth: 145
                                spacing: 6
                                Text {
                                    text: delegateAppName
                                    color: theme.text
                                    font.pixelSize: 12
                                    font.bold: true
                                    font.family: theme.uiFont
                                    elide: Text.ElideRight
                                    width: isMultiStream ? 110 : 140
                                    anchors.verticalCenter: parent.verticalCenter
                                }
                                Rectangle {
                                    visible: isMultiStream
                                    width: 22; height: 18; radius: 9
                                    color: theme.chipActiveBg
                                    anchors.verticalCenter: parent.verticalCenter
                                    Text {
                                        anchors.centerIn: parent
                                        text: subStreams.length
                                        color: theme.accent
                                        font.pixelSize: 10; font.bold: true; font.family: theme.uiFont
                                    }
                                }
                            }
                            // App Output Slider + Output Device Dropdown (Shown if app has playback)
                            RowLayout {
                                visible: model.hasOut
                                Layout.fillWidth: true
                                spacing: 6
                                Text { text: "\uf028"; color: theme.accent; font.pixelSize: 10; font.family: theme.iconFont }
                                Slider {
                                    id: appOutSlider
                                    Layout.fillWidth: true
                                    implicitHeight: 16
                                    from: 0; to: 100
                                    value: model.outVol
                                    onMoved: audioTab.setWholeAppTypeVolume(appGroupDelegate.groupIdx, appGroupDelegate.delegateAppName, "out", value)
                                    background: Rectangle {
                                        x: appOutSlider.leftPadding
                                        y: appOutSlider.topPadding + appOutSlider.availableHeight / 2 - height / 2
                                        width: appOutSlider.availableWidth
                                        height: 4; radius: 2; color: "#282830"
                                        Rectangle { width: appOutSlider.visualPosition * parent.width; height: parent.height; radius: 2; color: theme.accent }
                                    }
                                    handle: Rectangle {
                                        x: appOutSlider.leftPadding + appOutSlider.visualPosition * (appOutSlider.availableWidth - width)
                                        y: appOutSlider.topPadding + appOutSlider.availableHeight / 2 - height / 2
                                        width: 12; height: 12; radius: 6; color: "#FFFFFF"
                                    }
                                }
                                Text {
                                    text: Math.round(appOutSlider.value)
                                    color: theme.text
                                    font.pixelSize: 10; font.bold: true; font.family: theme.uiFont
                                    Layout.preferredWidth: 24
                                    horizontalAlignment: Text.AlignRight
                                }
                                // Per-App Output Device Dropdown Pill
                                Rectangle {
                                    width: 72; height: 22; radius: 6
                                    color: "#23232B"; border.color: "#32323E"; border.width: 1
                                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                                    TapHandler { onTapped: appOutMenu.visible ? appOutMenu.close() : appOutMenu.open() }
                                    RowLayout {
                                        anchors.fill: parent; anchors.leftMargin: 6; anchors.rightMargin: 6; spacing: 3
                                        Text { Layout.fillWidth: true; text: "Out"; color: theme.textMuted; font.pixelSize: 10; font.family: theme.uiFont }
                                        Text { text: "\uf078"; color: theme.textMuted; font.pixelSize: 8; font.family: theme.iconFont }
                                    }
                                    Popup {
                                        id: appOutMenu
                                        y: parent.height + 4
                                        x: -140
                                        width: 220
                                        padding: 5
                                        focus: false
                                        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent
                                        background: Rectangle { color: "#14141A"; radius: 10; border.color: theme.accent; border.width: 1 }
                                        contentItem: Column {
                                            spacing: 3
                                            Repeater {
                                                model: audioTab.sinksList
                                                Rectangle {
                                                    width: 210; height: 26; radius: 6
                                                    color: aoHov.hovered ? theme.chipActiveBg : "transparent"
                                                    HoverHandler { id: aoHov; cursorShape: Qt.PointingHandCursor }
                                                    TapHandler {
                                                        onTapped: {
                                                            audioTab.moveWholeAppDevice(appGroupDelegate.delegateAppName, "out", modelData.name, modelData.desc);
                                                            appOutMenu.close();
                                                        }
                                                    }
                                                    Text {
                                                        anchors.fill: parent; anchors.leftMargin: 8; anchors.rightMargin: 8
                                                        verticalAlignment: Text.AlignVCenter
                                                        text: modelData.desc
                                                        color: theme.text; font.pixelSize: 10; font.family: theme.uiFont; elide: Text.ElideRight
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            // App Input (Mic) Slider + Input Device Dropdown (Shown if app uses Mic, e.g., Vesktop!)
                            RowLayout {
                                visible: model.hasIn
                                Layout.fillWidth: true
                                spacing: 6
                                Text { text: "\uf130"; color: "#60A5FA"; font.pixelSize: 10; font.family: theme.iconFont }
                                Slider {
                                    id: appInSlider
                                    Layout.fillWidth: true
                                    implicitHeight: 16
                                    from: 0; to: 100
                                    value: model.inVol
                                    onMoved: audioTab.setWholeAppTypeVolume(appGroupDelegate.groupIdx, appGroupDelegate.delegateAppName, "in", value)
                                    background: Rectangle {
                                        x: appInSlider.leftPadding
                                        y: appInSlider.topPadding + appInSlider.availableHeight / 2 - height / 2
                                        width: appInSlider.availableWidth
                                        height: 4; radius: 2; color: "#282830"
                                        Rectangle { width: appInSlider.visualPosition * parent.width; height: parent.height; radius: 2; color: "#60A5FA" }
                                    }
                                    handle: Rectangle {
                                        x: appInSlider.leftPadding + appInSlider.visualPosition * (appInSlider.availableWidth - width)
                                        y: appInSlider.topPadding + appInSlider.availableHeight / 2 - height / 2
                                        width: 12; height: 12; radius: 6; color: "#FFFFFF"
                                    }
                                }
                                Text {
                                    text: Math.round(appInSlider.value)
                                    color: theme.text
                                    font.pixelSize: 10; font.bold: true; font.family: theme.uiFont
                                    Layout.preferredWidth: 24
                                    horizontalAlignment: Text.AlignRight
                                }
                                // Per-App Input Device Dropdown Pill
                                Rectangle {
                                    width: 72; height: 22; radius: 6
                                    color: "#23232B"; border.color: "#32323E"; border.width: 1
                                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                                    TapHandler { onTapped: appInMenu.visible ? appInMenu.close() : appInMenu.open() }
                                    RowLayout {
                                        anchors.fill: parent; anchors.leftMargin: 6; anchors.rightMargin: 6; spacing: 3
                                        Text { Layout.fillWidth: true; text: audioTab.shortDevName(model.inDeviceDesc || "Mic"); color: theme.textMuted; font.pixelSize: 9; font.family: theme.uiFont; elide: Text.ElideRight }
                                        Text { text: "\uf078"; color: theme.textMuted; font.pixelSize: 8; font.family: theme.iconFont }
                                    }
                                    Popup {
                                        id: appInMenu
                                        y: parent.height + 4
                                        x: -140
                                        width: 220
                                        padding: 5
                                        focus: false
                                        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent
                                        background: Rectangle { color: "#14141A"; radius: 10; border.color: "#60A5FA"; border.width: 1 }
                                        contentItem: Column {
                                            spacing: 3
                                            Repeater {
                                                model: audioTab.sourcesList
                                                Rectangle {
                                                    width: 210; height: 26; radius: 6
                                                    color: aiHov.hovered ? theme.chipActiveBg : "transparent"
                                                    HoverHandler { id: aiHov; cursorShape: Qt.PointingHandCursor }
                                                    TapHandler {
                                                        onTapped: {
                                                            audioTab.moveWholeAppDevice(appGroupDelegate.delegateAppName, "in", modelData.name, modelData.desc);
                                                            appInMenu.close();
                                                        }
                                                    }
                                                    Text {
                                                        anchors.fill: parent; anchors.leftMargin: 8; anchors.rightMargin: 8
                                                        verticalAlignment: Text.AlignVCenter
                                                        text: modelData.desc
                                                        color: theme.text; font.pixelSize: 10; font.family: theme.uiFont; elide: Text.ElideRight
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            // Expand Chevron (Always visible when app has >1 stream/tab, e.g., Waterfox (3) or Vesktop Out+In!)
                            Item {
                                visible: isMultiStream
                                width: 24; height: 24
                                HoverHandler { id: cHov; cursorShape: Qt.PointingHandCursor }
                                TapHandler { onTapped: audioTab.toggleAppExpand(appGroupDelegate.delegateAppName) }
                                Text {
                                    anchors.centerIn: parent
                                    text: isExpanded ? "\uf077" : "\uf078"
                                    color: cHov.hovered || isExpanded ? theme.accent : theme.textMuted
                                    font.pixelSize: 11
                                    font.family: theme.iconFont
                                }
                            }
                        }
                    }
                    // ---- Inner Hanging Mini-Notch with Inverted Quarter-Circle Vampire Corners ----
                    Item {
                        visible: appGroupDelegate.isExpanded
                        width: parent.width
                        height: innerNotchBox.implicitHeight + 10
                        Shape {
                            width: appGroupDelegate.flare; height: appGroupDelegate.flare
                            anchors.top: innerNotchBox.top; anchors.right: innerNotchBox.left; anchors.rightMargin: -1
                            ShapePath {
                                fillColor: appGroupDelegate.barFill; strokeWidth: 0
                                startX: 0; startY: 0
                                PathLine { x: appGroupDelegate.flare; y: 0 }
                                PathLine { x: appGroupDelegate.flare; y: appGroupDelegate.flare }
                                PathArc { x: 0; y: 0; radiusX: appGroupDelegate.flare; radiusY: appGroupDelegate.flare; direction: PathArc.Counterclockwise }
                            }
                        }
                        Shape {
                            width: appGroupDelegate.flare; height: appGroupDelegate.flare
                            anchors.top: innerNotchBox.top; anchors.left: innerNotchBox.right; anchors.leftMargin: -1
                            ShapePath {
                                fillColor: appGroupDelegate.barFill; strokeWidth: 0
                                startX: 0; startY: 0
                                PathLine { x: appGroupDelegate.flare; y: 0 }
                                PathArc { x: 0; y: appGroupDelegate.flare; radiusX: appGroupDelegate.flare; radiusY: appGroupDelegate.flare; direction: PathArc.Counterclockwise }
                                PathLine { x: 0; y: 0 }
                            }
                        }
                        Rectangle {
                            id: innerNotchBox
                            x: appGroupDelegate.insetX
                            width: parent.width - appGroupDelegate.insetX * 2
                            implicitHeight: tabsCol.implicitHeight + 12
                            color: appGroupDelegate.barFill
                            topLeftRadius: 0; topRightRadius: 0
                            bottomLeftRadius: 14; bottomRightRadius: 14
                            Column {
                                id: tabsCol
                                anchors.top: parent.top; anchors.left: parent.left; anchors.right: parent.right
                                anchors.topMargin: 4; anchors.leftMargin: 12; anchors.rightMargin: 12
                                spacing: 4
                                Repeater {
                                    model: appGroupDelegate.subStreams
                                    Item {
                                        width: parent.width
                                        height: 32
                                        readonly property int tabIdx: index
                                        readonly property bool isInputStream: modelData.type === "in"
                                        RowLayout {
                                            anchors.fill: parent
                                            spacing: 8
                                            Text {
                                                text: isInputStream ? "\uf130" : "\uf028"
                                                color: isInputStream ? "#60A5FA" : theme.accent
                                                font.pixelSize: 10
                                                font.family: theme.iconFont
                                            }
                                            Text {
                                                Layout.preferredWidth: 165
                                                text: modelData.tabTitle
                                                color: theme.textMuted
                                                font.pixelSize: 11
                                                font.family: theme.uiFont
                                                elide: Text.ElideRight
                                            }
                                            Slider {
                                                id: tabSlider
                                                Layout.fillWidth: true
                                                implicitHeight: 16
                                                from: 0; to: 100
                                                value: modelData.vol
                                                onMoved: audioTab.setStreamVolume(appGroupDelegate.groupIdx, appGroupDelegate.delegateAppName, tabIdx, value)
                                                background: Rectangle {
                                                    x: tabSlider.leftPadding
                                                    y: tabSlider.topPadding + tabSlider.availableHeight / 2 - height / 2
                                                    width: tabSlider.availableWidth
                                                    height: 4; radius: 2; color: "#282830"
                                                    Rectangle {
                                                        width: tabSlider.visualPosition * parent.width
                                                        height: parent.height; radius: 2
                                                        color: modelData.muted ? "#555560" : (isInputStream ? "#60A5FA" : theme.accent)
                                                    }
                                                }
                                                handle: Rectangle {
                                                    x: tabSlider.leftPadding + tabSlider.visualPosition * (tabSlider.availableWidth - width)
                                                    y: tabSlider.topPadding + tabSlider.availableHeight / 2 - height / 2
                                                    width: 11; height: 11; radius: 6; color: "#FFFFFF"
                                                }
                                            }
                                            Text {
                                                text: Math.round(tabSlider.value)
                                                color: theme.textMuted
                                                font.pixelSize: 10; font.family: theme.uiFont
                                                Layout.preferredWidth: 24
                                                horizontalAlignment: Text.AlignRight
                                            }
                                            // Per-Tab Mute Button
                                            Item {
                                                width: 20; height: 20
                                                HoverHandler { cursorShape: Qt.PointingHandCursor }
                                                TapHandler { onTapped: audioTab.toggleStreamMute(appGroupDelegate.delegateAppName, tabIdx) }
                                                Text {
                                                    anchors.centerIn: parent
                                                    text: modelData.muted ? "\uf6a9" : "\uf028"
                                                    color: modelData.muted ? "#F87171" : theme.textMuted
                                                    font.pixelSize: 10; font.family: theme.iconFont
                                                }
                                            }
                                            // Per-Tab Individual Device Routing Dropdown
                                            Rectangle {
                                                width: 96; height: 22; radius: 6
                                                color: "#22222A"; border.color: "#32323E"; border.width: 1
                                                HoverHandler { cursorShape: Qt.PointingHandCursor }
                                                TapHandler { onTapped: subDevPopup.visible ? subDevPopup.close() : subDevPopup.open() }
                                                RowLayout {
                                                    anchors.fill: parent; anchors.leftMargin: 6; anchors.rightMargin: 6; spacing: 3
                                                    Text {
                                                        Layout.fillWidth: true
                                                        text: audioTab.shortDevName(modelData.deviceDesc)
                                                        color: theme.textMuted
                                                        font.pixelSize: 9; font.family: theme.uiFont; elide: Text.ElideRight
                                                    }
                                                    Text { text: "\uf078"; color: theme.textMuted; font.pixelSize: 8; font.family: theme.iconFont }
                                                }
                                                Popup {
                                                    id: subDevPopup
                                                    y: parent.height + 4
                                                    x: -120
                                                    width: 220
                                                    padding: 5
                                                    focus: false
                                                    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent
                                                    background: Rectangle { color: "#14141A"; radius: 10; border.color: theme.accent; border.width: 1 }
                                                    contentItem: Column {
                                                        spacing: 3
                                                        Repeater {
                                                            model: isInputStream ? audioTab.sourcesList : audioTab.sinksList
                                                            Rectangle {
                                                                width: 210; height: 26; radius: 6
                                                                color: sdHov.hovered ? theme.chipActiveBg : "transparent"
                                                                HoverHandler { id: sdHov; cursorShape: Qt.PointingHandCursor }
                                                                TapHandler {
                                                                    onTapped: {
                                                                        audioTab.moveStreamDevice(appGroupDelegate.delegateAppName, tabIdx, modelData.name, modelData.desc);
                                                                        subDevPopup.close();
                                                                    }
                                                                }
                                                                Text {
                                                                    anchors.fill: parent; anchors.leftMargin: 8; anchors.rightMargin: 8
                                                                    verticalAlignment: Text.AlignVCenter
                                                                    text: modelData.desc
                                                                    color: theme.text; font.pixelSize: 10; font.family: theme.uiFont; elide: Text.ElideRight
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
                        }
                    }
                }
            }
        }
    }
}
