import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io

Item {
    id: notesTab

    width: parent.width
    height: parent.height

    property var notesData: []
    ListModel { id: notesModel }

    Component.onCompleted: {
        Quickshell.execDetached(["sh", "-c", "mkdir -p \"$(dirname '" + theme.notesPath + "')\" && touch '" + theme.notesPath + "'"]);
        noteInput.forceActiveFocus();
    }

    onVisibleChanged: {
        if (visible) noteInput.forceActiveFocus();
    }

    function syncModel() {
        notesModel.clear();
        for (var i = 0; i < notesData.length; i++) {
            notesModel.append({
                noteId: notesData[i].id || String(i),
                noteText: notesData[i].text || "",
                done: !!notesData[i].done
            });
        }
    }

    function saveNotes() {
        notesFile.setText(JSON.stringify(notesData));
    }

    function addNote(rawText) {
        var trimmed = rawText.trim();
        if (trimmed === "") return;
        notesData.unshift({ id: String(Date.now()), text: trimmed, done: false });
        saveNotes();
        syncModel();
    }

    function deleteNote(idx) {
        if (idx < 0 || idx >= notesData.length) return;
        notesData.splice(idx, 1);
        saveNotes();
        syncModel();
    }

    function toggleNoteDone(idx) {
        if (idx < 0 || idx >= notesData.length) return;
        notesData[idx].done = !notesData[idx].done;
        saveNotes();
        notesModel.setProperty(idx, "done", notesData[idx].done);
    }

    function copyNote(txt) {
        var escaped = txt.replace(/'/g, "'\\''");
        Quickshell.execDetached(["sh", "-c", "printf '%s' '" + escaped + "' | wl-copy"]);
    }

    FileView {
        id: notesFile
        path: theme.notesPath
        blockWrites: false
        onLoaded: {
            var raw = text().trim();
            if (raw === "") {
                notesTab.notesData = [];
            } else {
                try {
                    var parsed = JSON.parse(raw);
                    notesTab.notesData = Array.isArray(parsed) ? parsed : [];
                } catch (e) {
                    var lines = raw.split(/\r?\n/);
                    var migrated = [];
                    for (var i = 0; i < lines.length; i++) {
                        if (lines[i].trim() !== "") {
                            migrated.push({ id: String(Date.now() + i), text: lines[i].trim(), done: false });
                        }
                    }
                    notesTab.notesData = migrated;
                }
            }
            notesTab.syncModel();
        }
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 8
        anchors.bottomMargin: 14
        spacing: 10

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 40
            Layout.maximumHeight: 40
            radius: 11
            color: "#151519"
            border.color: noteInput.activeFocus ? theme.accent : "#26262C"
            border.width: 1

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 14
                anchors.rightMargin: 12
                spacing: 8

                TextInput {
                    id: noteInput
                    Layout.fillWidth: true
                    color: theme.text
                    font.pixelSize: 12
                    font.family: theme.uiFont
                    selectionColor: theme.accent
                    selectedTextColor: "#050505"
                    clip: true

                    Keys.onReturnPressed: {
                        notesTab.addNote(noteInput.text);
                        noteInput.text = "";
                    }
                    Keys.onEnterPressed: {
                        notesTab.addNote(noteInput.text);
                        noteInput.text = "";
                    }

                    Text {
                        visible: noteInput.text === ""
                        text: "Jot something down and press Enter..."
                        color: theme.textDim
                        font.pixelSize: 12
                        font.family: theme.uiFont
                        anchors.verticalCenter: parent.verticalCenter
                    }
                }

                Text {
                    visible: noteInput.text !== ""
                    text: "\uf00d"
                    color: theme.textMuted
                    font.pixelSize: 11
                    font.family: theme.iconFont
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: noteInput.text = "" }
                }
            }
        }

        Rectangle {
            visible: notesModel.count === 0
            Layout.fillWidth: true
            Layout.fillHeight: true
            radius: 14
            color: theme.cardBg
            border.color: theme.cardBorder
            border.width: 1

            Text {
                anchors.centerIn: parent
                text: "No notes yet — type above and press Enter"
                color: theme.textMuted
                font.pixelSize: 12
                font.family: theme.uiFont
            }
        }

        ListView {
            id: notesList
            visible: notesModel.count > 0
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 7
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: notesModel

            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }

            delegate: Rectangle {
                width: notesList.width
                height: 44
                radius: 11
                color: rowHover.hovered ? "#1B1B22" : "#131317"
                border.color: "#2C2C33"
                border.width: 1

                HoverHandler { id: rowHover }

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 14
                    anchors.rightMargin: 12
                    spacing: 12

                    Text {
                        Layout.fillWidth: true
                        text: model.noteText
                        color: model.done ? theme.textDim : theme.text
                        font.pixelSize: 12
                        font.strikeout: model.done
                        font.family: theme.uiFont
                        elide: Text.ElideRight
                        maximumLineCount: 1
                    }

                    Row {
                        spacing: 12
                        Layout.alignment: Qt.AlignVCenter

                        Item {
                            width: 24; height: 24
                            anchors.verticalCenter: parent.verticalCenter
                            HoverHandler { id: copyHover; cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: notesTab.copyNote(model.noteText) }
                            Text {
                                anchors.centerIn: parent
                                text: "\uf0c5"
                                color: copyHover.hovered ? theme.accent : theme.textMuted
                                font.pixelSize: 13
                                font.family: theme.iconFont
                            }
                        }

                        Item {
                            width: 24; height: 24
                            anchors.verticalCenter: parent.verticalCenter
                            HoverHandler { id: delHover; cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: notesTab.deleteNote(index) }
                            Text {
                                anchors.centerIn: parent
                                text: "\uf1f8"
                                color: delHover.hovered ? "#F87171" : theme.textMuted
                                font.pixelSize: 13
                                font.family: theme.iconFont
                            }
                        }

                        Rectangle {
                            width: 38
                            height: 20
                            radius: 10
                            anchors.verticalCenter: parent.verticalCenter
                            color: model.done ? theme.accent : "#32323A"

                            Behavior on color { ColorAnimation { duration: 150 } }

                            Rectangle {
                                width: 16
                                height: 16
                                radius: 8
                                y: 2
                                x: model.done ? 20 : 2
                                color: "#FFFFFF"

                                Behavior on x { NumberAnimation { duration: 150; easing.type: Easing.OutCubic } }
                            }

                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: notesTab.toggleNoteDone(index) }
                        }
                    }
                }
            }
        }
    }
}
