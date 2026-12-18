import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io

Item {
    id: appsTab

    width: parent.width
    height: parent.height

    property var allApps: []
    property var recentNames: []
    property string filterMode: "All" // "Recent" | "All" | "Categories"
    property string selectedCategory: "All"
    property bool gridViewMode: false
    property string query: ""
    property string pendingLaunchCmd: ""

    ListModel { id: filteredApps }

    Timer {
        id: launchCollapseTimer
        interval: 60
        repeat: false
        onTriggered: {
            if (appsTab.pendingLaunchCmd !== "") {
                Quickshell.execDetached(["niri", "msg", "action", "spawn", "--", "sh", "-c", appsTab.pendingLaunchCmd]);
                appsTab.pendingLaunchCmd = "";
            }
            shell.collapse();
        }
    }

    readonly property string recentPath: Quickshell.env("HOME") + "/.config/notch-niri/recent-apps.json"

    FileView {
        id: recentFile
        path: appsTab.recentPath
        blockWrites: false
        onLoaded: {
            try {
                var parsed = JSON.parse(text());
                if (Array.isArray(parsed)) {
                    appsTab.recentNames = parsed;
                    appsTab.filterApps();
                }
            } catch (e) {}
        }
    }

    Component.onCompleted: {
        scanAppsProc.running = true;
        appSearch.forceActiveFocus();
    }

    onVisibleChanged: {
        if (visible) {
            appSearch.text = "";
            appSearch.forceActiveFocus();
            filterApps();
        }
    }

    function recordRecent(appName) {
        var next = [appName];
        for (var i = 0; i < recentNames.length; i++) {
            if (recentNames[i] !== appName) next.push(recentNames[i]);
            if (next.length >= 20) break;
        }
        recentNames = next;
        Quickshell.execDetached(["mkdir", "-p", Quickshell.env("HOME") + "/.config/notch-niri"]);
        recentFile.setText(JSON.stringify(next));
    }

    function launchApp(appObj) {
        if (!appObj || !appObj.exec) return;
        recordRecent(appObj.name);
        var clean = appObj.exec.replace(/%[fFuUdDnNickvm]/g, "").replace(/\\\\/g, "\\").trim();
        pendingLaunchCmd = clean;
        launchCollapseTimer.restart();
    }

    function filterApps() {
        filteredApps.clear();
        var q = query.trim().toLowerCase();
        var sourceList = allApps;

        if (q === "" && filterMode === "Recent") {
            var rec = [];
            for (var r = 0; r < recentNames.length; r++) {
                for (var a = 0; a < allApps.length; a++) {
                    if (allApps[a].name === recentNames[r]) {
                        rec.push(allApps[a]);
                        break;
                    }
                }
            }
            sourceList = rec;
        }

        for (var i = 0; i < sourceList.length; i++) {
            var item = sourceList[i];
            if (q === "" && filterMode === "Categories" && selectedCategory !== "All") {
                if ((item.cat || "").indexOf(selectedCategory) === -1) continue;
            }
            if (q === "" ||
                item.name.toLowerCase().indexOf(q) !== -1 ||
                (item.comment || "").toLowerCase().indexOf(q) !== -1 ||
                item.exec.toLowerCase().indexOf(q) !== -1) {
                filteredApps.append(item);
                if (filteredApps.count >= 60) break;
            }
        }
        appsList.currentIndex = 0;
        appsGrid.currentIndex = 0;
    }

    onQueryChanged: filterApps()
    onFilterModeChanged: filterApps()
    onSelectedCategoryChanged: filterApps()

    // Scans Name, Comment (subtitle), Icon, Exec, and Categories from .desktop files
    Process {
        id: scanAppsProc
        running: false
        command: [
            "python3", "-c",
            "import os, glob, json\n" +
            "dirs = ['/usr/share/applications', os.path.expanduser('~/.local/share/applications'), '/var/lib/flatpak/exports/share/applications']\n" +
            "seen, out = set(), []\n" +
            "for d in dirs:\n" +
            "  for p in glob.glob(os.path.join(d, '*.desktop')):\n" +
            "    name = comment = icon = exec_cmd = cats = ''; nodisp = False; in_main = False\n" +
            "    try:\n" +
            "      for raw in open(p, errors='ignore'):\n" +
            "        line = raw.strip()\n" +
            "        if line.startswith('['):\n" +
            "          in_main = (line == '[Desktop Entry]')\n" +
            "          continue\n" +
            "        if not in_main: continue\n" +
            "        if line.startswith('NoDisplay=true') or line.startswith('Hidden=true'): nodisp = True\n" +
            "        elif line.startswith('Name=') and not name: name = line[5:]\n" +
            "        elif line.startswith('Comment=') and not comment: comment = line[8:]\n" +
            "        elif line.startswith('GenericName=') and not comment: comment = line[12:]\n" +
            "        elif line.startswith('Icon=') and not icon: icon = line[5:]\n" +
            "        elif line.startswith('Exec=') and not exec_cmd: exec_cmd = line[5:]\n" +
            "        elif line.startswith('Categories=') and not cats: cats = line[11:]\n" +
            "    except Exception: pass\n" +
            "    if not nodisp and name and exec_cmd and name not in seen:\n" +
            "      seen.add(name)\n" +
            "      out.append({'name': name, 'comment': comment or name, 'icon': icon, 'exec': exec_cmd, 'cat': cats})\n" +
            "out.sort(key=lambda x: x['name'].lower())\n" +
            "print(json.dumps(out))"
        ]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    appsTab.allApps = JSON.parse(text);
                    appsTab.filterApps();
                } catch (e) {}
            }
        }
    }

    // ---- Noctalia-Style App Launcher Layout ----
    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 6
        anchors.bottomMargin: 12
        spacing: 8

        // Top Filter Bar: Recent | All | Categories + List/Grid Toggle
        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: 28
            spacing: 6

            Repeater {
                model: [
                    { label: "Recent",     icon: "\uf017" },
                    { label: "All",        icon: "\uf00a" },
                    { label: "Categories", icon: "\uf02c" }
                ]
                Rectangle {
                    readonly property bool active: appsTab.filterMode === modelData.label
                    width: fRow.implicitWidth + 16
                    height: 26
                    radius: 8
                    color: active ? "#1E1E24" : "transparent"
                    border.color: active ? Qt.rgba(0.66, 0.50, 0.98, 0.45) : "transparent"
                    border.width: 1

                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: appsTab.filterMode = modelData.label }

                    Row {
                        id: fRow
                        anchors.centerIn: parent
                        spacing: 5
                        Text {
                            text: modelData.icon
                            color: active ? theme.accent : theme.textMuted
                            font.pixelSize: 10
                            font.family: theme.iconFont
                            anchors.verticalCenter: parent.verticalCenter
                        }
                        Text {
                            text: modelData.label
                            color: active ? theme.text : theme.textMuted
                            font.pixelSize: 11
                            font.bold: active
                            font.family: theme.uiFont
                            anchors.verticalCenter: parent.verticalCenter
                        }
                    }
                }
            }

            // Category Sub-Pills when "Categories" is active
            Row {
                visible: appsTab.filterMode === "Categories"
                spacing: 4
                Repeater {
                    model: ["All", "Network", "AudioVideo", "Development", "System", "Utility"]
                    Rectangle {
                        readonly property bool cAct: appsTab.selectedCategory === modelData
                        width: cTxt.implicitWidth + 12
                        height: 22
                        radius: 6
                        color: cAct ? theme.chipActiveBg : "#151519"
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: appsTab.selectedCategory = modelData }
                        Text {
                            id: cTxt
                            anchors.centerIn: parent
                            text: modelData === "AudioVideo" ? "Media" : modelData
                            color: cAct ? theme.accent : theme.textDim
                            font.pixelSize: 9
                            font.bold: cAct
                            font.family: theme.uiFont
                        }
                    }
                }
            }

            Item { Layout.fillWidth: true }

            // List / Grid View Toggle Button
            Rectangle {
                width: 26; height: 26; radius: 7
                color: "#151519"; border.color: "#26262C"; border.width: 1
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: appsTab.gridViewMode = !appsTab.gridViewMode }
                Text {
                    anchors.centerIn: parent
                    text: appsTab.gridViewMode ? "\uf00b" : "\uf009"
                    color: theme.textMuted
                    font.pixelSize: 11
                    font.family: theme.iconFont
                }
            }
        }

        // Center App List (Default — Matches Noctalia Screenshot with Icon + Title + Subtitle)
        ListView {
            id: appsList
            visible: !appsTab.gridViewMode
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 4
            clip: true
            highlightFollowsCurrentItem: true
            highlightMoveDuration: 100
            currentIndex: 0
            model: filteredApps
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
            delegate: Rectangle {
                width: appsList.width
                height: 44
                radius: 10
                readonly property bool isCur: ListView.isCurrentItem
                color: isCur ? "#25252C" : (rowArea.containsMouse ? "#191920" : "transparent")
                border.color: isCur ? "#4E4E5A" : (rowArea.containsMouse ? "#3A3A46" : "transparent")
                border.width: 1
                MouseArea {
                    id: rowArea
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onEntered: appsList.currentIndex = index
                    onClicked: appsTab.launchApp(filteredApps.get(index))
                }
                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 10
                    anchors.rightMargin: 12
                    spacing: 12
                    // Crisp 30x30 App Icon
                    Item {
                        Layout.preferredWidth: 30
                        Layout.preferredHeight: 30
                        Image {
                            id: listAppIcon
                            anchors.fill: parent
                            source: Quickshell.iconPath(model.icon, true)
                            sourceSize: Qt.size(48, 48)
                            fillMode: Image.PreserveAspectFit
                            visible: source.toString() !== "" && status !== Image.Error
                        }
                        Rectangle {
                            visible: !listAppIcon.visible
                            anchors.fill: parent
                            radius: 8
                            color: "#22222A"
                            Text {
                                anchors.centerIn: parent
                                text: "\uf135"
                                color: theme.accent
                                font.pixelSize: 13
                                font.family: theme.iconFont
                            }
                        }
                    }
                    // Bold App Name + Muted Comment Subtitle
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1
                        Text {
                            Layout.fillWidth: true
                            text: model.name
                            color: theme.text
                            font.pixelSize: 12
                            font.bold: true
                            font.family: theme.uiFont
                            elide: Text.ElideRight
                        }
                        Text {
                            Layout.fillWidth: true
                            text: model.comment
                            color: theme.textMuted
                            font.pixelSize: 10
                            font.family: theme.uiFont
                            elide: Text.ElideRight
                        }
                    }
                }
            }
        }
        // Optional Grid Mode (Toggled via Top-Right Grid Icon)
        GridView {
            id: appsGrid
            visible: appsTab.gridViewMode
            Layout.fillWidth: true
            Layout.fillHeight: true
            cellWidth: Math.floor(width / 6)
            cellHeight: 66
            clip: true
            model: filteredApps
            delegate: Item {
                width: appsGrid.cellWidth
                height: appsGrid.cellHeight
                readonly property bool isCur: GridView.isCurrentItem
                Rectangle {
                    anchors.fill: parent; anchors.margins: 3; radius: 10
                    color: isCur ? "#25252C" : (gArea.containsMouse ? "#191920" : "#131317")
                    border.color: isCur ? "#4E4E5A" : "#222228"; border.width: 1
                    MouseArea {
                        id: gArea
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onEntered: appsGrid.currentIndex = index
                        onClicked: appsTab.launchApp(filteredApps.get(index))
                    }
                    Column {
                        anchors.centerIn: parent; spacing: 4; width: parent.width - 10
                        Image {
                            anchors.horizontalCenter: parent.horizontalCenter
                            width: 28; height: 28
                            source: Quickshell.iconPath(model.icon, true)
                            sourceSize: Qt.size(48, 48)
                            fillMode: Image.PreserveAspectFit
                        }
                        Text {
                            width: parent.width
                            horizontalAlignment: Text.AlignHCenter
                            text: model.name
                            color: theme.text; font.pixelSize: 10; font.bold: isCur; font.family: theme.uiFont
                            elide: Text.ElideRight
                        }
                    }
                }
            }
        }
        // Bottom Search Bar ("Search applications...") Matching Noctalia Reference
        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 36
            Layout.maximumHeight: 36
            radius: 10
            color: "#151519"
            border.color: appSearch.activeFocus ? "#585866" : "#26262C"
            border.width: 1
            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 12
                anchors.rightMargin: 10
                spacing: 8
                Text {
                    text: "\uf002"
                    color: theme.textMuted
                    font.pixelSize: 11
                    font.family: theme.iconFont
                }
                TextInput {
                    id: appSearch
                    Layout.fillWidth: true
                    color: theme.text
                    font.pixelSize: 12
                    font.family: theme.uiFont
                    selectionColor: theme.accent
                    selectedTextColor: "#050505"
                    clip: true
                    onTextChanged: appsTab.query = text
                    Keys.onDownPressed: {
                        if (appsTab.gridViewMode)
                            appsGrid.currentIndex = Math.min(filteredApps.count - 1, appsGrid.currentIndex + 6);
                        else
                            appsList.currentIndex = Math.min(filteredApps.count - 1, appsList.currentIndex + 1);
                    }
                    Keys.onUpPressed: {
                        if (appsTab.gridViewMode)
                            appsGrid.currentIndex = Math.max(0, appsGrid.currentIndex - 6);
                        else
                            appsList.currentIndex = Math.max(0, appsList.currentIndex - 1);
                    }
                    Keys.onReturnPressed: {
                        var idx = appsTab.gridViewMode ? appsGrid.currentIndex : appsList.currentIndex;
                        if (filteredApps.count > 0 && idx >= 0 && idx < filteredApps.count) {
                            appsTab.launchApp(filteredApps.get(idx));
                        }
                    }
                    Keys.onEnterPressed: {
                        var idx = appsTab.gridViewMode ? appsGrid.currentIndex : appsList.currentIndex;
                        if (filteredApps.count > 0 && idx >= 0 && idx < filteredApps.count) {
                            appsTab.launchApp(filteredApps.get(idx));
                        }
                    }
                    Text {
                        visible: appSearch.text === ""
                        text: "Search applications..."
                        color: theme.textDim
                        font.pixelSize: 12
                        font.family: theme.uiFont
                        anchors.verticalCenter: parent.verticalCenter
                    }
                }
                Text {
                    visible: appSearch.text !== ""
                    text: "\uf00d"
                    color: theme.textMuted
                    font.pixelSize: 11
                    font.family: theme.iconFont
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: appSearch.text = "" }
                }
            }
        }
    }
}
