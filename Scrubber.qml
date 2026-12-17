import QtQuick

Item {
    id: scrubber

    property real position: 0
    signal seeked(real v)

    width: parent.width
    height: 24

    Rectangle {
        id: track
        width: parent.width
        height: 4
        anchors.verticalCenter: parent.verticalCenter
        color: theme.sliderTrack
        radius: 2
        layer.enabled: true
    }

    Rectangle {
        id: fill
        width: isFinite(scrubber.position) && scrubber.position >= 0 ? Math.max(0, Math.min(track.width, scrubber.position * track.width)) : 0
        height: track.height
        anchors.verticalCenter: parent.verticalCenter
        color: theme.accent
        radius: 2
        layer.enabled: true
    }

    Rectangle {
        id: handle
        width: 14
        height: 14
        radius: 7
        color: theme.sliderHandle
        x: fill.width - handle.width / 2
        anchors.verticalCenter: parent.verticalCenter
        layer.enabled: true
    }

            MouseArea {
                id: drag
                anchors.fill: parent
                drag.target: handle
                drag.axis: Drag.XAxis
                drag.minimumX: -handle.width / 2
                drag.maximumX: track.width - handle.width / 2
                onPressed: ( ) => {}
                onPositionChanged: ( ) => {
                    if (drag.active) {
                        var v = Math.max(0, Math.min(1, (handle.x + handle.width / 2) / Math.max(track.width, 1)));
                        scrubber.position = v;
                        scrubber.seeked(v);
                    }
                }
            }
}
