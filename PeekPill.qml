import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.Mpris

Item {
    id: peekPill

    property int activeWorkspace: 1
    property string peekMode: "Nook"
    property bool peekLocked: false
    property bool isInteracting: false
    property int focusedIndex: 0

    readonly property var currentPlayer: shell.activeMediaPlayer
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
        spacing: 14

        // ---- Top Bar: Nook / Tray Pills + Expand Action Button ----
        RowLayout {
            Layout.fillWidth: true
            height: 26
            spacing: 10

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

        // ---- Main Content: Nook Mode (2-Column Media + Week Strip + Reminders) ----
        RowLayout {
            visible: peekPill.peekMode === "Nook"
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 16

            // LEFT COLUMN: Album Art + Title/Artist + Centered Transport Controls
            RowLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.alignment: Qt.AlignTop
                spacing: 16

                // Album Art Thumbnail (Top-aligned)
                Item {
                    id: albumArtItem
                    Layout.preferredWidth: 82
                    Layout.preferredHeight: 82
                    Layout.alignment: Qt.AlignTop
                    Layout.topMargin: 2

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
                            sourceSize: Qt.size(82, 82)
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

                // Title, Artist & Centered Controls Column (Top-aligned to Album Art)
                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.preferredHeight: albumArtItem.height
                    Layout.alignment: Qt.AlignTop
                    Layout.topMargin: 2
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

                    Item { Layout.fillHeight: true }

                    // Media Controls Centered Directly Below Title Block
                    Item {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 24

                        Row {
                            anchors.centerIn: parent
                            spacing: 22

                            Item {
                                width: 20; height: 20
                                anchors.verticalCenter: parent.verticalCenter
                                HoverHandler { cursorShape: Qt.PointingHandCursor }
                                TapHandler { onTapped: { event.accepted = true; if (peekPill.currentPlayer) peekPill.currentPlayer.previous() } }
                                Text {
                                    anchors.centerIn: parent
                                    text: "\uf048"
                                    color: peekPill.hasMedia ? "#E5E5EA" : "#4A4A52"
                                    font.pixelSize: 13
                                    font.family: theme.iconFont
                                }
                            }

                            Item {
                                width: 24; height: 24
                                anchors.verticalCenter: parent.verticalCenter
                                HoverHandler { cursorShape: Qt.PointingHandCursor }
                                TapHandler { onTapped: { event.accepted = true; if (peekPill.currentPlayer) peekPill.currentPlayer.togglePlaying() } }
                                Text {
                                    anchors.centerIn: parent
                                    text: (peekPill.currentPlayer && peekPill.currentPlayer.isPlaying) ? "\uf04c" : "\uf04b"
                                    color: peekPill.hasMedia ? "#FFFFFF" : "#4A4A52"
                                    font.pixelSize: 16
                                    font.family: theme.iconFont
                                }
                            }

                            Item {
                                width: 20; height: 20
                                anchors.verticalCenter: parent.verticalCenter
                                HoverHandler { cursorShape: Qt.PointingHandCursor }
                                TapHandler { onTapped: { event.accepted = true; if (peekPill.currentPlayer) peekPill.currentPlayer.next() } }
                                Text {
                                    anchors.centerIn: parent
                                    text: "\uf051"
                                    color: peekPill.hasMedia ? "#E5E5EA" : "#4A4A52"
                                    font.pixelSize: 13
                                    font.family: theme.iconFont
                                }
                            }
                        }
                    }
                }
            }

            // RIGHT COLUMN: Top Date Strip Aligned to Album Art/Title + Centered Reminders Below
            ColumnLayout {
                Layout.fillWidth: true
                Layout.preferredHeight: albumArtItem.height
                Layout.alignment: Qt.AlignTop
                Layout.topMargin: 2
                spacing: 10
                readonly property string todayKey: Qt.formatDate(clock.date, "yyyy-MM-dd")
                readonly property var todayReminders: shell.calendarEvents[todayKey] || []
                // Month + 5-Day Strip Aligned to Top Edge
                RowLayout {
                    id: dateStripHeader
                    Layout.alignment: Qt.AlignHCenter | Qt.AlignTop
                    Layout.preferredHeight: 30
                    Layout.maximumHeight: 30
                    spacing: 8
                    Text {
                        Layout.alignment: Qt.AlignTop
                        text: Qt.formatDate(clock.date, "MMM")
                        color: "#FFFFFF"
                        font.pixelSize: 18
                        font.bold: true
                        font.family: theme.uiFont
                    }
                    Row {
                        Layout.alignment: Qt.AlignTop
                        spacing: 3
                        Repeater {
                            model: peekPill.weekDays
                            Rectangle {
                                width: 28
                                height: 32
                                radius: 9
                                color: modelData.isToday ? theme.accent : "transparent"

                                Column {
                                    anchors.centerIn: parent
                                    width: parent.width
                                    spacing: 0

                                    Text {
                                        visible: modelData.isToday
                                        width: parent.width
                                        horizontalAlignment: Text.AlignHCenter
                                        text: modelData.dayName
                                        color: "#050505"
                                        font.pixelSize: 7
                                        font.bold: true
                                        font.family: theme.uiFont
                                    }

                                    Text {
                                        width: parent.width
                                        horizontalAlignment: Text.AlignHCenter
                                        text: modelData.dayNum
                                        color: modelData.isToday ? "#050505" : "#6E6E76"
                                        font.pixelSize: 12
                                        font.bold: modelData.isToday
                                        font.family: theme.uiFont
                                    }
                                }
                            }
                        }
                    }
                }
                // Centered "Nothing for today" Directly Below Month/Day Strip
                Row {
                    visible: parent.todayReminders.length === 0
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
                        font.pixelSize: 11
                        font.family: theme.uiFont
                        anchors.verticalCenter: parent.verticalCenter
                    }
                }
                ListView {
                    visible: parent.todayReminders.length > 0
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 4
                    clip: true
                    boundsBehavior: Flickable.StopAtBounds
                    model: parent.todayReminders
                    delegate: Rectangle {
                        width: ListView.view.width
                        height: 22
                        radius: 7
                        color: "#141419"
                        border.color: "#24242C"
                        border.width: 1
                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 8
                            anchors.rightMargin: 8
                            spacing: 6
                            Rectangle {
                                width: 5
                                height: 5
                                radius: 3
                                color: theme.accent
                            }
                            Text {
                                Layout.fillWidth: true
                                text: modelData.title
                                color: theme.text
                                font.pixelSize: 10
                                font.bold: true
                                font.family: theme.uiFont
                                elide: Text.ElideRight
                            }
                            Text {
                                visible: (modelData.time || "") !== ""
                                text: modelData.time || ""
                                color: theme.accent
                                font.pixelSize: 9
                                font.bold: true
                                font.family: theme.uiFont
                            }
                        }
                        TapHandler {
                            onTapped: shell.openCalendarReminder(Qt.formatDate(clock.date, "yyyy-MM-dd"), modelData.id)
                        }
                    }
                }
                Item {
                    visible: parent.todayReminders.length === 0
                    Layout.fillHeight: true
                }
            }
        }

        // ---- Tray Mode: Drag-Scrollable + Keyboard-Navigable Recent Shelf ----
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
            onVisibleChanged: {
                if (visible && shell.shelfPaths.length > 0) {
                    trayList.currentIndex = 0;
                    trayList.forceActiveFocus();
                }
            }
            DropArea {
                anchors.fill: parent
                onDropped: (event) => {
                    shell.handleDropEvent(event);
                    trayList.currentIndex = 0;
                    trayList.forceActiveFocus();
                    event.accepted = true;
                }
            }
            // Empty Tray Prompt
            Row {
                visible: shell.shelfPaths.length === 0
                anchors.centerIn: parent
                spacing: 8
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: shell.openShelf() }
                Text { text: "\uf07c"; color: theme.accent; font.pixelSize: 14; font.family: theme.iconFont }
                Text {
                    text: "Drop files here to stage in Tray"
                    color: theme.textMuted
                    font.pixelSize: 12
                    font.family: theme.uiFont
                }
            }
            ListView {
                id: trayList
                visible: shell.shelfPaths.length > 0
                anchors.fill: parent
                anchors.margins: 8
                orientation: ListView.Horizontal
                spacing: 8
                clip: true
                interactive: true
                flickableDirection: Flickable.HorizontalFlick
                boundsBehavior: Flickable.StopAtBounds
                highlightFollowsCurrentItem: true
                highlightMoveDuration: 150
                currentIndex: 0
                model: shell.shelfPaths.slice(0, 5)
                onDraggingChanged: peekPill.isInteracting = trayList.dragging || trayList.flicking
                onFlickingChanged: peekPill.isInteracting = trayList.dragging || trayList.flicking
                WheelHandler {
                    acceptedDevices: WheelHandler.Mouse | WheelHandler.TouchPad
                    onWheel: (event) => {
                        var delta = event.angleDelta.y !== 0 ? event.angleDelta.y : event.angleDelta.x;
                        var maxScroll = Math.max(0, trayList.contentWidth - trayList.width);
                        trayList.contentX = Math.max(0, Math.min(maxScroll, trayList.contentX - delta * 0.7));
                        event.accepted = true;
                    }
                }
                Keys.onPressed: (event) => {
                    if (trayList.count === 0) return;
                    if (event.key === Qt.Key_Left) {
                        trayList.currentIndex = Math.max(0, trayList.currentIndex - 1);
                        event.accepted = true;
                    } else if (event.key === Qt.Key_Right) {
                        trayList.currentIndex = Math.min(trayList.count - 1, trayList.currentIndex + 1);
                        event.accepted = true;
                    } else if (event.key === Qt.Key_Delete || event.key === Qt.Key_Backspace) {
                        var delIdx = trayList.currentIndex;
                        shell.removeShelfItem(delIdx);
                        trayList.currentIndex = Math.min(delIdx, Math.max(0, trayList.count - 1));
                        event.accepted = true;
                    } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
                        var cur = shell.shelfPaths[trayList.currentIndex];
                        if (cur && cur.path) Quickshell.execDetached(["xdg-open", cur.path]);
                        event.accepted = true;
                    }
                }
                delegate: Item {
                    width: 92
                    height: trayList.height
                    readonly property bool isSelected: ListView.isCurrentItem
                    readonly property string itemPath: modelData.path || ""
                    readonly property string itemUri: modelData.uri || ("file://" + itemPath)
                    readonly property string fileName: itemPath ? itemPath.split("/").pop() : ""
                    readonly property bool isImg: {
                        var ext = fileName.split(".").pop().toLowerCase();
                        return ext === "png" || ext === "jpg" || ext === "jpeg" || ext === "webp" || ext === "gif";
                    }
                    // Invisible Wayland drag-out proxy (activates only when dragged downward out of notch)
                    Item {
                        id: peekDragProxy
                        width: 0
                        height: 0
                        Drag.active: false
                        Drag.dragType: Drag.Automatic
                        Drag.supportedActions: Qt.CopyAction | Qt.MoveAction
                        Drag.mimeData: ({
                            "text/uri-list": itemUri + "\r\n",
                            "text/plain": itemPath
                        })
                    }
                    // Tracks hover without stealing clicks or flicks from ListView
                    HoverHandler {
                        id: cardHover
                    }
                    // Selects card on click & opens on double-click without blocking horizontal drag
                    TapHandler {
                        onTapped: {
                            trayList.currentIndex = index;
                            trayList.forceActiveFocus();
                        }
                        onDoubleTapped: {
                            Quickshell.execDetached(["xdg-open", itemPath]);
                        }
                    }
                    // Triggers external Wayland drag-and-drop ONLY on downward drag
                    DragHandler {
                        id: dragOutHandler
                        target: null
                        yAxis.enabled: true
                        xAxis.enabled: false
                        dragThreshold: 18
                        onActiveChanged: {
                            if (active) {
                                trayList.currentIndex = index;
                                trayList.interactive = false;
                                peekDragProxy.Drag.active = true;
                            } else {
                                peekDragProxy.Drag.active = false;
                                trayList.interactive = true;
                            }
                        }
                    }
                    Rectangle {
                        anchors.fill: parent
                        radius: 11
                        color: isSelected ? "#241F31" : (cardHover.hovered ? "#1C1C22" : "#16161B")
                        border.color: isSelected ? theme.accent : theme.cardBorder
                        border.width: isSelected ? 2 : 1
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
                            TapHandler {
                                onTapped: shell.removeShelfItem(index)
                            }
                        }
                    }
                }
            }
        }
    }
}