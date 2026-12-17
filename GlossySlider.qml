import QtQuick
import QtQuick.Layouts

Item {
    id: slider

    property real value: 0
    property real max: 1

    Layout.fillWidth: true
    implicitWidth: 120
    height: 22

    Rectangle {
        id: track
        width: parent.width
        height: 4
        y: 9
        color: theme.sliderTrack
        radius: 2
        layer.enabled: true
    }

    Rectangle {
        id: fill
        width: Math.max(0, Math.min(track.width, (slider.value / Math.max(slider.max, 1)) * track.width))
        height: track.height
        y: track.y
        color: theme.accent
        radius: 2
        layer.enabled: true
    }

    Rectangle {
        id: handle
        width: 15
        height: 15
        radius: 7.5
        color: theme.sliderHandle
        x: fill.width - handle.width / 2
        y: track.y - 5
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
                        var v = Math.max(0, Math.min(1, (handle.x + handle.width / 2) / Math.max(track.width, 1))) * slider.max;
                        slider.value = v;
                    }
                }
            }
}
