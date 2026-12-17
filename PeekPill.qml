import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.Mpris

Item {
    id: peekPill

    property int activeWorkspace: 1
    property string peekMode: "Nook"
    property bool peekLocked: false
    property int focusedIndex: 0

    readonly property var currentPlayer: {
        var list = Mpris.players.values;
        if (!list || list.length === 0) return null;
        for (var i = 0; i < list.length; i++) {
            if (list[i].isPlaying) return list[i];
        }
        return list[0];
    }
    readonly property bool hasMedia: currentPlayer !== null && (currentPlayer.isPlaying || (currentPlayer.trackTitle && currentPlayer.trackTitle !== ""))

    width: parent.width
    height: parent.height
    clip: true

    SystemClock {
        id: clock
        enabled: true
        precision: SystemClock.Minutes
    }

    readonly property var weekDays: {
        var now = clock.date;
        var days = [];
        var names = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];
        for (var offset = -2; offset <= 2; offset++) {
            var d = new Date(now.getFullYear(), now.getMonth(), now.getDate() + offset);
            var num = d.getDate();
            days.push({
                dayName: names[d.getDay()],
                dayNum: (num < 10 ? "0" : "") + num,
                isToday: offset === 0
            });
        }
        return days;
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 18
        anchors.rightMargin: 18
        anchors.topMargin: 10
        anchors.bottomMargin: 14
        spacing: 10

        // ---- Top Bar: Nook / Tray Pills + Expand Action Button ----
        RowLayout {
            Layout.fillWidth: true
            height: 26
            spacing: 6

            Repeater {
                model: [
                    { label: "Nook", icon: "\uf015" },
                    { label: "Tray", icon: "\uf07c" }
                ]
                Rectangle {
                    readonly property bool active: peekPill.peekMode === modelData.label
                    width: pillRow.implicitWidth + 16
                    height: 24
                    radius: 12
                    color: active ? "#1E1E22" : "transparent"

                    Row {
                        id: pillRow
                        anchors.centerIn: parent
                        spacing: 5
                        Text {
                            text: modelData.icon
                            color: active ? "#FFFFFF" : "#7A7A82"
                            font.pixelSize: 10
                            font.family: theme.iconFont
                            anchors.verticalCenter: parent.verticalCenter
                        }
                        Text {
                            text: modelData.label
                            color: active ? "#FFFFFF" : "#7A7A82"
                            font.pixelSize: 11
                            font.bold: active
                            font.family: theme.uiFont
                            anchors.verticalCenter: parent.verticalCenter
                        }
                    }

                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            peekPill.peekMode = modelData.label;
                        }
                    }
                }
            }

            Item { Layout.fillWidth: true }

            // Lock button: keeps peek open until toggled off
            Rectangle {
                width: 22
                height: 22
                radius: 11
                color: peekPill.peekLocked ? theme.accent : "#1E1E22"
                border.color: peekPill.peekLocked ? theme.accent : theme.rimLight
                border.width: 1

                Text {
                    anchors.centerIn: parent
                    text: "\uf023"
                    color: peekPill.peekLocked ? "#050505" : "#D0D0D6"
                    font.pixelSize: 9
                    font.family: theme.iconFont
                }

                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: {
                        peekPill.peekLocked = !peekPill.peekLocked;
                    }
                }
            }

            Rectangle {
                width: 22
                height: 22
                radius: 11
                color: "#1E1E22"
                border.color: theme.rimLight
                border.width: 1

                Text {
                    anchors.centerIn: parent
                    text: "\uf065"
                    color: "#D0D0D6"
                    font.pixelSize: 9
                    font.family: theme.iconFont
                }

                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: shell.open()
                }
            }
        }

        // ---- Main Content: Nook Mode (2-Column Media + Week Calendar) ----
        RowLayout {
            visible: peekPill.peekMode === "Nook"
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 18

            // LEFT COLUMN: Album Art with Bottom-Right App Badge + 3-Line Track Info + Controls
            RowLayout {
                Layout.preferredWidth: 235
                Layout.fillHeight: true
                spacing: 12

                Item {
                    Layout.preferredWidth: 82
                    Layout.preferredHeight: 82
                    Layout.alignment: Qt.AlignVCenter

                    Rectangle {
                        anchors.fill: parent
                        radius: 13
                        color: "#151519"
                        border.color: theme.rimLight
                        border.width: 1
                        clip: true

                        Image {
                            id: peekArt
                            anchors.fill: parent
                            source: peekPill.currentPlayer ? (peekPill.currentPlayer.trackArtUrl || "") : ""
                            asynchronous: true
                            cache: false
                            fillMode: Image.PreserveAspectCrop
                            visible: source.toString() !== "" && status !== Image.Error
                        }

                        Text {
                            visible: !peekArt.visible
                            anchors.centerIn: parent
                            text: "\uf001"
                            color: theme.accent
                            font.pixelSize: 24
                            font.family: theme.iconFont
                        }
                    }

                    Rectangle {
                        width: 22
                        height: 22
                        radius: 6
                        color: theme.accent
                        anchors.right: parent.right
                        anchors.bottom: parent.bottom
                        anchors.rightMargin: -4
                        anchors.bottomMargin: -4
                        border.color: "#050505"
                        border.width: 2

                        Text {
                            anchors.centerIn: parent
                            text: "\uf001"
                            color: "#050505"
                            font.pixelSize: 10
                            font.family: theme.iconFont
                        }
                    }
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.alignment: Qt.AlignVCenter
                    spacing: 2

                    Text {
                        Layout.fillWidth: true
                        text: peekPill.hasMedia
                              ? (peekPill.currentPlayer.trackTitle || "Nothing Playing")
                              : "Nothing Playing"
                        color: "#FFFFFF"
                        font.pixelSize: 13
                        font.bold: true
                        font.family: theme.uiFont
                        wrapMode: Text.WordWrap
                        maximumLineCount: 2
                        elide: Text.ElideRight
                    }

                    Text {
                        Layout.fillWidth: true
                        text: peekPill.hasMedia
                              ? (peekPill.currentPlayer.trackArtist || "Unknown Artist")
                              : "WS " + peekPill.activeWorkspace + " · Ready"
                        color: "#A0A0A8"
                        font.pixelSize: 11
                        font.family: theme.uiFont
                        maximumLineCount: 1
                        elide: Text.ElideRight
                    }

                    Text {
                        Layout.fillWidth: true
                        visible: peekPill.hasMedia
                        text: (peekPill.currentPlayer && peekPill.currentPlayer.trackAlbum) ? peekPill.currentPlayer.trackAlbum : ""
                        color: "#6E6E76"
                        font.pixelSize: 10
                        font.family: theme.uiFont
                        maximumLineCount: 1
                        elide: Text.ElideRight
                    }

                    Row {
                        Layout.topMargin: 6
                        spacing: 14

                        Text {
                            text: "\uf048"
                            color: peekPill.hasMedia ? "#E5E5EA" : "#4A4A52"
                            font.pixelSize: 12
                            font.family: theme.iconFont
                            MouseArea {
                                anchors.fill: parent
                                anchors.margins: -4
                                cursorShape: Qt.PointingHandCursor
                                onClicked: {
                                    if (peekPill.currentPlayer) peekPill.currentPlayer.previous();
                                }
                            }
                        }

                        Text {
                            text: (peekPill.currentPlayer && peekPill.currentPlayer.isPlaying) ? "\uf04c" : "\uf04b"
                            color: peekPill.hasMedia ? "#FFFFFF" : "#4A4A52"
                            font.pixelSize: 13
                            font.family: theme.iconFont
                            MouseArea {
                                anchors.fill: parent
                                anchors.margins: -4
                                cursorShape: Qt.PointingHandCursor
                                onClicked: {
                                    if (peekPill.currentPlayer) peekPill.currentPlayer.togglePlaying();
                                }
                            }
                        }

                        Text {
                            text: "\uf051"
                            color: peekPill.hasMedia ? "#E5E5EA" : "#4A4A52"
                            font.pixelSize: 12
                            font.family: theme.iconFont
                            MouseArea {
                                anchors.fill: parent
                                anchors.margins: -4
                                cursorShape: Qt.PointingHandCursor
                                onClicked: {
                                    if (peekPill.currentPlayer) peekPill.currentPlayer.next();
                                }
                            }
                        }
                    }
                }
            }

            // RIGHT COLUMN: Bold Month + 5-Day Horizontal Calendar Strip + Schedule Status
            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 12
                Item { Layout.fillHeight: true }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10

                    Text {
                        Layout.alignment: Qt.AlignBottom
                        Layout.bottomMargin: 3
                        text: Qt.formatDate(clock.date, "MMM")
                        color: "#FFFFFF"
                        font.pixelSize: 20
                        font.bold: true
                        font.family: theme.uiFont
                    }

                    Row {
                        Layout.fillWidth: true
                        spacing: 4

                        Repeater {
                            model: peekPill.weekDays
                            Column {
                                width: 32
                                spacing: 3

                                Text {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    text: modelData.isToday ? modelData.dayName : " "
                                    color: "#8E8E96"
                                    font.pixelSize: 9
                                    font.bold: true
                                    font.family: theme.uiFont
                                }

                                Rectangle {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    width: 28
                                    height: 24
                                    radius: 8
                                    color: modelData.isToday ? theme.accent : "transparent"

                                    Text {
                                        anchors.centerIn: parent
                                        text: modelData.dayNum
                                        color: modelData.isToday ? "#050505" : "#6E6E76"
                                        font.pixelSize: 13
                                        font.bold: modelData.isToday
                                        font.family: theme.uiFont
                                    }
                                }
                            }
                        }
                    }
                }

                Row {
                    Layout.alignment: Qt.AlignHCenter
                    spacing: 6

                    Text {
                        text: "\uf073"
                        color: "#6E6E76"
                        font.pixelSize: 11
                        font.family: theme.iconFont
                        anchors.verticalCenter: parent.verticalCenter
                    }

                    Text {
                        text: "Nothing for today"
                        color: "#7A7A82"
                        font.pixelSize: 12
                        font.family: theme.uiFont
                        anchors.verticalCenter: parent.verticalCenter
                    }
                }

                Item { Layout.fillHeight: true }
            }
        }

        // ---- Tray Mode: Compact Non-Overflowing Shelf Inside Hover Peek ----
        Rectangle {
            id: trayContainer
            visible: peekPill.peekMode === "Tray"
            Layout.fillWidth: true
            Layout.fillHeight: true
            radius: 14
            color: "#0E0E11"
            border.color: theme.rimLight
            border.width: 1
            clip: true
            focus: true
            Keys.onPressed: (event) => {
                if (event.key === Qt.Key_Left) {
                    event.accepted = true;
                    peekPill.focusedIndex = Math.max(0, peekPill.focusedIndex - 1);
                } else if (event.key === Qt.Key_Right) {
                    event.accepted = true;
                    peekPill.focusedIndex = Math.min(Math.max(0, shell.shelfPaths.length - 1), peekPill.focusedIndex + 1);
                } else if (event.key === Qt.Key_Delete || event.key === Qt.Key_Backspace) {
                    event.accepted = true;
                    if (peekPill.focusedIndex >= 0 && peekPill.focusedIndex < shell.shelfPaths.length) {
                        shell.removeShelfItem(peekPill.focusedIndex);
                        peekPill.focusedIndex = Math.min(peekPill.focusedIndex, Math.max(0, shell.shelfPaths.length - 1));
                    }
                }
            }
            Connections {
                target: shell
                function onShelfPathsChanged() {
                    if (shell.shelfPaths.length === 0) {
                        peekPill.focusedIndex = 0;
                    } else if (peekPill.focusedIndex >= shell.shelfPaths.length) {
                        peekPill.focusedIndex = shell.shelfPaths.length - 1;
                    }
                }
            }

            DropArea {
                anchors.fill: parent
                onDropped: (event) => {
                    console.debug("[notch-tray] trayContainer DropArea onDropped");
                    shell.handleDropEvent(event);
                    event.accepted = true;
                }
            }

            // Empty Tray Prompt
            Row {
                visible: shell.shelfPaths.length === 0
                anchors.centerIn: parent
                spacing: 8
                Text { text: "\uf07c"; color: theme.accent; font.pixelSize: 14; font.family: theme.iconFont }
                Text {
                    text: "Drop files here to stage in Tray"
                    color: theme.textMuted
                    font.pixelSize: 12
                    font.family: theme.uiFont
                }
            }

            // Compact Horizontal Cards Fitted Strictly Inside Tray Height
            ListView {
                id: trayList
                visible: shell.shelfPaths.length > 0
                anchors.fill: parent
                anchors.margins: 8
                orientation: ListView.Horizontal
                spacing: 8
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                model: shell.shelfPaths.slice(0, 5)

                WheelHandler {
                    acceptedDevices: WheelHandler.Mouse | WheelHandler.TouchPad
                    onWheel: (event) => {
                        var delta = event.angleDelta.y !== 0 ? event.angleDelta.y : event.angleDelta.x;
                        var maxScroll = Math.max(0, trayList.contentWidth - trayList.width);
                        trayList.contentX = Math.max(0, Math.min(maxScroll, trayList.contentX - delta * 0.6));
                        event.accepted = true;
                    }
                }

                delegate: Item {
                    width: 92
                    height: trayList.height

                    readonly property string itemPath: modelData.path || ""
                    readonly property string itemUri: modelData.uri || ("file://" + itemPath)
                    readonly property string fileName: itemPath ? itemPath.split("/").pop() : ""
                    readonly property bool isImg: {
                        var ext = fileName.split(".").pop().toLowerCase();
                        return ext === "png" || ext === "jpg" || ext === "jpeg" || ext === "webp" || ext === "gif";
                    }

                    // Invisible Wayland drag-out proxy
                    Item {
                        id: peekDragProxy
                        width: 0
                        height: 0
                        Drag.active: peekCardMouse.drag.active
                        Drag.dragType: Drag.Automatic
                        Drag.supportedActions: Qt.CopyAction | Qt.MoveAction
                        Drag.mimeData: ({
                            "text/uri-list": itemUri + "\r\n",
                            "text/plain": itemPath
                        })
                    }

                    Rectangle {
                        anchors.fill: parent
                        radius: 11
                        color: peekCardMouse.containsMouse ? "#241F31" : "#16161B"
                        border.color: peekCardMouse.containsMouse ? theme.accent : theme.cardBorder
                        border.width: 1

                        MouseArea {
                            id: peekCardMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            drag.target: peekDragProxy
                            drag.threshold: 6
                            cursorShape: Qt.OpenHandCursor
                            onReleased: (mouse) => {
                                if (!peekCardMouse.drag.active) {
                                    var p = Qt.createQmlObject('import Quickshell.Io; Process {}', peekPill);
                                    p.command = ["xdg-open", itemPath];
                                    p.startDetached();
                                }
                                mouse.accepted = true;
                            }
                        }

                        // Compact 42x42 Thumbnail / File Icon
                        Rectangle {
                            id: miniThumb
                            width: 42
                            height: 42
                            radius: 9
                            anchors.top: parent.top
                            anchors.topMargin: 7
                            anchors.horizontalCenter: parent.horizontalCenter
                            color: "#101014"
                            border.color: theme.rimLight
                            border.width: 1
                            clip: true

                            Image {
                                anchors.fill: parent
                                source: isImg ? itemUri : ""
                                asynchronous: true
                                sourceSize: Qt.size(64, 64)
                                fillMode: Image.PreserveAspectCrop
                                visible: isImg
                            }

                            Text {
                                visible: !isImg
                                anchors.centerIn: parent
                                text: "\uf016"
                                color: theme.accent
                                font.pixelSize: 18
                                font.family: theme.iconFont
                            }
                        }

                        // Single-Line Elided Filename
                        Text {
                            anchors.top: miniThumb.bottom
                            anchors.topMargin: 5
                            anchors.left: parent.left
                            anchors.right: parent.right
                            anchors.leftMargin: 6
                            anchors.rightMargin: 6
                            horizontalAlignment: Text.AlignHCenter
                            text: fileName
                            color: theme.text
                            font.pixelSize: 10
                            font.bold: true
                            font.family: theme.uiFont
                            elide: Text.ElideMiddle
                            maximumLineCount: 1
                        }

                        // Compact Remove Button
                        Rectangle {
                            width: 16
                            height: 16
                            radius: 8
                            color: "#2E151B"
                            border.color: "#F87171"
                            border.width: 1
                            anchors.top: parent.top
                            anchors.right: parent.right
                            anchors.topMargin: 4
                            anchors.rightMargin: 4

                            Text {
                                anchors.centerIn: parent
                                text: "\uf00d"
                                color: "#F87171"
                                font.pixelSize: 8
                                font.family: theme.iconFont
                            }

                            MouseArea {
                                anchors.fill: parent
                                cursorShape: Qt.PointingHandCursor
                                onClicked: (mouse) => {
                                    shell.removeShelfItem(index);
                                    mouse.accepted = true;
                                }
                            }
                        }
                    }
                }
            }

            // Click anywhere on empty tray to open full Shelf tab
            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: shell.openShelf()
            }
        }
    }
}
