import QtQuick
import QtQuick.Layouts
import Quickshell.Io

Item {
    id: shelfTab

    width: parent.width
    height: parent.height

    function baseName(p) { return p ? p.split("/").pop() : ""; }
    function parentDir(p) {
        if (!p) return "/";
        var parts = p.split("/");
        parts.pop();
        return parts.join("/") || "/";
    }
    function isImage(p) {
        if (!p) return false;
        var ext = p.split(".").pop().toLowerCase();
        return ext === "png" || ext === "jpg" || ext === "jpeg" || ext === "webp" || ext === "gif";
    }

    function exec(cmd, args) {
        var p = Qt.createQmlObject('import Quickshell.Io; Process {}', shelfTab);
        p.command = [cmd].concat(args);
        p.startDetached();
    }

    // Allows dropping files directly onto the open Shelf tab too!
    DropArea {
        anchors.fill: parent
        onDropped: (drop) => {
            shell.handleDropEvent(drop);
            drop.accepted = true;
        }
    }

    // ---- Empty drop-zone card ----
    Rectangle {
        id: emptyCard
        anchors.fill: parent
        anchors.margins: 16
        visible: shell.shelfPaths.length === 0
        color: theme.cardBg
        radius: 18
        border.color: theme.cardBorder
        border.width: 1

        Column {
            anchors.centerIn: parent
            spacing: 8
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: "\uf07c"
                color: theme.accent
                font.pixelSize: 34
                font.family: theme.iconFont
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: "Drop files or folders here"
                color: theme.text
                font.pixelSize: 13
                font.bold: true
                font.family: theme.uiFont
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: "Holds lightweight references without duplicating files"
                color: theme.textMuted
                font.pixelSize: 11
                font.family: theme.uiFont
            }
        }
    }

    // ---- Populated state (ColumnLayout so ListView gets proper height!) ----
    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 14
        spacing: 10
        visible: shell.shelfPaths.length > 0

        // Header bar: item count + Add Files + Clear All
        RowLayout {
            Layout.fillWidth: true
            spacing: 10

            Text {
                text: shell.shelfPaths.length + " staged item" + (shell.shelfPaths.length === 1 ? "" : "s")
                color: theme.text
                font.pixelSize: 12
                font.bold: true
                font.family: theme.uiFont
            }

            Item { Layout.fillWidth: true }

            Rectangle {
                width: 96
                height: 28
                radius: 8
                color: theme.controlBg
                border.color: theme.rimLight
                Text { anchors.centerIn: parent; text: "Add Files..."; color: theme.text; font.pixelSize: 11; font.family: theme.uiFont }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: addFilesProc.running = true
                }
            }

            Rectangle {
                width: 82
                height: 28
                radius: 8
                color: theme.controlBg
                border.color: theme.rimLight
                Text { anchors.centerIn: parent; text: "Clear All"; color: theme.textMuted; font.pixelSize: 11; font.bold: true; font.family: theme.uiFont }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: shell.clearShelf()
                }
            }
        }

        // Horizontal scrollable row of draggable file cards
        ListView {
            id: fileList
            Layout.fillWidth: true
            Layout.fillHeight: true
            orientation: ListView.Horizontal
            spacing: 10
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: shell.shelfPaths

            WheelHandler {
                acceptedDevices: WheelHandler.Mouse | WheelHandler.TouchPad
                onWheel: (event) => {
                    var delta = event.angleDelta.y !== 0 ? event.angleDelta.y : event.angleDelta.x;
                    var maxScroll = Math.max(0, fileList.contentWidth - fileList.width);
                    fileList.contentX = Math.max(0, Math.min(maxScroll, fileList.contentX - delta * 0.7));
                    event.accepted = true;
                }
            }

            delegate: Item {
                width: 132
                height: fileList.height

                readonly property string itemPath: modelData.path || ""
                readonly property string itemUri: modelData.uri || ("file://" + itemPath)

                // Invisible drag proxy for OS-level Wayland drag-out
                Item {
                    id: dragProxy
                    width: 0
                    height: 0
                    Drag.active: cardMouse.drag.active
                    Drag.dragType: Drag.Automatic
                    Drag.supportedActions: Qt.CopyAction | Qt.MoveAction
                    Drag.mimeData: ({
                        "text/uri-list": itemUri + "\r\n",
                        "text/plain": itemPath
                    })
                }

                Rectangle {
                    id: fileCard
                    anchors.fill: parent
                    radius: 14
                    color: theme.cardInner
                    border.color: theme.cardBorder
                    border.width: 1

                    MouseArea {
                        id: cardMouse
                        anchors.fill: parent
                        drag.target: dragProxy
                        drag.threshold: 8
                        cursorShape: Qt.OpenHandCursor
                        onReleased: {
                            if (!cardMouse.drag.active) {
                                shelfTab.exec("xdg-open", [itemPath]);
                            }
                        }
                    }

                    // Thumbnail / Icon preview
                    Rectangle {
                        id: thumbBox
                        width: 82
                        height: 82
                        anchors.top: parent.top
                        anchors.topMargin: 12
                        anchors.horizontalCenter: parent.horizontalCenter
                        radius: 12
                        color: theme.controlBg
                        border.color: theme.rimLight
                        border.width: 1
                        clip: true

                        Image {
                            anchors.fill: parent
                            source: shelfTab.isImage(itemPath) ? itemUri : ""
                            asynchronous: true
                            sourceSize: Qt.size(128, 128)
                            fillMode: Image.PreserveAspectCrop
                            visible: shelfTab.isImage(itemPath)
                        }

                        Text {
                            visible: !shelfTab.isImage(itemPath)
                            anchors.centerIn: parent
                            text: "\uf016"
                            color: theme.accent
                            font.pixelSize: 28
                            font.family: theme.iconFont
                        }
                    }

                    Text {
                        id: filenameText
                        text: shelfTab.baseName(itemPath)
                        anchors.top: thumbBox.bottom
                        anchors.topMargin: 8
                        anchors.horizontalCenter: parent.horizontalCenter
                        width: parent.width - 16
                        horizontalAlignment: Text.AlignHCenter
                        color: theme.text
                        font.pixelSize: 11
                        font.bold: true
                        font.family: theme.uiFont
                        elide: Text.ElideMiddle
                        maximumLineCount: 1
                    }

                    Text {
                        text: shelfTab.parentDir(itemPath)
                        anchors.top: filenameText.bottom
                        anchors.topMargin: 2
                        anchors.horizontalCenter: parent.horizontalCenter
                        width: parent.width - 16
                        horizontalAlignment: Text.AlignHCenter
                        color: theme.textMuted
                        font.pixelSize: 10
                        font.family: theme.uiFont
                        elide: Text.ElideMiddle
                        maximumLineCount: 1
                    }

                    // Remove pointer button (top-right, sits above cardMouse)
                    Rectangle {
                        width: 20
                        height: 20
                        radius: 10
                        color: "#2E151B"
                        border.color: "#F87171"
                        border.width: 1
                        anchors.top: parent.top
                        anchors.right: parent.right
                        anchors.topMargin: 6
                        anchors.rightMargin: 6

                        Text {
                            anchors.centerIn: parent
                            text: "\uf00d"
                            color: "#F87171"
                            font.pixelSize: 10
                            font.family: theme.iconFont
                        }

                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: (mouse) => {
                                mouse.accepted = true;
                                shell.removeShelfItem(index);
                            }
                        }
                    }
                }
            }
        }
    }

    Process {
        id: addFilesProc
        running: false
        command: ["zenity", "--file-selection", "--multiple", "--separator=|"]
        stdout: StdioCollector {
            onStreamFinished: {
                var txt = text.trim();
                if (txt.length > 0) {
                    var parts = txt.split("|");
                    var uris = [];
                    for (var i = 0; i < parts.length; i++) {
                        var fp = parts[i].trim();
                        if (fp.length > 0) uris.push("file://" + fp);
                    }
                    shell.addRawUris(uris);
                }
            }
        }
    }
}
