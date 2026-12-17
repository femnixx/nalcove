import QtQuick
import QtQuick.Shapes
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io

Item {
    id: audioTab

    width: parent.width
    height: parent.height

    property string currentSinkId: ""
    property string currentSinkDesc: "Default Output"
    property bool globalMuted: false
    property bool micMuted: false
    property real pendingGlobalVol: -1
    property var expandedApps: ({})
    property var appStreamsMap: ({})

    readonly property bool dropdownOpen: sinkPopup.visible

    ListModel { id: sinksModel }
    ListModel { id: groupedAppsModel }

    Connections {
        target: shell
        function onNotchStateChanged() {
            if (shell.notchState !== 2) sinkPopup.close();
        }
        function onCurrentTabChanged() {
            if (shell.currentTab !== "Audio") sinkPopup.close();
        }
    }

    Component.onCompleted: refreshAll()
    onVisibleChanged: {
        if (visible) refreshAll();
        else sinkPopup.close();
    }

    function refreshAll() {
        scanSinksProc.running = false;
        scanSinksProc.running = true;
        scanStreamsProc.running = false;
        scanStreamsProc.running = true;
    }

    function toggleAppExpand(appName) {
        var next = Object.assign({}, expandedApps);
        if (next[appName]) delete next[appName];
        else next[appName] = true;
        expandedApps = next;
    }

    function setWholeAppVolume(groupIndex, appName, pct) {
        if (groupIndex < 0 || groupIndex >= groupedAppsModel.count) return;
        var rounded = Math.round(pct);

        var list = appStreamsMap[appName] || [];
        if (list.length === 0) {
            var grp = groupedAppsModel.get(groupIndex);
            var ids = grp.streamIds || [];
            var cmds = [];
            for (var i = 0; i < ids.length; i++) {
                cmds.push("pactl set-sink-input-volume " + ids[i] + " " + rounded + "%");
            }
            if (cmds.length > 0) {
                Quickshell.execDetached(["sh", "-c", cmds.join(" && ")]);
            }
            return;
        }
        var cmds = [];
        for (var i = 0; i < list.length; i++) {
            list[i].vol = rounded;
            cmds.push("pactl set-sink-input-volume " + list[i].streamId + " " + rounded + "%");
        }

        if (cmds.length > 0) {
            Quickshell.execDetached(["sh", "-c", cmds.join(" && ")]);
        }
    }

    function toggleWholeAppMute(groupIndex, appName) {
        if (groupIndex < 0 || groupIndex >= groupedAppsModel.count) return;
        var grp = groupedAppsModel.get(groupIndex);
        var nextMute = !grp.appMuted;
        groupedAppsModel.setProperty(groupIndex, "appMuted", nextMute);

        var list = appStreamsMap[appName] || [];
        var cmds = [];
        for (var i = 0; i < list.length; i++) {
            list[i].muted = nextMute;
            cmds.push("pactl set-sink-input-mute " + list[i].streamId + " " + (nextMute ? "1" : "0"));
        }
        var copy = Object.assign({}, appStreamsMap);
        copy[appName] = list.slice();
        appStreamsMap = copy;

        if (cmds.length > 0) {
            Quickshell.execDetached(["sh", "-c", cmds.join(" && ")]);
        }
    }

    function setSingleStreamVolume(groupIndex, appName, streamIndex, pct) {
        var list = appStreamsMap[appName] || [];
        if (streamIndex < 0 || streamIndex >= list.length) return;

        var rounded = Math.round(pct);
        list[streamIndex].vol = rounded;
        var sid = list[streamIndex].streamId;

        var sum = 0;
        for (var i = 0; i < list.length; i++) sum += list[i].vol;
        if (groupIndex >= 0 && groupIndex < groupedAppsModel.count) {
            groupedAppsModel.setProperty(groupIndex, "appVolume", Math.round(sum / list.length));
        }

        Quickshell.execDetached(["pactl", "set-sink-input-volume", String(sid), rounded + "%"]);
    }

    function toggleSingleStreamMute(appName, streamIndex) {
        var list = appStreamsMap[appName] || [];
        if (streamIndex < 0 || streamIndex >= list.length) return;

        var nextMute = !list[streamIndex].muted;
        list[streamIndex].muted = nextMute;
        var sid = list[streamIndex].streamId;

        var copy = Object.assign({}, appStreamsMap);
        copy[appName] = list.slice();
        appStreamsMap = copy;

        Quickshell.execDetached(["pactl", "set-sink-input-mute", String(sid), nextMute ? "1" : "0"]);
    }

    function switchGlobalOutput(sinkName, sinkDesc) {
        currentSinkId = sinkName;
        currentSinkDesc = sinkDesc;
        var script = "pactl set-default-sink '" + sinkName + "' && " +
                     "pactl list short sink-inputs | awk '{print $1}' | xargs -r -I{} pactl move-sink-input {} '" + sinkName + "'";
        Quickshell.execDetached(["sh", "-c", script]);
    }

    function moveStreamsToSink(appName, sinkName) {
        var list = appStreamsMap[appName] || [];
        var cmds = [];
        for (var i = 0; i < list.length; i++) {
            cmds.push("pactl move-sink-input " + list[i].streamId + " " + sinkName);
        }
        if (cmds.length > 0) {
            Quickshell.execDetached(["sh", "-c", cmds.join(" && ")]);
        }
    }

    function moveStreamToSink(streamId, sinkName) {
        Quickshell.execDetached(["pactl", "move-sink-input", String(streamId), sinkName]);
    }

    Timer {
        id: globalVolTimer
        interval: 40
        repeat: false
        onTriggered: {
            if (audioTab.pendingGlobalVol >= 0) {
                Quickshell.execDetached(["wpctl", "set-volume", "@DEFAULT_AUDIO_SINK@", Math.round(audioTab.pendingGlobalVol) + "%"]);
            }
        }
    }

    Process {
        id: scanSinksProc
        running: false
        command: ["sh", "-c", "printf 'SINKS\\n'; pactl -f json list sinks 2>/dev/null; printf '\\nDEFSINK\\n'; pactl get-default-sink; printf '\\nVOL\\n'; wpctl get-volume @DEFAULT_AUDIO_SINK@; printf '\\nMIC\\n'; wpctl get-volume @DEFAULT_AUDIO_SOURCE@"]
        stdout: StdioCollector {
            onStreamFinished: {
                var sections = text.split(/\n(?=SINKS|DEFSINK|VOL|MIC)/);
                var sinkJson = "", defSink = "", volLine = "", micLine = "";
                for (var s = 0; s < sections.length; s++) {
                    var sec = sections[s];
                    if (sec.startsWith("SINKS\n")) sinkJson = sec.substring(6).trim();
                    else if (sec.startsWith("DEFSINK\n")) defSink = sec.substring(8).trim();
                    else if (sec.startsWith("VOL\n")) volLine = sec.substring(4).trim();
                    else if (sec.startsWith("MIC\n")) micLine = sec.substring(4).trim();
                }

                audioTab.currentSinkId = defSink;
                sinksModel.clear();
                try {
                    var arr = JSON.parse(sinkJson);
                    for (var i = 0; i < arr.length; i++) {
                        var desc = arr[i].description || arr[i].properties["node.nick"] || arr[i].name;
                        sinksModel.append({ sinkName: arr[i].name, desc: desc });
                        if (arr[i].name === defSink) audioTab.currentSinkDesc = desc;
                    }
                } catch (e) {}

                var vm = volLine.match(/Volume:\s*([0-9.]+)/);
                if (vm) globalVolSlider.value = Math.round(parseFloat(vm[1]) * 100);
                audioTab.globalMuted = volLine.indexOf("[MUTED]") !== -1;
                audioTab.micMuted = micLine.indexOf("[MUTED]") !== -1;
            }
        }
    }

    Process {
        id: scanStreamsProc
        running: false
        command: ["pactl", "-f", "json", "list", "sink-inputs"]
        stdout: StdioCollector {
            onStreamFinished: {
                groupedAppsModel.clear();
                var nextStreamsMap = {};
                try {
                    var inputs = JSON.parse(text);
                    var groups = {};
                    var order = [];

                    for (var i = 0; i < inputs.length; i++) {
                        var inp = inputs[i];
                        var props = inp.properties || {};
                        var appName = props["application.name"] || props["application.process.binary"] || "Application";
                        var iconName = props["application.icon-name"] || props["application.process.binary"] || appName.toLowerCase();
                        var tabTitle = props["media.name"] || appName;

                        var pct = 100;
                        if (inp.volume) {
                            var keys = Object.keys(inp.volume);
                            if (keys.length > 0 && inp.volume[keys[0]].value_percent) {
                                pct = parseInt(inp.volume[keys[0]].value_percent.replace("%", ""), 10) || 0;
                            }
                        }

                        if (!groups[appName]) {
                            groups[appName] = {
                                appName: appName,
                                iconName: iconName,
                                items: [],
                                totalVol: 0,
                                allMuted: true
                            };
                            order.push(appName);
                        }

                        groups[appName].items.push({
                            streamId: inp.index,
                            tabTitle: tabTitle,
                            vol: pct,
                            muted: !!inp.mute
                        });
                        groups[appName].totalVol += pct;
                        if (!inp.mute) groups[appName].allMuted = false;
                    }

                    for (var g = 0; g < order.length; g++) {
                        var name = order[g];
                        var grp = groups[name];
                        var avgVol = Math.round(grp.totalVol / grp.items.length);
                        nextStreamsMap[name] = grp.items;
                        groupedAppsModel.append({
                            appName: name,
                            iconName: grp.iconName,
                            appVolume: avgVol,
                            appMuted: grp.allMuted,
                            streamCount: grp.items.length,
                            streamIds: grp.items.map(function(s) { return s.streamId; })
                        });
                    }
                } catch (e) {}
                audioTab.appStreamsMap = nextStreamsMap;
            }
        }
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
            Layout.preferredHeight: 38
            Layout.maximumHeight: 38
            spacing: 14

            Rectangle {
                id: sinkSelectorBtn
                Layout.preferredWidth: 270
                Layout.fillHeight: true
                radius: 11
                color: "#151519"
                border.color: sinkPopup.visible ? theme.accent : "#26262C"
                border.width: 1

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 12
                    anchors.rightMargin: 10
                    spacing: 8

                    Text {
                        Layout.fillWidth: true
                        text: audioTab.currentSinkDesc
                        color: theme.text
                        font.pixelSize: 12
                        font.bold: true
                        font.family: theme.uiFont
                        elide: Text.ElideRight
                    }

                    Text {
                        text: "\uf078"
                        color: theme.textMuted
                        font.pixelSize: 10
                        font.family: theme.iconFont
                    }
                }

                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: sinkPopup.visible ? sinkPopup.close() : sinkPopup.open()
                }

                Popup {
                    id: sinkPopup
                    y: parent.height + 6
                    width: 290
                    padding: 6
                    modal: false
                    focus: true
                    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent
                    background: Rectangle {
                        color: "#131318"
                        radius: 12
                        border.color: theme.accent
                        border.width: 1
                    }
                    contentItem: Column {
                        spacing: 4
                        Repeater {
                            model: sinksModel
                            Rectangle {
                                width: 278
                                height: 30
                                radius: 8
                                color: (audioTab.currentSinkId === model.sinkName) ? theme.chipActiveBg : "transparent"
                                Text {
                                    anchors.fill: parent
                                    anchors.leftMargin: 10
                                    anchors.rightMargin: 10
                                    verticalAlignment: Text.AlignVCenter
                                    text: model.desc
                                    color: (audioTab.currentSinkId === model.sinkName) ? theme.accent : theme.text
                                    font.pixelSize: 11
                                    font.family: theme.uiFont
                                    elide: Text.ElideRight
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: {
                                        audioTab.switchGlobalOutput(model.sinkName, model.desc);
                                        sinkPopup.close();
                                    }
                                }
                            }
                        }
                    }
                }
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 10

                Item {
                    width: 24
                    height: 24
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    TapHandler {
                        onTapped: {
                            audioTab.globalMuted = !audioTab.globalMuted;
                            Quickshell.execDetached(["wpctl", "set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"]);
                        }
                    }
                    Text {
                        anchors.centerIn: parent
                        text: audioTab.globalMuted ? "\uf026" : "\uf028"
                        color: audioTab.globalMuted ? "#F87171" : theme.text
                        font.pixelSize: 13
                        font.family: theme.iconFont
                    }
                }

                    Slider {
                        id: globalVolSlider
                        Layout.fillWidth: true
                        implicitHeight: 18
                        from: 0
                        to: 100
                        value: 50
                        onMoved: {
                        audioTab.pendingGlobalVol = value;
                        globalVolTimer.restart();
                    }
                    onPressedChanged: {
                        if (!pressed && audioTab.pendingGlobalVol >= 0) {
                            globalVolTimer.stop();
                            Quickshell.execDetached(["wpctl", "set-volume", "@DEFAULT_AUDIO_SINK@", Math.round(value) + "%"]);
                        }
                    }
                    background: Rectangle {
                        x: globalVolSlider.leftPadding
                        y: globalVolSlider.topPadding + globalVolSlider.availableHeight / 2 - height / 2
                        width: globalVolSlider.availableWidth
                        height: 5
                        radius: 3
                        color: "#242429"
                        Rectangle {
                            width: globalVolSlider.visualPosition * parent.width
                            height: parent.height
                            radius: 3
                            color: audioTab.globalMuted ? "#555560" : theme.accent
                        }
                    }
                    handle: Rectangle {
                        x: globalVolSlider.leftPadding + globalVolSlider.visualPosition * (globalVolSlider.availableWidth - width)
                        y: globalVolSlider.topPadding + globalVolSlider.availableHeight / 2 - height / 2
                        width: 14
                        height: 14
                        radius: 7
                        color: "#FFFFFF"
                    }
                }

                Text {
                    text: Math.round(globalVolSlider.value) + "%"
                    color: theme.textMuted
                    font.pixelSize: 11
                    font.bold: true
                    font.family: theme.uiFont
                    Layout.preferredWidth: 34
                    horizontalAlignment: Text.AlignRight
                }
            }

            Row {
                spacing: 10
                Layout.alignment: Qt.AlignVCenter

                Item {
                    width: 28
                    height: 28
                    HoverHandler { id: refHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: audioTab.refreshAll() }
                    Text {
                        anchors.centerIn: parent
                        text: "\uf021"
                        color: refHover.hovered ? theme.accent : theme.textMuted
                        font.pixelSize: 13
                        font.family: theme.iconFont
                    }
                }

                Item {
                    width: 28
                    height: 28
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    TapHandler {
                        onTapped: {
                            audioTab.micMuted = !audioTab.micMuted;
                            Quickshell.execDetached(["wpctl", "set-mute", "@DEFAULT_AUDIO_SOURCE@", "toggle"]);
                        }
                    }
                    Text {
                        anchors.centerIn: parent
                        text: audioTab.micMuted ? "\uf131" : "\uf130"
                        color: audioTab.micMuted ? "#F87171" : theme.text
                        font.pixelSize: 13
                        font.family: theme.iconFont
                    }
                }

                Item {
                    width: 28
                    height: 28
                    HoverHandler { id: cfgHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: Quickshell.execDetached(["pavucontrol"]) }
                    Text {
                        anchors.centerIn: parent
                        text: "\uf013"
                        color: cfgHover.hovered ? theme.accent : theme.textMuted
                        font.pixelSize: 13
                        font.family: theme.iconFont
                    }
                }
            }
        }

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
                text: "No applications currently playing audio"
                color: theme.textMuted
                font.pixelSize: 12
                font.family: theme.uiFont
            }
        }

        ListView {
            id: appsList
            visible: groupedAppsModel.count > 0
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 7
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
                border.color: isExpanded ? Qt.rgba(0.66, 0.50, 0.98, 0.4) : "#222228"
                border.width: 1
                clip: true

                readonly property int groupIdx: index
                readonly property string delegateAppName: model.appName
                readonly property var subStreams: audioTab.appStreamsMap[delegateAppName] || []
                readonly property bool isMultiInstance: subStreams.length > 1
                readonly property bool isExpanded: isMultiInstance && !!audioTab.expandedApps[delegateAppName]
                readonly property color barFill: "#1A1A20"
                readonly property real insetX: 28
                readonly property real flare: 18

                Column {
                    id: groupCol
                    width: parent.width
                    spacing: 0

                    // ---- 1. Top Parent Application Bar (#1A1A20) ----
                    Rectangle {
                        width: parent.width
                        height: 44
                        color: appGroupDelegate.barFill
                        topLeftRadius: 11
                        topRightRadius: 11
                        bottomLeftRadius: appGroupDelegate.isExpanded ? 0 : 11
                        bottomRightRadius: appGroupDelegate.isExpanded ? 0 : 11

                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 12
                            anchors.rightMargin: 12
                            spacing: 12

                            // App Icon Badge
                            Rectangle {
                                Layout.preferredWidth: 26
                                Layout.preferredHeight: 26
                                radius: 7
                                color: "#24242C"
                                clip: true

                                Image {
                                    id: realAppIcon
                                    anchors.fill: parent
                                    anchors.margins: 2
                                    source: Quickshell.iconPath(model.iconName, true)
                                    sourceSize: Qt.size(48, 48)
                                    fillMode: Image.PreserveAspectFit
                                    visible: source.toString() !== "" && status !== Image.Error
                                }

                                Text {
                                    visible: !realAppIcon.visible
                                    anchors.centerIn: parent
                                    text: "\uf001"
                                    color: theme.accent
                                    font.pixelSize: 12
                                    font.family: theme.iconFont
                                }
                            }

                            // App Name + Instance Count Pill
                            Row {
                                Layout.preferredWidth: 165
                                spacing: 6

                                Text {
                                    text: delegateAppName
                                    color: theme.text
                                    font.pixelSize: 12
                                    font.bold: true
                                    font.family: theme.uiFont
                                    elide: Text.ElideRight
                                    width: isMultiInstance ? 126 : 160
                                    anchors.verticalCenter: parent.verticalCenter
                                }

                                Rectangle {
                                    visible: isMultiInstance
                                    width: 24
                                    height: 18
                                    radius: 9
                                    color: theme.chipActiveBg
                                    anchors.verticalCenter: parent.verticalCenter

                                    Text {
                                        anchors.centerIn: parent
                                        text: subStreams.length
                                        color: theme.accent
                                        font.pixelSize: 10
                                        font.bold: true
                                        font.family: theme.uiFont
                                    }
                                }
                            }

                            // Whole-App Master Volume Slider
                            Slider {
                                id: appMasterSlider
                                Layout.fillWidth: true
                                implicitHeight: 18
                                from: 0; to: 100
                                value: model.appVolume
                                onMoved: {
                                    audioTab.setWholeAppVolume(appGroupDelegate.groupIdx, appGroupDelegate.delegateAppName, value);
                                }
                                background: Rectangle {
                                    x: appMasterSlider.leftPadding
                                    y: appMasterSlider.topPadding + appMasterSlider.availableHeight / 2 - height / 2
                                    width: appMasterSlider.availableWidth
                                    height: 5
                                    radius: 3
                                    color: "#282830"
                                    Rectangle {
                                        width: appMasterSlider.visualPosition * parent.width
                                        height: parent.height
                                        radius: 3
                                        color: model.appMuted ? "#555560" : theme.accent
                                    }
                                }
                                handle: Rectangle {
                                    x: appMasterSlider.leftPadding + appMasterSlider.visualPosition * (appMasterSlider.availableWidth - width)
                                    y: appMasterSlider.topPadding + appMasterSlider.availableHeight / 2 - height / 2
                                    width: 13; height: 13; radius: 7
                                    color: "#FFFFFF"
                                }
                            }

                            Text {
                                text: Math.round(appMasterSlider.value)
                                color: theme.text
                                font.pixelSize: 11
                                font.bold: true
                                font.family: theme.uiFont
                                Layout.preferredWidth: 28
                                horizontalAlignment: Text.AlignRight
                            }

                            OutputDropdown {
                                buttonLabel: "App"
                                sinksModel: sinksModel
                                Layout.preferredWidth: 150
                                onSinkSelected: audioTab.moveStreamsToSink(appGroupDelegate.delegateAppName, sinkName)
                            }

                            // Whole-App Mute Toggle
                            Item {
                                width: 24; height: 24
                                HoverHandler { cursorShape: Qt.PointingHandCursor }
                                TapHandler { onTapped: audioTab.toggleWholeAppMute(appGroupDelegate.groupIdx, appGroupDelegate.delegateAppName) }
                                Text {
                                    anchors.centerIn: parent
                                    text: model.appMuted ? "\uf026" : "\uf028"
                                    color: model.appMuted ? "#F87171" : theme.text
                                    font.pixelSize: 12
                                    font.family: theme.iconFont
                                }
                            }

                            // Dropdown Chevron
                            Item {
                                visible: isMultiInstance
                                width: 24; height: 24
                                HoverHandler { id: chevHover; cursorShape: Qt.PointingHandCursor }
                                TapHandler { onTapped: audioTab.toggleAppExpand(appGroupDelegate.delegateAppName) }

                                Text {
                                    anchors.centerIn: parent
                                    text: isExpanded ? "\uf077" : "\uf078"
                                    color: chevHover.hovered || isExpanded ? theme.accent : theme.textMuted
                                    font.pixelSize: 11
                                    font.family: theme.iconFont
                                }
                            }
                        }
                    }

                    // ---- 2. Inner Hanging Notch with Bold Inverted Quarter-Circle Vampire Corners ----
                    Item {
                        visible: appGroupDelegate.isExpanded
                        width: parent.width
                        height: innerNotchBox.implicitHeight + 10

                        // Left Inverted Border-Radius Fillet (18x18 Quarter-Circle)
                        Shape {
                            width: appGroupDelegate.flare
                            height: appGroupDelegate.flare
                            anchors.top: innerNotchBox.top
                            anchors.right: innerNotchBox.left
                            anchors.rightMargin: -1

                            ShapePath {
                                fillColor: appGroupDelegate.barFill
                                strokeWidth: 0
                                startX: 0; startY: 0
                                PathLine { x: appGroupDelegate.flare; y: 0 }
                                PathLine { x: appGroupDelegate.flare; y: appGroupDelegate.flare }
                                PathArc {
                                    x: 0; y: 0
                                    radiusX: appGroupDelegate.flare
                                    radiusY: appGroupDelegate.flare
                                    direction: PathArc.Counterclockwise
                                }
                            }
                        }

                        // Right Inverted Border-Radius Fillet (18x18 Quarter-Circle)
                        Shape {
                            width: appGroupDelegate.flare
                            height: appGroupDelegate.flare
                            anchors.top: innerNotchBox.top
                            anchors.left: innerNotchBox.right
                            anchors.leftMargin: -1

                            ShapePath {
                                fillColor: appGroupDelegate.barFill
                                strokeWidth: 0
                                startX: 0; startY: 0
                                PathLine { x: appGroupDelegate.flare; y: 0 }
                                PathArc {
                                    x: 0; y: appGroupDelegate.flare
                                    radiusX: appGroupDelegate.flare
                                    radiusY: appGroupDelegate.flare
                                    direction: PathArc.Counterclockwise
                                }
                                PathLine { x: 0; y: 0 }
                            }
                        }

                        // Inner Hanging Notch Body
                        Rectangle {
                            id: innerNotchBox
                            x: appGroupDelegate.insetX
                            width: parent.width - appGroupDelegate.insetX * 2
                            implicitHeight: tabsCol.implicitHeight + 12
                            color: appGroupDelegate.barFill
                            topLeftRadius: 0
                            topRightRadius: 0
                            bottomLeftRadius: 14
                            bottomRightRadius: 14

                            Column {
                                id: tabsCol
                                anchors.top: parent.top
                                anchors.left: parent.left
                                anchors.right: parent.right
                                anchors.topMargin: 4
                                anchors.leftMargin: 12
                                anchors.rightMargin: 12
                                spacing: 3

                                Repeater {
                                    model: appGroupDelegate.subStreams

                                    Item {
                                        width: parent.width
                                        height: 32
                                        readonly property int tabIdx: index

                                        RowLayout {
                                            anchors.fill: parent
                                            spacing: 10

                                            Text {
                                                text: "\uf149"
                                                color: theme.accent
                                                font.pixelSize: 10
                                                font.family: theme.iconFont
                                            }

                                            Text {
                                                Layout.preferredWidth: 155
                                                text: modelData.tabTitle
                                                color: theme.textMuted
                                                font.pixelSize: 11
                                                font.family: theme.uiFont
                                                elide: Text.ElideRight
                                                maximumLineCount: 1
                                            }

                                                Slider {
                                                    id: tabSlider
                                                    Layout.fillWidth: true
                                                    implicitHeight: 16
                                                    from: 0; to: 100
                                                    value: modelData.vol
                                                    onMoved: {
                                                    audioTab.setSingleStreamVolume(appGroupDelegate.groupIdx, appGroupDelegate.delegateAppName, tabIdx, value);
                                                }
                                                background: Rectangle {
                                                    x: tabSlider.leftPadding
                                                    y: tabSlider.topPadding + tabSlider.availableHeight / 2 - height / 2
                                                    width: tabSlider.availableWidth
                                                    height: 4
                                                    radius: 2
                                                    color: "#282830"
                                                    Rectangle {
                                                        width: tabSlider.visualPosition * parent.width
                                                        height: parent.height
                                                        radius: 2
                                                        color: modelData.muted ? "#555560" : theme.accent
                                                    }
                                                }
                                                handle: Rectangle {
                                                    x: tabSlider.leftPadding + tabSlider.visualPosition * (tabSlider.availableWidth - width)
                                                    y: tabSlider.topPadding + tabSlider.availableHeight / 2 - height / 2
                                                    width: 11; height: 11; radius: 6
                                                    color: "#FFFFFF"
                                                }
                                            }

                                            Text {
                                                text: Math.round(tabSlider.value)
                                                color: theme.textMuted
                                                font.pixelSize: 10
                                                font.family: theme.uiFont
                                                Layout.preferredWidth: 26
                                                horizontalAlignment: Text.AlignRight
                                            }

                                            OutputDropdown {
                                                buttonLabel: "Tab"
                                                sinksModel: sinksModel
                                                Layout.preferredWidth: 140
                                                onSinkSelected: audioTab.moveStreamToSink(modelData.streamId, sinkName)
                                            }

                                            Item {
                                                width: 22; height: 22
                                                HoverHandler { cursorShape: Qt.PointingHandCursor }
                                                TapHandler { onTapped: audioTab.toggleSingleStreamMute(appGroupDelegate.delegateAppName, tabIdx) }
                                                Text {
                                                    anchors.centerIn: parent
                                                    text: modelData.muted ? "\uf026" : "\uf028"
                                                    color: modelData.muted ? "#F87171" : theme.textMuted
                                                    font.pixelSize: 11
                                                    font.family: theme.iconFont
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
