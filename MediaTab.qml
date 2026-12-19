import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.Mpris
import Quickshell.Io

Item {
    id: mediaTab

    width: parent.width
    height: parent.height

    property real pendingVol: -1
    property real displayPos: 0

    property string lastFetchedKey: ""
    property string lyricsStatus: "No synced lyrics"
    property bool hasSyncedTimestamps: false
    property int activeLyricIdx: -1

    readonly property var currentPlayer: shell.activeMediaPlayer

    readonly property bool isPlaying: currentPlayer !== null && currentPlayer.isPlaying
    readonly property real trackLen: (currentPlayer && currentPlayer.length > 0) ? currentPlayer.length : 0
    readonly property string trackTitle: currentPlayer ? (currentPlayer.trackTitle || "") : ""
    readonly property string trackArtist: currentPlayer ? (currentPlayer.trackArtist || "") : ""

    ListModel { id: lyricsModel }

    function formatSec(sec) {
        if (isNaN(sec) || sec < 0) sec = 0;
        var s = Math.floor(sec);
        var m = Math.floor(s / 60);
        var rem = s % 60;
        return (m < 10 ? "0" : "") + m + ":" + (rem < 10 ? "0" : "") + rem;
    }

    function exec(cmd, args) {
        var p = Qt.createQmlObject('import Quickshell.Io; Process {}', mediaTab);
        p.command = [cmd].concat(args);
        p.startDetached();
    }

    function parseLrc(lrcText) {
        lyricsModel.clear();
        hasSyncedTimestamps = false;
        activeLyricIdx = -1;

        if (!lrcText || lrcText.trim() === "") return;

        var lines = lrcText.split(/\r?\n/);
        var parsed = [];
        var regex = /^\[(\d{1,2}):(\d{2})(?:\.(\d{1,3}))?\]\s*(.*)$/;

        for (var i = 0; i < lines.length; i++) {
            var m = lines[i].match(regex);
            if (m) {
                var mins = parseInt(m[1], 10);
                var secs = parseInt(m[2], 10);
                var msStr = m[3] || "0";
                var frac = parseInt(msStr, 10) / Math.pow(10, msStr.length);
                var totalSec = mins * 60 + secs + frac;
                var lyricLine = m[4].trim();
                parsed.push({ time: totalSec, lineText: lyricLine === "" ? "•••" : lyricLine });
            }
        }

        if (parsed.length > 0) {
            parsed.sort(function(a, b) { return a.time - b.time; });
            for (var j = 0; j < parsed.length; j++) {
                lyricsModel.append(parsed[j]);
            }
            hasSyncedTimestamps = true;
            updateActiveLyric(displayPos);
        }
    }

    function updateActiveLyric(pos) {
        if (!hasSyncedTimestamps || lyricsModel.count === 0) return;
        var found = -1;
        var target = pos + 0.35;
        for (var i = 0; i < lyricsModel.count; i++) {
            if (lyricsModel.get(i).time <= target) {
                found = i;
            } else {
                break;
            }
        }
        if (found !== activeLyricIdx) {
            activeLyricIdx = found;
            if (found >= 0 && lyricsList) {
                lyricsList.positionViewAtIndex(found, ListView.Center);
            }
        }
    }

    function triggerLyricsFetch() {
        var t = trackTitle.trim();
        var a = trackArtist.trim();
        if (t === "") {
            lyricsModel.clear();
            hasSyncedTimestamps = false;
            lastFetchedKey = "";
            lyricsStatus = "No synced lyrics";
            return;
        }
        var key = a + "||" + t;
        if (key === lastFetchedKey) return;

        lastFetchedKey = key;
        lyricsModel.clear();
        hasSyncedTimestamps = false;
        activeLyricIdx = -1;
        lyricsStatus = "Searching lyrics...";

        lyricsFetchProc.running = false;
        lyricsFetchProc.command = [
            "curl", "-sG", "--max-time", "6",
            "https://lrclib.net",
            "--data-urlencode", "track_name=" + t,
            "--data-urlencode", "artist_name=" + a
        ];
        lyricsFetchProc.running = true;
    }

    onTrackTitleChanged: triggerLyricsFetch()
    onTrackArtistChanged: triggerLyricsFetch()

    Process {
        id: lyricsFetchProc
        running: false
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    var res = JSON.parse(text);
                    if (res.syncedLyrics && res.syncedLyrics.trim() !== "") {
                        mediaTab.parseLrc(res.syncedLyrics);
                    } else if (res.plainLyrics && res.plainLyrics.trim() !== "") {
                        lyricsModel.clear();
                        var rawLines = res.plainLyrics.split(/\r?\n/);
                        for (var i = 0; i < rawLines.length; i++) {
                            var ln = rawLines[i].trim();
                            if (ln !== "") lyricsModel.append({ time: -1, lineText: ln });
                        }
                        mediaTab.hasSyncedTimestamps = false;
                    } else {
                        mediaTab.lyricsStatus = "No synced lyrics";
                    }
                } catch (e) {
                    mediaTab.lyricsStatus = "No synced lyrics";
                }
            }
        }
    }

    Timer {
        id: posTicker
        interval: 400
        repeat: true
        running: mediaTab.isPlaying && !posSlider.pressed && mediaTab.visible
        onTriggered: {
            if (mediaTab.currentPlayer) {
                mediaTab.displayPos = mediaTab.currentPlayer.position;
                mediaTab.updateActiveLyric(mediaTab.displayPos);
            }
        }
    }

    Connections {
        target: mediaTab.currentPlayer
        function onPositionChanged() {
            if (!posSlider.pressed && mediaTab.currentPlayer) {
                mediaTab.displayPos = mediaTab.currentPlayer.position;
                mediaTab.updateActiveLyric(mediaTab.displayPos);
            }
        }
    }

    Component.onCompleted: {
        if (currentPlayer) displayPos = currentPlayer.position;
        triggerLyricsFetch();
        getVolProc.running = true;
    }

    Process {
        id: getVolProc
        running: false
        command: ["sh", "-c", "wpctl get-volume @DEFAULT_AUDIO_SINK@ | awk '{print int($2*100)}'"]
        stdout: StdioCollector {
            onStreamFinished: {
                var v = parseInt(text.trim(), 10);
                if (!isNaN(v)) volSlider.value = v;
            }
        }
    }

    Timer {
        id: volApplyTimer
        interval: 40
        repeat: false
        onTriggered: {
            if (mediaTab.pendingVol >= 0) {
                exec("wpctl", ["set-volume", "@DEFAULT_AUDIO_SINK@", Math.round(mediaTab.pendingVol) + "%"]);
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

        // Cover Art + Main Controls Card
        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: 160
            spacing: 14

            // Cover Art
            Rectangle {
                Layout.preferredWidth: 160
                Layout.fillHeight: true
                Layout.alignment: Qt.AlignVCenter
                radius: 14
                color: "#131317"
                border.color: "#222228"
                border.width: 1
                clip: true

                Image {
                    id: coverArt
                    anchors.fill: parent
                    source: mediaTab.currentPlayer ? (mediaTab.currentPlayer.trackArtUrl || "") : ""
                    asynchronous: true
                    cache: false
                    fillMode: Image.PreserveAspectCrop
                    visible: source.toString() !== "" && status !== Image.Error
                    sourceSize: Qt.size(160, 160)
                }

                Text {
                    visible: !coverArt.visible
                    anchors.centerIn: parent
                    text: "\uf001"
                    color: theme.accent
                    font.pixelSize: 36
                    font.family: theme.iconFont
                }
            }

            // Track Info + Controls
            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 6

                Item { Layout.fillHeight: true }

                Text {
                    Layout.fillWidth: true
                    text: mediaTab.trackTitle !== "" ? mediaTab.trackTitle : "Nothing Playing"
                    color: theme.text
                    font.pixelSize: 18
                    font.bold: true
                    font.family: theme.uiFont
                    elide: Text.ElideRight
                    maximumLineCount: 1
                }

                Text {
                    Layout.fillWidth: true
                    text: mediaTab.trackArtist !== "" ? mediaTab.trackArtist : "Start playing music or video"
                    color: theme.textMuted
                    font.pixelSize: 13
                    font.family: theme.uiFont
                    elide: Text.ElideRight
                    maximumLineCount: 1
                }

                Row {
                    spacing: 8
                    Text {
                        text: mediaTab.currentPlayer ? (mediaTab.currentPlayer.identity || "Media Player") : "Media Player"
                        color: theme.textDim
                        font.pixelSize: 11
                        font.family: theme.uiFont
                        anchors.verticalCenter: parent.verticalCenter
                    }

                    Row {
                        visible: mediaTab.isPlaying
                        spacing: 2
                        anchors.verticalCenter: parent.verticalCenter
                        Repeater {
                            model: 6
                            Rectangle {
                                anchors.verticalCenter: parent.verticalCenter
                                width: 2
                                height: 4
                                radius: 1
                                color: theme.accent
                                SequentialAnimation on height {
                                    loops: Animation.Infinite
                                    running: mediaTab.isPlaying
                                    NumberAnimation { from: 3; to: index % 2 === 0 ? 11 : 7; duration: 220 + index * 40 }
                                    NumberAnimation { from: index % 2 === 0 ? 11 : 7; to: 3; duration: 220 + index * 40 }
                                }
                            }
                        }
                    }
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.topMargin: 6
                    spacing: 2

                    Slider {
                        id: posSlider
                        Layout.fillWidth: true
                        implicitHeight: 16
                        from: 0
                        to: Math.max(1, mediaTab.trackLen)
                        value: Math.min(mediaTab.displayPos, to)
                        enabled: mediaTab.currentPlayer !== null && mediaTab.currentPlayer.canSeek
                        onMoved: {
                            mediaTab.displayPos = value;
                            mediaTab.updateActiveLyric(value);
                        }
                        onPressedChanged: {
                            if (!pressed && mediaTab.currentPlayer && mediaTab.currentPlayer.canSeek) {
                                mediaTab.currentPlayer.position = value;
                            }
                        }
                        background: Rectangle {
                            x: posSlider.leftPadding
                            y: posSlider.topPadding + posSlider.availableHeight / 2 - height / 2
                            width: posSlider.availableWidth
                            height: 4
                            radius: 2
                            color: "#242429"
                            Rectangle {
                                width: posSlider.visualPosition * parent.width
                                height: parent.height
                                radius: 2
                                color: theme.accent
                            }
                        }
                        handle: Rectangle {
                            x: posSlider.leftPadding + posSlider.visualPosition * (posSlider.availableWidth - width)
                            y: posSlider.topPadding + posSlider.availableHeight / 2 - height / 2
                            width: 12
                            height: 12
                            radius: 6
                            color: "#FFFFFF"
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        Text {
                            text: mediaTab.formatSec(mediaTab.displayPos)
                            color: theme.textDim
                            font.pixelSize: 10
                            font.family: theme.uiFont
                        }
                        Item { Layout.fillWidth: true }
                        Text {
                            text: mediaTab.trackLen > 0 ? ("-" + mediaTab.formatSec(Math.max(0, mediaTab.trackLen - mediaTab.displayPos))) : "--:--"
                            color: theme.textDim
                            font.pixelSize: 10
                            font.family: theme.uiFont
                        }
                    }
                }

                Row {
                    Layout.alignment: Qt.AlignHCenter
                    Layout.topMargin: 2
                    spacing: 18

                    Rectangle {
                        readonly property bool active: mediaTab.currentPlayer ? mediaTab.currentPlayer.shuffle : false
                        width: 28; height: 28; radius: 14
                        anchors.verticalCenter: parent.verticalCenter
                        color: active ? theme.accent : "transparent"
                        Text {
                            anchors.centerIn: parent
                            text: "\uf074"
                            color: parent.active ? "#050505" : theme.textMuted
                            font.pixelSize: 11
                            font.family: theme.iconFont
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: if (mediaTab.currentPlayer) mediaTab.currentPlayer.shuffle = !mediaTab.currentPlayer.shuffle
                        }
                    }

                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        text: "\uf048"
                        color: mediaTab.currentPlayer ? theme.text : theme.textDim
                        font.pixelSize: 16
                        font.family: theme.iconFont
                        MouseArea {
                            anchors.fill: parent; anchors.margins: -6
                            cursorShape: Qt.PointingHandCursor
                            onClicked: if (mediaTab.currentPlayer) mediaTab.currentPlayer.previous()
                        }
                    }

                    Rectangle {
                        width: 36; height: 36; radius: 18
                        anchors.verticalCenter: parent.verticalCenter
                        color: "#131317"
                        border.color: "#222228"
                        border.width: 1
                        Text {
                            anchors.centerIn: parent
                            text: mediaTab.isPlaying ? "\uf04c" : "\uf04b"
                            color: theme.text
                            font.pixelSize: 14
                            font.family: theme.iconFont
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: if (mediaTab.currentPlayer) mediaTab.currentPlayer.togglePlaying()
                        }
                    }

                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        text: "\uf051"
                        color: mediaTab.currentPlayer ? theme.text : theme.textDim
                        font.pixelSize: 16
                        font.family: theme.iconFont
                        MouseArea {
                            anchors.fill: parent; anchors.margins: -6
                            cursorShape: Qt.PointingHandCursor
                            onClicked: if (mediaTab.currentPlayer) mediaTab.currentPlayer.next()
                        }
                    }

                    Rectangle {
                        readonly property bool active: mediaTab.currentPlayer && mediaTab.currentPlayer.loopStatus !== 0
                        width: 28; height: 28; radius: 14
                        anchors.verticalCenter: parent.verticalCenter
                        color: active ? theme.accent : "transparent"
                        Text {
                            anchors.centerIn: parent
                            text: "\uf01e"
                            color: parent.active ? "#050505" : theme.textMuted
                            font.pixelSize: 11
                            font.family: theme.iconFont
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                if (!mediaTab.currentPlayer) return;
                                mediaTab.currentPlayer.loopStatus =
                                    mediaTab.currentPlayer.loopStatus === MprisLoopStatus.None
                                    ? MprisLoopStatus.Playlist : MprisLoopStatus.None;
                            }
                        }
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    Layout.topMargin: 4
                    spacing: 10

                    Text {
                        text: "\uf028"
                        color: theme.textMuted
                        font.pixelSize: 12
                        font.family: theme.iconFont
                    }

                    Slider {
                        id: volSlider
                        Layout.fillWidth: true
                        implicitHeight: 16
                        from: 0; to: 100; value: 50
                        onMoved: {
                            mediaTab.pendingVol = value;
                            volApplyTimer.restart();
                        }
                        onPressedChanged: {
                            if (!pressed && mediaTab.pendingVol >= 0) {
                                volApplyTimer.stop();
                                exec("wpctl", ["set-volume", "@DEFAULT_AUDIO_SINK@", Math.round(value) + "%"]);
                            }
                        }
                        background: Rectangle {
                            x: volSlider.leftPadding
                            y: volSlider.topPadding + volSlider.availableHeight / 2 - height / 2
                            width: volSlider.availableWidth
                            height: 4
                            radius: 2
                            color: "#242429"
                            Rectangle {
                                width: volSlider.visualPosition * parent.width
                                height: parent.height
                                radius: 2
                                color: theme.accent
                            }
                        }
                        handle: Rectangle {
                            x: volSlider.leftPadding + volSlider.visualPosition * (volSlider.availableWidth - width)
                            y: volSlider.topPadding + volSlider.availableHeight / 2 - height / 2
                            width: 12
                            height: 12
                            radius: 6
                            color: "#FFFFFF"
                        }
                    }

                }

                Item { Layout.fillHeight: true }
            }
        }

        // Lyrics Card
        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            radius: 14
            color: "#131317"
            border.color: "#222228"
            border.width: 1
            clip: true

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 14
                spacing: 8

                RowLayout {
                    Layout.fillWidth: true
                    Row {
                        spacing: 6
                        Text { text: "\uf025"; color: theme.accent; font.pixelSize: 12; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                        Text { text: "LYRICS"; color: theme.textMuted; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont; anchors.verticalCenter: parent.verticalCenter }
                    }
                    Item { Layout.fillWidth: true }
                    Text {
                        text: mediaTab.lyricsStatus
                        color: theme.textDim
                        font.pixelSize: 10
                        font.family: theme.uiFont
                    }
                }

                ListView {
                    id: lyricsList
                    visible: lyricsModel.count > 0
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 8
                    clip: true
                    highlightMoveDuration: 260
                    model: lyricsModel
                    delegate: Item {
                        width: lyricsList.width
                        height: lyricLabel.implicitHeight + 4
                        readonly property bool isCurrent: mediaTab.hasSyncedTimestamps && index === mediaTab.activeLyricIdx

                        Text {
                            id: lyricLabel
                            width: parent.width
                            text: model.lineText
                            color: isCurrent ? "#FFFFFF" : (mediaTab.hasSyncedTimestamps ? "#6E6E76" : "#B0B0B8")
                            font.pixelSize: isCurrent ? 13 : 12
                            font.bold: isCurrent
                            font.family: theme.uiFont
                            wrapMode: Text.WordWrap
                            horizontalAlignment: Text.AlignHCenter
                            Behavior on color { ColorAnimation { duration: 180 } }
                        }

                        MouseArea {
                            anchors.fill: parent
                            enabled: mediaTab.hasSyncedTimestamps && model.time >= 0 && mediaTab.currentPlayer !== null && mediaTab.currentPlayer.canSeek
                            cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                            onClicked: {
                                mediaTab.currentPlayer.position = model.time;
                                mediaTab.displayPos = model.time;
                                mediaTab.updateActiveLyric(model.time);
                            }
                        }
                    }
                }
            }
        }
    }
}