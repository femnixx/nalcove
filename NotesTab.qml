import QtQuick
import QtQuick.Controls
import Quickshell.Io

Item {
    id: notesTab

    width: parent.width
    height: parent.height

    NotchShape {
        id: notesShape
        anchors.fill: parent
        radius: theme.radiusExpanded
    }

    FileView {
        id: notesFile
        path: theme.notesPath
        blockWrites: false
    }

    Component.onCompleted: {
        notesEdit.text = notesFile.text();
    }

    Rectangle {
        id: notesCard
        anchors.fill: parent
        anchors.margins: 14
        color: theme.cardBg
        radius: 18
        border.color: theme.cardBorder
        border.width: 1

        TextArea {
            id: notesEdit
            anchors.fill: parent
            anchors.margins: 16
            text: ""
            color: theme.text
            placeholderText: "Start typing your quick notes..."
            placeholderTextColor: "#6E6E75"
            font.pixelSize: 13
            font.family: theme.uiFont
            selectionColor: theme.accent
            selectedTextColor: theme.obsidian
            wrapMode: TextEdit.Wrap
            background: Rectangle { color: "transparent" }
            activeFocusOnPress: true
            onPressed: forceActiveFocus()
            onTextChanged: notesSave.restart()
        }

        // Subtle "Saved" indicator (bottom-right)
        Text {
            id: savedHint
            anchors.bottom: parent.bottom
            anchors.right: parent.right
            anchors.bottomMargin: 10
            anchors.rightMargin: 10
            text: "Saved"
            color: theme.textDim
            font.pixelSize: 10
            font.family: theme.uiFont
            opacity: notesSave.running ? 1 : 0
        }
    }

    // Debounced auto-save
    Timer {
        id: notesSave
        interval: 800
        repeat: false
        onTriggered: notesFile.setText(notesEdit.text)
    }
}
