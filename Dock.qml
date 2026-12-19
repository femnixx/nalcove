import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import Quickshell.Io

PanelWindow {
    id: dockWindow

    anchors.bottom: true
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "notch-dock"
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"

    property bool pinned: false
    property bool edgeHovered: false
    property bool dockHovered: false
    readonly property bool revealed: pinned || edgeHovered || dockHovered

    property var runningWindows: []
    property var pinnedApps: [
        { appId: "kitty", name: "Terminal", icon: "utilities-terminal", exec: "kitty" },
        { appId: "firefox", name: "Browser", icon: "firefox", exec: "firefox" },
        { appId: "org.gnome.Nautilus", name: "Files", icon: "system-file-manager", exec: "nautilus" },
        { appId: "code", name: "VS Code", icon: "visual-studio-code", exec: "code" }
    ]

    readonly property var dockItems: {
        var items = [];
        var seen = {};

        for (var i = 0; i < pinnedApps.length; i++) {
            var p = pinnedApps[i];
            var matched = null;
            for (var j = 0; j < runningWindows.length; j++) {
                var w = runningWindows[j];
                if ((w.app_id || "").toLowerCase().indexOf(p.appId.toLowerCase()) !== -1) {
                    matched = w;
                    seen[w.id] = true;
                    break;
                }
            }
            items.push({
                name: p.name,
                icon: p.icon,
                exec: p.exec,
                running: matched !== null,
                focused: matched ? !!matched.is_focused : false,
                windowId: matched ? matched.id : -1
            });
        }

        for (var k = 0; k < runningWindows.length; k++) {
            var rw = runningWindows[k];
            if (seen[rw.id]) continue;
            var aid = rw.app_id || "application-x-executable";
            items.push({
                name: rw.title || aid,
                icon: aid.toLowerCase(),
                exec: aid,
                running: true,
                focused: !!rw.is_focused,
                windowId: rw.id
            });
        }
        return items;
    }

    Timer {
        interval: 1200
        repeat: true
        running: dockWindow.revealed
        triggeredOnStart: true
        onTriggered: winProc.running = true
    }

    Timer {
        id: hideTimer
        interval: 550
        repeat: false
        onTriggered: {
            if (!dockHover.hovered && !edgeHover.hovered) {
                dockWindow.edgeHovered = false;
                dockWindow.dockHovered = false;
            }
        }
    }

    // Event-driven Niri window updates (replaces 1200ms polling)
    Process {
        id: winProc
        running: dockWindow.revealed
        command: ["niri", "msg", "-j", "event-stream"]
        stdout: StdioCollector {
            onStreamFinished: {
                // event-stream outputs newline-delimited JSON events
                var lines = text.trim().split("\n");
                for (var i = 0; i < lines.length; i++) {
                    try {
                        var event = JSON.parse(lines[i]);
                        if (event.Event === "WindowOpened" || event.Event === "WindowClosed" || event.Event === "WindowFocusChanged" || event.Event === "WindowMoved" || event.Event === "WindowResized") {
                            winProc.running = false;
                            winProc.running = true;
                            break;
                        }
                    } catch (e) {}
                }
            }
        }
    }

    Item {
        id: edgeStrip
        anchors.bottom: parent.bottom
        anchors.horizontalCenter: parent.horizontalCenter
        width: dockPill.width + 40
        height: 4

        HoverHandler {
            id: edgeHover
            onHoveredChanged: {
                if (hovered) {
                    hideTimer.stop();
                    dockWindow.edgeHovered = true;
                } else {
                    hideTimer.restart();
                }
            }
        }
    }

    Item {
        id: dockArea
        anchors.bottom: parent.bottom
        anchors.horizontalCenter: parent.horizontalCenter
        width: dockPill.width + 24
        height: dockWindow.revealed ? 88 : 6

        HoverHandler {
            id: dockHover
            onHoveredChanged: {
                if (hovered) {
                    hideTimer.stop();
                    dockWindow.dockHovered = true;
                } else {
                    hideTimer.restart();
                }
            }
        }

        Rectangle {
            id: dockPill
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.bottomMargin: dockWindow.revealed ? 8 : -72
            width: iconRow.implicitWidth + 20
            height: 58
            radius: 18
            color: "#E0131317"
            border.color: "#2A2A34"
            border.width: 1

            Behavior on anchors.bottomMargin {
                NumberAnimation { duration: 240; easing.type: Easing.OutCubic }
            }

            Row {
                id: iconRow
                anchors.centerIn: parent
                spacing: 8

                Repeater {
                    model: dockWindow.dockItems

                    delegate: Item {
                        id: appSlot
                        width: 42
                        height: 46

                        readonly property bool hovered: itemHover.hovered

                        HoverHandler {
                            id: itemHover
                            cursorShape: Qt.PointingHandCursor
                        }

                        TapHandler {
                            acceptedButtons: Qt.LeftButton | Qt.MiddleButton | Qt.RightButton
                            onTapped: (eventPoint, button) => {
                                if (button === Qt.RightButton) {
                                    dockWindow.pinned = !dockWindow.pinned;
                                } else if (button === Qt.MiddleButton || !modelData.running) {
                                    Quickshell.execDetached(["sh", "-c", modelData.exec]);
                                } else if (modelData.windowId >= 0) {
                                    Quickshell.execDetached(["niri", "msg", "action", "focus-window", "--id", modelData.windowId.toString()]);
                                }
                            }
                        }

                        Rectangle {
                            visible: appSlot.hovered
                            anchors.bottom: iconCard.top
                            anchors.bottomMargin: 8
                            anchors.horizontalCenter: parent.horizontalCenter
                            width: tipText.implicitWidth + 14
                            height: 22
                            radius: 7
                            color: "#18181E"
                            border.color: "#2C2C36"
                            border.width: 1
                            z: 20

                            Text {
                                id: tipText
                                anchors.centerIn: parent
                                text: modelData.name
                                color: "#FFFFFF"
                                font.pixelSize: 10
                                font.bold: true
                            }
                        }

                        Rectangle {
                            id: iconCard
                            width: 40
                            height: 40
                            radius: 11
                            anchors.horizontalCenter: parent.horizontalCenter
                            anchors.bottom: parent.bottom
                            anchors.bottomMargin: appSlot.hovered ? 12 : 4
                            scale: appSlot.hovered ? 1.25 : 1.0
                            color: "#1B1B22"
                            border.color: appSlot.hovered ? "#A78BFA" : "#262630"
                            border.width: 1

                            Behavior on scale { NumberAnimation { duration: 160; easing.type: Easing.OutCubic } }
                            Behavior on anchors.bottomMargin { NumberAnimation { duration: 160; easing.type: Easing.OutCubic } }

                            Image {
                                id: appImg
                                anchors.centerIn: parent
                                width: 26
                                height: 26
                                source: Quickshell.iconPath(modelData.icon, true)
                                fillMode: Image.PreserveAspectFit
                                smooth: true
                                asynchronous: true
                                sourceSize: Qt.size(52, 52)
                            }

                            Text {
                                visible: appImg.status !== Image.Ready
                                anchors.centerIn: parent
                                text: modelData.name.charAt(0).toUpperCase()
                                color: "#E5E5EA"
                                font.pixelSize: 14
                                font.bold: true
                            }
                        }

                        Rectangle {
                            visible: modelData.running
                            width: modelData.focused ? 10 : 4
                            height: 4
                            radius: 2
                            anchors.bottom: parent.bottom
                            anchors.horizontalCenter: parent.horizontalCenter
                            color: modelData.focused ? "#A78BFA" : "#8E8E98"
                        }
                    }
                }
            }
        }
    }
}