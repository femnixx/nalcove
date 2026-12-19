import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Shapes
import Quickshell
import Quickshell.Io

Item {
    id: dockWindow

    property int baseIconSize: 42
    property int maxIconSize: 62
    property real magnification: 1.48
    property int spacing: 6
    property int edgeMargin: 16
    property int autoHideDelay: 600
    property bool autoHideEnabled: true

    readonly property var pinnedApps: [
        { desktopId: "org.mozilla.firefox", name: "Firefox", exec: "firefox" },
        { desktopId: "org.kde.kwrite", name: "Kate", exec: "kate" },
        { desktopId: "org.gnome.Terminal", name: "Terminal", exec: "kitty" },
        { desktopId: "com.visualstudio.code", name: "VS Code", exec: "code" },
        { desktopId: "org.keepassxc.KeePassXC", name: "KeePassXC", exec: "keepassxc" },
        { desktopId: "vesktop", name: "Vesktop", exec: "vesktop" },
        { desktopId: "spotify", name: "Spotify", exec: "spotify" },
        { desktopId: "org.gnome.Nautilus", name: "Files", exec: "nautilus" }
    ]

    ListModel { id: runningApps }
    ListModel { id: combinedApps }

    property real dockY: 0
    property bool isVisible: true
    property bool isPinned: false
    property int hoveredIndex: -1
    property real cursorX: -1000

    Timer {
        id: refreshTimer
        interval: 2000
        repeat: true
        running: true
        onTriggered: updateCombinedApps()
    }

    Timer {
        id: hideTimer
        interval: autoHideDelay
        repeat: false
        onTriggered: {
            if (autoHideEnabled && !isPinned && !dockContent.containsMouse) {
                dockWindow.hideDock();
            }
        }
    }

    Timer {
        id: showTimer
        interval: 40
        repeat: false
        onTriggered: dockWindow.showDock();
    }

    Component.onCompleted: {
        updateCombinedApps();
    }

    function updateCombinedApps() {
        var p = Qt.createQmlObject('import Quickshell.Io; Process {}', dockWindow);
        p.command = ["sh", "-c", "niri msg -j windows 2>/dev/null | jq -r '.[] | select(.pid) | .app_id' | sort -u"];
        p.stdout = Qt.createQmlObject('import Quickshell.Io; StdioCollector {}', p);
        p.stdout.onStreamFinished.connect(function() {
            var apps = text.trim().split("\n").filter(function(a) { return a && a.length > 0; });
            var seen = {};
            var combined = [];

            for (var i = 0; i < pinnedApps.length; i++) {
                var pin = pinnedApps[i];
                var isRunning = apps.indexOf(pin.desktopId) !== -1 || apps.indexOf(pin.exec) !== -1;
                seen[pin.desktopId] = true;
                seen[pin.exec] = true;
                combined.push({
                    desktopId: pin.desktopId,
                    name: pin.name,
                    exec: pin.exec,
                    icon: pin.desktopId,
                    isPinned: true,
                    isRunning: isRunning,
                    windowCount: isRunning ? 1 : 0
                });
            }

            for (var j = 0; j < apps.length; j++) {
                var appId = apps[j];
                if (!seen[appId]) {
                    combined.push({
                        desktopId: appId,
                        name: appId,
                        exec: appId,
                        icon: appId,
                        isPinned: false,
                        isRunning: true,
                        windowCount: 1
                    });
                    seen[appId] = true;
                }
            }

            combinedApps.clear();
            for (var k = 0; k < combined.length; k++) {
                combinedApps.append(combined[k]);
            }
        });
        p.startDetached();
    }

    function getIconPath(appId) {
        return Quickshell.iconPath(appId, true);
    }

    function launchOrFocus(app) {
        if (!app.isRunning) {
            Quickshell.execDetached(["niri", "msg", "action", "spawn", "--", "sh", "-c", app.exec]);
        } else {
            Quickshell.execDetached(["niri", "msg", "action", "focus-window", "--", "app-id", app.desktopId]);
        }
    }

    function spawnNewInstance(app) {
        Quickshell.execDetached(["niri", "msg", "action", "spawn", "--", "sh", "-c", app.exec]);
    }

    function quitApp(app) {
        if (app.isRunning) {
            Quickshell.execDetached(["niri", "msg", "action", "close-window", "--", "app-id", app.desktopId]);
        }
    }

    function showDock() {
        if (!isVisible) {
            isVisible = true;
            dockContent.visible = true;
            dockYAnimation.to = 0;
            dockYAnimation.running = true;
        }
        hideTimer.stop();
    }

    function hideDock() {
        if (isVisible && !isPinned) {
            dockYAnimation.to = dockContent.height + 8;
            dockYAnimation.running = true;
            isVisible = false;
        }
    }

    function togglePin() {
        isPinned = !isPinned;
        if (isPinned) {
            hideTimer.stop();
            showDock();
        } else if (!dockContent.containsMouse) {
            hideTimer.start();
        }
    }

    // Bottom edge trigger strip
    Rectangle {
        id: triggerStrip
        width: parent.width
        height: 2
        anchors.bottom: parent.bottom
        color: "transparent"
        visible: !isVisible && autoHideEnabled && !isPinned
        HoverHandler {
            onHoveredChanged: {
                if (hovered) {
                    showTimer.start();
                }
            }
        }
    }

    // Dock Content
    Item {
        id: dockContent
        width: combinedApps.count * (baseIconSize + spacing) + edgeMargin * 2 + 40
        height: baseIconSize + 24
        anchors.bottom: parent.bottom
        y: dockY
        visible: isVisible

        Behavior on y {
            NumberAnimation { id: dockYAnimation; duration: 240; easing.type: Easing.OutCubic }
        }

        // Dock background pill
        Shape {
            anchors.fill: parent
            ShapePath {
                fillColor: Qt.rgba(0.074, 0.074, 0.090, 0.88)
                strokeColor: Qt.rgba(0.149, 0.149, 0.188, 0.6)
                strokeWidth: 1
                startX: 0; startY: parent.height
                PathLine { x: 0; y: 0 }
                PathLine { x: parent.width; y: 0 }
                PathLine { x: parent.width; y: parent.height }
                PathLine { x: 0; y: parent.height }
            }
        }

        // App Icons Row
        Row {
            id: iconsRow
            anchors.fill: parent
            anchors.leftMargin: edgeMargin
            anchors.rightMargin: edgeMargin + 40
            spacing: dockWindow.spacing

            Repeater {
                model: combinedApps
                delegate: Item {
                    width: baseIconSize
                    height: baseIconSize + 8
                    required property var appData
                    required property int index
                    property real scale: 1.0
                    property real translateY: 0
                    property bool isHovered: false

                    function distanceToCursor() {
                        var centerX = x + width / 2;
                        return Math.abs(dockWindow.cursorX - centerX);
                    }

                    Image {
                        id: appIcon
                        anchors.horizontalCenter: parent.horizontalCenter
                        y: 4 + translateY
                        width: baseIconSize * scale
                        height: baseIconSize * scale
                        source: dockWindow.getIconPath(appData.icon)
                        fillMode: Image.PreserveAspectFit
                        smooth: true
                        visible: source.toString() !== "" && status !== Image.Error
                    }

                    Text {
                        visible: !appIcon.visible
                        anchors.centerIn: parent
                        y: 4 + translateY
                        text: "\uf108"
                        color: theme.accent
                        font.pixelSize: baseIconSize * 0.55
                        font.family: theme.iconFont
                    }

                    Row {
                        anchors.bottom: parent.bottom
                        anchors.bottomMargin: 2
                        anchors.horizontalCenter: parent.horizontalCenter
                        spacing: 2

                        Repeater {
                            model: Math.min(appData.windowCount || (appData.isRunning ? 1 : 0), 3)
                            Rectangle {
                                width: 4
                                height: 4
                                radius: 2
                                color: index === 0 && appData.isRunning ? theme.accent : "#8E8E98"
                                Behavior on color { ColorAnimation { duration: 150 } }
                            }
                        }
                    }

                    Rectangle {
                        visible: appData.isPinned && !appData.isRunning
                        width: baseIconSize * 0.6
                        height: 2
                        radius: 1
                        color: theme.accent
                        opacity: 0.5
                        anchors.top: parent.top
                        anchors.topMargin: 2
                        anchors.horizontalCenter: parent.horizontalCenter
                    }

                    HoverHandler {
                        id: hoverHandler
                        onHoveredChanged: {
                            if (hovered) {
                                dockWindow.hoveredIndex = index;
                                dockWindow.cursorX = x + width / 2;
                                dockWindow.showDock();
                            } else {
                                if (dockWindow.hoveredIndex === index) dockWindow.hoveredIndex = -1;
                                if (!dockWindow.isPinned) dockWindow.hideTimer.start();
                            }
                        }
                    }

                    TapHandler {
                        id: tapHandler
                        acceptedButtons: Qt.LeftButton | Qt.MiddleButton | Qt.RightButton
                        onTapped: (eventPoint, button) => {
                            if (button === Qt.LeftButton) {
                                dockWindow.launchOrFocus(appData);
                            } else if (button === Qt.MiddleButton) {
                                dockWindow.spawnNewInstance(appData);
                            } else if (button === Qt.RightButton) {
                                contextMenu.open();
                            }
                        }
                    }

                    Behavior on scale {
                        NumberAnimation { duration: 120; easing.type: Easing.OutCubic }
                    }
                    Behavior on translateY {
                        NumberAnimation { duration: 120; easing.type: Easing.OutCubic }
                    }

                    Timer {
                        interval: 16
                        running: dockWindow.isVisible
                        repeat: true
                        onTriggered: {
                            if (!dockWindow.isVisible) return;
                            var dist = distanceToCursor();
                            var maxDist = baseIconSize * 3.5;
                            var t = Math.max(0, 1 - dist / maxDist);
                            var eased = t * t * (3 - 2 * t);
                            scale = 1 + (dockWindow.magnification - 1) * eased;
                            translateY = -(dockWindow.maxIconSize - baseIconSize) * 0.6 * eased;
                        }
                    }

                    Menu {
                        id: contextMenu
                        x: parent.x
                        y: parent.y - 8
                        transformOrigin: Menu.Bottom
                        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent

                        background: Rectangle {
                            color: "#18181E"
                            radius: 8
                            border.color: "#2A2A34"
                            border.width: 1
                        }

                        MenuItem {
                            text: appData.isRunning ? "Focus" : "Launch"
                            onTriggered: dockWindow.launchOrFocus(appData)
                        }

                        MenuItem {
                            text: "New Window"
                            onTriggered: dockWindow.spawnNewInstance(appData)
                        }

                        MenuItem {
                            text: appData.isPinned ? "Unpin from Dock" : "Pin to Dock"
                            onTriggered: {
                            }
                        }

                        MenuItem {
                            text: "Quit"
                            enabled: appData.isRunning
                            onTriggered: dockWindow.quitApp(appData)
                        }
                    }
                }
            }

            // Divider & Utilities
            Item {
                width: 40
                height: parent.height

                Rectangle {
                    width: 1
                    height: 28
                    color: "#2A2A34"
                    anchors.centerIn: parent
                }
            }
        }
    }

    // Tooltip
    Rectangle {
        id: tooltip
        width: tooltipText.implicitWidth + 16
        height: 24
        radius: 6
        color: "#18181E"
        border.color: "#2A2A34"
        border.width: 1
        visible: dockWindow.hoveredIndex >= 0 && dockWindow.hoveredIndex < combinedApps.count
        x: dockWindow.cursorX - width / 2
        y: dockContent.y - height - 8
        Behavior on x { NumberAnimation { duration: 80 } }
        Behavior on opacity { NumberAnimation { duration: 100 } }

        Text {
            id: tooltipText
            anchors.centerIn: parent
            text: (dockWindow.hoveredIndex >= 0 && dockWindow.hoveredIndex < combinedApps.count) ? combinedApps.get(dockWindow.hoveredIndex).name : ""
            color: theme.text
            font.pixelSize: 11
            font.bold: true
            font.family: theme.uiFont
        }
    }
}