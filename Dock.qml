import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io

Item {
    id: dock

    property int iconSize: 48
    property int maxIconSize: 72
    property int spacing: 8
    property real magnification: 1.5
    property bool autoHide: true
    property int hideTimeout: 2000

    readonly property var pinnedApps: [
        { desktopId: "org.mozilla.firefox", name: "Firefox", exec: "firefox" },
        { desktopId: "org.kde.kwrite", name: "Kate", exec: "kate" },
        { desktopId: "org.gnome.Terminal", name: "Terminal", exec: "kitty" },
        { desktopId: "com.visualstudio.code", name: "VS Code", exec: "code" },
        { desktopId: "org.keepassxc.KeePassXC", name: "KeePassXC", exec: "keepassxc" },
        { desktopId: "vesktop", name: "Vesktop", exec: "vesktop" },
        { desktopId: "spotify", name: "Spotify", exec: "spotify" }
    ]

    ListModel { id: runningApps }

    Timer {
        interval: 2000
        repeat: true
        running: true
        onTriggered: updateRunningApps()
    }

    Component.onCompleted: updateRunningApps()

    function updateRunningApps() {
        var p = Qt.createQmlObject('import Quickshell.Io; Process {}', dock);
        p.command = ["sh", "-c", "niri msg -j windows | jq -r '.[] | select(.pid) | .app_id' 2>/dev/null | sort -u"];
        p.stdout = Qt.createQmlObject('import Quickshell.Io; StdioCollector {}', p);
        p.stdout.onStreamFinished.connect(function() {
            var apps = text.trim().split("\n").filter(function(a) { return a !== ""; });
            runningApps.clear();
            for (var i = 0; i < apps.length; i++) {
                var appId = apps[i];
                var pinned = null;
                for (var j = 0; j < pinnedApps.length; j++) {
                    if (pinnedApps[j].desktopId === appId || pinnedApps[j].exec === appId) {
                        pinned = pinnedApps[j];
                        break;
                    }
                }
                runningApps.append({
                    appId: appId,
                    name: pinned ? pinned.name : appId,
                    icon: pinned ? pinned.desktopId : appId,
                    exec: pinned ? pinned.exec : appId,
                    isPinned: !!pinned,
                    isRunning: true
                });
            }
            for (var k = 0; k < pinnedApps.length; k++) {
                var found = false;
                for (var r = 0; r < runningApps.count; r++) {
                    if (runningApps.get(r).appId === pinnedApps[k].desktopId || runningApps.get(r).exec === pinnedApps[k].exec) {
                        found = true; break;
                    }
                }
                if (!found) {
                    runningApps.append({
                        appId: pinnedApps[k].desktopId,
                        name: pinnedApps[k].name,
                        icon: pinnedApps[k].desktopId,
                        exec: pinnedApps[k].exec,
                        isPinned: true,
                        isRunning: false
                    });
                }
            }
        });
        p.startDetached();
    }

    function launchApp(app) {
        if (app.exec) {
            Quickshell.execDetached(["niri", "msg", "action", "spawn", "--", "sh", "-c", app.exec]);
        }
    }

    function getIconPath(appId) {
        return Quickshell.iconPath(appId, true);
    }

    width: runningApps.count * (iconSize + spacing) + spacing
    height: iconSize + 16

    Rectangle {
        anchors.fill: parent
        anchors.margins: 8
        radius: (iconSize + 16) / 2
        color: "#131317"
        border.color: "#222228"
        border.width: 1

        Row {
            anchors.fill: parent
            anchors.leftMargin: spacing
            anchors.rightMargin: spacing
            spacing: dock.spacing

            Repeater {
                model: runningApps
                delegate: Item {
                    width: dock.iconSize
                    height: dock.iconSize

                    property var appData: modelData
                    property real scale: 1.0

                    Image {
                        id: iconImg
                        anchors.centerIn: parent
                        width: dock.iconSize * scale
                        height: dock.iconSize * scale
                        source: dock.getIconPath(appData.icon)
                        fillMode: Image.PreserveAspectFit
                        smooth: true
                        visible: source.toString() !== "" && status !== Image.Error
                    }

                    Text {
                        visible: !iconImg.visible
                        anchors.centerIn: parent
                        text: "\uf108"
                        color: theme.accent
                        font.pixelSize: dock.iconSize * 0.5
                        font.family: theme.iconFont
                    }

                    Rectangle {
                        visible: appData.isRunning
                        width: 6
                        height: 6
                        radius: 3
                        color: "#34D399"
                        anchors.bottom: parent.bottom
                        anchors.bottomMargin: 2
                        anchors.horizontalCenter: parent.horizontalCenter
                    }

                    HoverHandler {
                        onHoveredChanged: {
                            scale = hovered ? dock.magnification : 1.0;
                        }
                    }

                    TapHandler {
                        onTapped: {
                            dock.launchApp(appData);
                        }
                    }

                    Behavior on scale {
                        NumberAnimation {
                            duration: 150
                            easing.type: Easing.OutCubic
                        }
                    }
                }
            }
        }
    }
}