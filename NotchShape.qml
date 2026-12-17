import QtQuick
import QtQuick.Shapes

Item {
    id: notchShape

    property real radius: 18
    property real flare: 12

    readonly property color fillColor: "#050505"

    Rectangle {
        id: body
        anchors.fill: parent
        topLeftRadius: 0
        topRightRadius: 0
        bottomLeftRadius: notchShape.radius
        bottomRightRadius: notchShape.radius
        color: notchShape.fillColor
        border.color: theme.rimLight
        border.width: 1

        Rectangle {
            anchors.top: parent.top
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.leftMargin: 1
            anchors.rightMargin: 1
            height: 2
            color: notchShape.fillColor
        }
    }

    Shape {
        width: notchShape.flare
        height: notchShape.flare
        anchors.top: parent.top
        anchors.right: parent.left
        anchors.rightMargin: -1

        ShapePath {
            fillColor: notchShape.fillColor
            strokeWidth: 0
            startX: 0; startY: 0
            PathLine { x: notchShape.flare; y: 0 }
            PathLine { x: notchShape.flare; y: notchShape.flare }
            PathCubic {
                x: 0; y: 0
                control1X: notchShape.flare
                control1Y: notchShape.flare * 0.35
                control2X: notchShape.flare * 0.65
                control2Y: 0
            }
        }
    }

    Shape {
        width: notchShape.flare
        height: notchShape.flare
        anchors.top: parent.top
        anchors.left: parent.right
        anchors.leftMargin: -1

        ShapePath {
            fillColor: notchShape.fillColor
            strokeWidth: 0
            startX: 0; startY: 0
            PathLine { x: notchShape.flare; y: 0 }
            PathCubic {
                x: 0; y: notchShape.flare
                control1X: notchShape.flare * 0.35
                control1Y: 0
                control2X: 0
                control2Y: notchShape.flare * 0.35
            }
            PathLine { x: 0; y: 0 }
        }
    }
}
