import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import Quickshell

Item {
    id: outputDropdown

    property string buttonLabel: "Output"
    property var sinksModel: null
    signal sinkSelected(string sinkName)

    implicitWidth: 200
    implicitHeight: 28

    RowLayout {
        anchors.fill: parent
        spacing: 4

        Text {
            id: btnLabel
            text: buttonLabel
            color: theme.textMuted
            font.pixelSize: 10
            font.family: theme.uiFont
            width: 44
            elide: Text.ElideRight
        }

        Text {
            text: "\uf078"
            color: theme.textMuted
            font.pixelSize: 10
            font.family: theme.iconFont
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
                    model: outputDropdown.sinksModel
                    Rectangle {
                        width: 233
                        height: 28
                        radius: 8
                        color: "transparent"
                        Text {
                            anchors.fill: parent
                            anchors.leftMargin: 8
                            anchors.rightMargin: 8
                            verticalAlignment: Text.AlignVCenter
                            text: model.desc
                            color: theme.text
                            font.pixelSize: 11
                            font.family: theme.uiFont
                            elide: Text.ElideRight
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                outputDropdown.sinkSelected(model.sinkName);
                                sinkPopup.close();
                            }
                        }
                    }
                }
            }
        }

        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onClicked: sinkPopup.visible ? sinkPopup.close() : sinkPopup.open()
        }
    }
}
