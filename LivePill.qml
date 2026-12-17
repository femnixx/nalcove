import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.Mpris
import Quickshell.Services.Pipewire
import Quickshell.Io

Item {
    id: livePill

    property bool hover: false
    property int activeWorkspace: 1

    signal expand()
    signal collapse()
    signal dragOver()

    width: parent.width
    height: parent.height
    clip: true

    SystemClock {
        id: clock
        enabled: true
        precision: SystemClock.Minutes
    }

    readonly property var currentPlayer: {
        var list = Mpris.players.values;
        if (!list || list.length === 0) return null;
        for (var i = 0; i < list.length; i++) {
            if (list[i].isPlaying) return list[i];
        }
        return list[0];
    }
    readonly property bool hasMedia: currentPlayer !== null && (currentPlayer.isPlaying || (currentPlayer.trackTitle && currentPlayer.trackTitle !== ""))

    Process {
        id: niriProc
        running: true
        command: ["niri", "msg", "-j", "event-stream"]
        stdout: SplitParser {
            splitMarker: "\n"
            onRead: (data) => {
                try {
                    var ev = JSON.parse(data);
                    if (ev.WorkspacesChanged) {
                        var list = ev.WorkspacesChanged.workspaces;
                        for (var i = 0; i < list.length; i++) {
                            if (list[i].is_active) livePill.activeWorkspace = list[i].idx;
                        }
                    }
                } catch (e) {}
            }
        }
    }

    // Silent state: workspace badge + clock + date
    RowLayout {
        visible: !livePill.hasMedia
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 18
        anchors.topMargin: 4
        anchors.bottomMargin: 4
        spacing: 10

        Rectangle {
            Layout.preferredWidth: 22
            Layout.preferredHeight: 20
            Layout.alignment: Qt.AlignVCenter
            radius: 10
            color: "#1A1A1E"
            border.color: theme.rimLight

            Text {
                text: livePill.activeWorkspace
                anchors.centerIn: parent
                color: theme.accent
                font.pixelSize: 11
                font.bold: true
                font.family: theme.uiFont
            }
        }

        Text {
            Layout.alignment: Qt.AlignVCenter
            text: Qt.formatTime(clock.date, "HH:mm")
            color: theme.text
            font.pixelSize: 13
            font.bold: true
            font.family: theme.uiFont
        }

        Item { Layout.fillWidth: true }

        Text {
            Layout.alignment: Qt.AlignVCenter
            text: Qt.formatDate(clock.date, "ddd d")
            color: theme.textMuted
            font.pixelSize: 11
            font.family: theme.uiFont
        }
    }

    // Active Media state: Generous padding + Thumbnail + One-Direction Seamless Marquee + Center Visualizer
    RowLayout {
        visible: livePill.hasMedia
        anchors.fill: parent
        anchors.leftMargin: 14
        anchors.rightMargin: 16
        anchors.topMargin: 5
        anchors.bottomMargin: 5
        spacing: 11

        // Rounded album art thumbnail (22x22 leaves clean top/bottom breathing room)
        Rectangle {
            Layout.preferredWidth: 22
            Layout.preferredHeight: 22
            Layout.alignment: Qt.AlignVCenter
            radius: 6
            color: "#1A1A1E"
            border.color: theme.rimLight
            clip: true

            Image {
                id: albumArt
                anchors.fill: parent
                source: livePill.currentPlayer ? (livePill.currentPlayer.trackArtUrl || "") : ""
                asynchronous: true
                cache: false
                fillMode: Image.PreserveAspectCrop
                visible: source.toString() !== "" && status !== Image.Error
            }

            Text {
                visible: !albumArt.visible
                anchors.centerIn: parent
                text: "\uf001"
                color: theme.accent
                font.pixelSize: 10
                font.family: theme.iconFont
            }
        }

        // One-Direction Continuous Marquee with spaced duplicate instances
        Item {
            id: marqueeBox
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true

            readonly property string rawTitle: livePill.currentPlayer ? (livePill.currentPlayer.trackTitle || "Playing") : ""
            readonly property string spacedUnit: rawTitle + "      •      "
            readonly property bool needsScroll: measureText.implicitWidth > marqueeBox.width

            Text {
                id: measureText
                visible: false
                text: marqueeBox.rawTitle
                font.pixelSize: 12
                font.bold: true
                font.family: theme.uiFont
            }

            Row {
                id: marqueeTrack
                anchors.verticalCenter: parent.verticalCenter
                x: 0

                Text {
                    id: copyOne
                    text: marqueeBox.needsScroll ? marqueeBox.spacedUnit : marqueeBox.rawTitle
                    color: theme.text
                    font.pixelSize: 12
                    font.bold: true
                    font.family: theme.uiFont
                }

                Text {
                    visible: marqueeBox.needsScroll
                    text: marqueeBox.spacedUnit
                    color: theme.text
                    font.pixelSize: 12
                    font.bold: true
                    font.family: theme.uiFont
                }

                NumberAnimation on x {
                    id: oneWayMarquee
                    loops: Animation.Infinite
                    running: marqueeBox.needsScroll && livePill.hasMedia && livePill.visible
                    from: 0
                    to: -copyOne.implicitWidth
                    duration: Math.round(Math.max(3000, copyOne.implicitWidth * 32))
                    easing.type: Easing.Linear
                }
            }
        }

        // Bidirectional Visualizer Bars (symmetrical from center)
        Item {
            Layout.preferredWidth: 22
            Layout.preferredHeight: 20
            Layout.alignment: Qt.AlignVCenter

            Row {
                anchors.centerIn: parent
                spacing: 2.5

                Repeater {
                    model: 5
                    Rectangle {
                        anchors.verticalCenter: parent.verticalCenter
                        width: 2.5
                        height: 4
                        radius: 1.25
                        color: theme.accent

                        SequentialAnimation on height {
                            loops: Animation.Infinite
                            running: livePill.currentPlayer !== null && livePill.currentPlayer.isPlaying && livePill.visible
                            NumberAnimation {
                                from: 4
                                to: index === 2 ? 18 : (index === 1 || index === 3 ? 14 : 10)
                                duration: 180 + (index % 3) * 55
                                easing.type: Easing.InOutQuad
                            }
                            NumberAnimation {
                                from: index === 2 ? 18 : (index === 1 || index === 3 ? 14 : 10)
                                to: 4
                                duration: 180 + (index % 3) * 55
                                easing.type: Easing.InOutQuad
                            }
                        }
                    }
                }
            }
        }
    }

    WheelHandler {
        acceptedDevices: WheelHandler.Mouse
        onWheel: (event) => {
            var delta = event.angleDelta.y > 0 ? "4%+" : "4%-";
            var p = Qt.createQmlObject('import Quickshell.Io; Process {}', livePill);
            p.command = ["wpctl", "set-volume", "@DEFAULT_AUDIO_SINK@", delta];
            p.startDetached();
            event.accepted = true;
        }
    }

        DropArea {
            anchors.fill: parent
            onEntered: livePill.dragOver()
            onDropped: (event) => {
                console.debug("[notch-shelf] LivePill DropArea onDropped");
                var mimeData = event.mimeData;
                var urls = mimeData ? mimeData.urls : undefined;
                if (urls && urls.length > 0) {
                    shell.addShelfUrls(urls);
                    shell.openShelf();
                }
                event.accepted = true;
            }
        }
}
