import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io

Item {
    id: wallTab

    width: parent.width
    height: parent.height

    property string rootDir: Quickshell.env("HOME") + "/Pictures"
    property string currentDir: rootDir
    property string selectedPath: ""
    property string filterText: ""
    property var rawEntries: []

    ListModel { id: wallModel }

    Component.onCompleted: scanDir(currentDir)
    onVisibleChanged: {
        if (visible) scanDir(currentDir);
    }

    function scanDir(dirPath) {
        currentDir = dirPath;
        var qDir = dirPath.replace(/'/g, "'\\''");
        scanWallProc.command = [
            "python3", "-c",
            "import os, json\n" +
            "d = '" + qDir + "'\n" +
            "exts = {'.png', '.jpg', '.jpeg', '.webp', '.bmp'}\n" +
            "items = []\n" +
            "if os.path.isdir(d):\n" +
            "  for name in sorted(os.listdir(d), key=str.lower):\n" +
            "    if name.startswith('.'): continue\n" +
            "    full = os.path.join(d, name)\n" +
            "    if os.path.isdir(full): items.append({'name': name, 'path': full, 'isDir': True})\n" +
            "    elif os.path.splitext(name)[1].lower() in exts: items.append({'name': name, 'path': full, 'isDir': False})\n" +
            "print(json.dumps(items))"
        ];
        scanWallProc.running = false;
        scanWallProc.running = true;
    }

    function rebuildModel() {
        wallModel.clear();
        var q = filterText.trim().toLowerCase();
        for (var i = 0; i < rawEntries.length; i++) {
            var it = rawEntries[i];
            if (q === "" || it.name.toLowerCase().indexOf(q) !== -1) {
                wallModel.append(it);
            }
        }
    }

    onFilterTextChanged: rebuildModel()

    Process {
        id: scanWallProc
        running: false
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    wallTab.rawEntries = JSON.parse(text);
                    wallTab.rebuildModel();
                } catch (e) {}
            }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 16; anchors.rightMargin: 16; anchors.topMargin: 6; anchors.bottomMargin: 12
        spacing: 8

        // Top Bar: Back Button + Filter Input + Quick Folder Chips + Apply Button
        RowLayout {
            Layout.fillWidth: true; Layout.preferredHeight: 32; spacing: 8

            Rectangle {
                visible: wallTab.currentDir !== "/"
                width: 30; height: 30; radius: 8; color: "#151519"; border.color: "#26262C"; border.width: 1
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler {
                    onTapped: {
                        var idx = wallTab.currentDir.lastIndexOf("/");
                        wallTab.scanDir(idx > 0 ? wallTab.currentDir.substring(0, idx) : "/");
                    }
                }
                Text { anchors.centerIn: parent; text: "\uf062"; color: theme.text; font.pixelSize: 11; font.family: theme.iconFont }
            }

            Rectangle {
                Layout.preferredWidth: 190; height: 30; radius: 8; color: "#151519"
                border.color: wallFilter.activeFocus ? theme.accent : "#26262C"; border.width: 1

                TextInput {
                    id: wallFilter
                    anchors.fill: parent; anchors.leftMargin: 10; anchors.rightMargin: 10
                    verticalAlignment: TextInput.AlignVCenter; color: theme.text; font.pixelSize: 11; font.family: theme.uiFont; clip: true
                    onTextChanged: wallTab.filterText = text
                    Text { visible: wallFilter.text === ""; text: "Filter..."; color: theme.textDim; font.pixelSize: 11; anchors.verticalCenter: parent.verticalCenter }
                }
            }

            Repeater {
                model: [
                    { label: "Pictures",  path: Quickshell.env("HOME") + "/Pictures" },
                    { label: "Downloads", path: Quickshell.env("HOME") + "/Downloads" },
                    { label: "Home",      path: Quickshell.env("HOME") }
                ]
                Rectangle {
                    readonly property bool active: wallTab.currentDir === modelData.path
                    width: chipTxt.implicitWidth + 14; height: 28; radius: 8
                    color: active ? theme.accent : "#151519"
                    border.color: active ? theme.accent : "#26262C"; border.width: 1
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: wallTab.scanDir(modelData.path) }
                    Text {
                        id: chipTxt; anchors.centerIn: parent; text: modelData.label
                        color: active ? "#050505" : theme.textMuted; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont
                    }
                }
            }

            Item { Layout.fillWidth: true }

            Text {
                visible: wallTab.selectedPath === ""
                text: "Double-click image to apply"
                color: theme.textDim; font.pixelSize: 10; font.family: theme.uiFont
            }

            Rectangle {
                visible: wallTab.selectedPath !== ""
                width: applyTxt.implicitWidth + 18; height: 28; radius: 8
                color: theme.accent
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: shell.setWallpaper(wallTab.selectedPath) }
                Text {
                    id: applyTxt; anchors.centerIn: parent; text: "Set Wallpaper"
                    color: "#050505"; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont
                }
            }
        }

        // Folder & Wallpaper Thumbnail Grid
        GridView {
            id: wallGrid
            Layout.fillWidth: true
            Layout.fillHeight: true
            cellWidth: Math.floor(width / 6)
            cellHeight: 108
            clip: true
            focus: true
            Keys.onReturnPressed: if (wallTab.selectedPath !== "") shell.setWallpaper(wallTab.selectedPath)
            model: wallModel

            delegate: Item {
                width: wallGrid.cellWidth; height: wallGrid.cellHeight
                readonly property bool isApplied: !model.isDir && shell.currentWallpaper === model.path
                readonly property bool isSelected: !model.isDir && wallTab.selectedPath === model.path

                Column {
                    anchors.centerIn: parent; spacing: 4; width: parent.width - 10

                    Rectangle {
                        width: parent.width; height: 78; radius: 11
                        color: isApplied ? "#241D36" : (cardArea.containsMouse ? "#1D1D24" : "#141418")
                        border.color: isApplied ? theme.accent : (isSelected ? "#FFFFFF" : (cardArea.containsMouse ? "#3A3A46" : "#24242C"))
                        border.width: (isApplied || isSelected) ? 2 : 1
                        scale: isSelected || isApplied ? 1.02 : 1.0
                        Behavior on scale { NumberAnimation { duration: 150; easing.type: Easing.OutQuad } }
                        clip: true

                        MouseArea {
                            id: cardArea
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                if (model.isDir) wallTab.scanDir(model.path);
                                else wallTab.selectedPath = model.path;
                            }
                            onDoubleClicked: {
                                if (model.isDir) wallTab.scanDir(model.path);
                                else shell.setWallpaper(model.path);
                            }
                        }

                        Text {
                            visible: model.isDir
                            anchors.centerIn: parent
                            text: "\uf07b"
                            color: theme.textMuted
                            font.pixelSize: 28
                            font.family: theme.iconFont
                        }

                        Image {
                            visible: !model.isDir
                            anchors.fill: parent
                            source: !model.isDir ? ("file://" + model.path) : ""
                            asynchronous: true
                            sourceSize: Qt.size(200, 130)
                            fillMode: Image.PreserveAspectCrop
                        }
                    }

                    Text {
                        width: parent.width
                        horizontalAlignment: Text.AlignHCenter
                        text: model.name
                        color: isApplied ? theme.accent : (isSelected ? theme.text : theme.textMuted)
                        font.pixelSize: 10; font.bold: isApplied || isSelected; font.family: theme.uiFont
                        elide: Text.ElideRight; maximumLineCount: 1
                    }
                }
            }
        }
    }
}
