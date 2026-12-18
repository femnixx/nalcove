import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io

Item {
    id: shelfTab

    width: parent.width
    height: parent.height

    property var sizeMap: ({})
    property bool zipSelectMode: false
    property var selectedForZip: ({})

    readonly property int selectedZipCount: {
        var c = 0;
        for (var k in selectedForZip) {
            if (selectedForZip[k]) c++;
        }
        return c;
    }

    function baseName(p) { return p ? p.split("/").pop() : ""; }
    function parentDir(p) {
        if (!p) return "/tmp";
        var idx = p.lastIndexOf("/");
        return idx > 0 ? p.substring(0, idx) : "/";
    }
    function isImage(p) {
        if (!p) return false;
        var ext = p.split(".").pop().toLowerCase();
        return ext === "png" || ext === "jpg" || ext === "jpeg" || ext === "webp" || ext === "gif";
    }
    function isZipFile(p) {
        if (!p) return false;
        return p.toLowerCase().endsWith(".zip");
    }
    function formatBytes(bytes) {
        if (!bytes || isNaN(bytes) || bytes <= 0) return "-- KB";
        if (bytes < 1024) return bytes + " B";
        if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + " KB";
        if (bytes < 1024 * 1024 * 1024) return (bytes / (1024 * 1024)).toFixed(1) + " MB";
        return (bytes / (1024 * 1024 * 1024)).toFixed(2) + " GB";
    }

    function refreshSizes() {
        if (!shell.shelfPaths || shell.shelfPaths.length === 0) return;
        var paths = [];
        for (var i = 0; i < shell.shelfPaths.length; i++) {
            paths.push("'" + shell.shelfPaths[i].path.replace(/'/g, "'\\''") + "'");
        }
        sizeProc.running = false;
        sizeProc.command = ["sh", "-c", "for f in " + paths.join(" ") + "; do [ -e \"$f\" ] && printf '%s|%s\\n' \"$f\" \"$(stat -c %s \"$f\")\"; done"];
        sizeProc.running = true;
    }

    Process {
        id: sizeProc
        running: false
        stdout: StdioCollector {
            onStreamFinished: {
                var nextMap = Object.assign({}, shelfTab.sizeMap);
                var lines = text.trim().split(/\r?\n/);
                for (var i = 0; i < lines.length; i++) {
                    var idx = lines[i].lastIndexOf("|");
                    if (idx !== -1) {
                        var p = lines[i].substring(0, idx);
                        var b = parseInt(lines[i].substring(idx + 1), 10);
                        nextMap[p] = shelfTab.formatBytes(b);
                    }
                }
                shelfTab.sizeMap = nextMap;
            }
        }
    }

    Connections {
        target: shell
        function onShelfPathsChanged() {
            shelfTab.refreshSizes();
            if (shell.shelfPaths.length === 0) {
                shelfTab.zipSelectMode = false;
                shelfTab.selectedForZip = ({});
            }
        }
    }

    Component.onCompleted: {
        refreshSizes();
        if (shell.shelfPaths.length > 0) {
            fileList.currentIndex = 0;
            fileList.forceActiveFocus();
        }
    }

    onVisibleChanged: {
        if (visible) {
            refreshSizes();
            if (shell.shelfPaths.length > 0) {
                fileList.currentIndex = 0;
                fileList.forceActiveFocus();
            }
        } else {
            zipSelectMode = false;
            selectedForZip = ({});
        }
    }

    function selectedItem() {
        if (shell.shelfPaths.length === 0) return null;
        var idx = Math.max(0, Math.min(fileList.currentIndex, shell.shelfPaths.length - 1));
        return shell.shelfPaths[idx];
    }

    function toggleZipItem(path) {
        var next = Object.assign({}, selectedForZip);
        if (next[path]) delete next[path];
        else next[path] = true;
        selectedForZip = next;
    }

    function enterZipMode() {
        var initial = ({});
        var cur = selectedItem();
        if (cur && cur.path) initial[cur.path] = true;
        selectedForZip = initial;
        zipSelectMode = true;
    }

    function executeZipSelected() {
        var paths = [];
        for (var k in selectedForZip) {
            if (selectedForZip[k]) paths.push(k);
        }
        if (paths.length === 0) return;

        var stamp = Qt.formatDateTime(new Date(), "yyyyMMdd-hhmmss");
        var outZip = Quickshell.env("HOME") + "/Downloads/NotchShelf-" + stamp + ".zip";
        var qOut = outZip.replace(/'/g, "'\\''");

        var cmds = ["mkdir -p \"$HOME/Downloads\""];
        for (var i = 0; i < paths.length; i++) {
            var p = paths[i];
            var dir = parentDir(p).replace(/'/g, "'\\''");
            var name = baseName(p).replace(/'/g, "'\\''");
            cmds.push("(cd '" + dir + "' && zip -r '" + qOut + "' '" + name + "')");
        }

        zipProc.outPath = outZip;
        zipProc.command = ["sh", "-c", cmds.join(" && ")];
        zipProc.running = true;

        zipSelectMode = false;
        selectedForZip = ({});
    }

    Process {
        id: zipProc
        property string outPath: ""
        running: false
        onExited: (code) => {
            if (code === 0 && outPath !== "") {
                shell.addRawUris(["file://" + outPath]);
                fileList.currentIndex = 0;
            }
        }
    }

    function unzipSelectedFile() {
        var item = selectedItem();
        if (!item || !isZipFile(item.path)) return;
        var dir = parentDir(item.path);
        var stem = baseName(item.path).replace(/\.zip$/i, "");
        var destDir = dir + "/" + stem;

        var qZip = item.path.replace(/'/g, "'\\''");
        var qDest = destDir.replace(/'/g, "'\\''");
        unzipProc.destPath = destDir;
        unzipProc.command = ["sh", "-c", "mkdir -p '" + qDest + "' && unzip -o '" + qZip + "' -d '" + qDest + "'"];
        unzipProc.running = true;
    }

    Process {
        id: unzipProc
        property string destPath: ""
        running: false
        onExited: (code) => {
            if (code === 0 && destPath !== "") {
                shell.addRawUris(["file://" + destPath]);
                fileList.currentIndex = 0;
            }
        }
    }

    function convertSelectedImage(targetExt) {
        var item = selectedItem();
        if (!item || !isImage(item.path)) return;
        var dir = parentDir(item.path);
        var stem = baseName(item.path).replace(/\.[^.]+$/, "");
        var outImg = dir + "/" + stem + "." + targetExt;
        if (outImg === item.path) outImg = dir + "/" + stem + "-converted." + targetExt;

        var qIn = item.path.replace(/'/g, "'\\''");
        var qOut = outImg.replace(/'/g, "'\\''");

        var script =
            "if command -v magick >/dev/null 2>&1; then magick '" + qIn + "' '" + qOut + "'; " +
            "elif command -v convert >/dev/null 2>&1; then convert '" + qIn + "' '" + qOut + "'; " +
            "elif python3 -c 'import PIL' 2>/dev/null; then python3 -c \"from PIL import Image; im=Image.open('" + qIn + "'); im.convert('RGB').save('" + qOut + "') if '" + targetExt + "'=='jpg' else im.save('" + qOut + "')\"; " +
            "elif command -v ffmpeg >/dev/null 2>&1; then ffmpeg -y -i '" + qIn + "' '" + qOut + "' >/dev/null 2>&1; " +
            "else exit 1; fi";

        convertProc.outPath = outImg;
        convertProc.command = ["sh", "-c", script];
        convertProc.running = true;
    }

    Process {
        id: convertProc
        property string outPath: ""
        running: false
        onExited: (code) => {
            if (code === 0 && outPath !== "") {
                shell.addRawUris(["file://" + outPath]);
                fileList.currentIndex = 0;
            }
        }
    }

    function captureRegionToShelf() {
        var outPng = Quickshell.env("HOME") + "/Downloads/Screenshot-" + Qt.formatDateTime(new Date(), "yyyyMMdd-hhmmss") + ".png";
        var qOut = outPng.replace(/'/g, "'\\''");
        captureProc.outPath = outPng;
        captureProc.command = ["sh", "-c", "mkdir -p \"$HOME/Downloads\" && grim -g \"$(slurp)\" '" + qOut + "' && wl-copy < '" + qOut + "'"];
        captureProc.running = true;
    }

    Process {
        id: captureProc
        property string outPath: ""
        running: false
        onExited: (code) => {
            if (code === 0 && outPath !== "") {
                shell.addRawUris(["file://" + outPath]);
                fileList.currentIndex = 0;
            }
        }
    }

    DropArea {
        anchors.fill: parent
        onDropped: (drop) => {
            shell.handleDropEvent(drop);
            fileList.currentIndex = 0;
            fileList.forceActiveFocus();
            drop.accepted = true;
        }
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 18
        anchors.rightMargin: 18
        anchors.topMargin: 10
        anchors.bottomMargin: 16
        spacing: 12

        // ---- Top Pill Toolbar ----
        Row {
            Layout.fillWidth: true
            spacing: 8

            // 1. + Add (Opens default file manager at $HOME)
            Rectangle {
                visible: !shelfTab.zipSelectMode
                width: addRow.implicitWidth + 22
                height: 32
                radius: 16
                color: addHover.hovered ? "#222228" : "#151519"
                border.color: "#28282E"
                border.width: 1

                HoverHandler { id: addHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: Quickshell.execDetached(["xdg-open", Quickshell.env("HOME")]) }
                Row {
                    id: addRow
                    anchors.centerIn: parent
                    spacing: 6
                    Text { text: "\uf067"; color: theme.text; font.pixelSize: 11; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                    Text { text: "Add"; color: theme.text; font.pixelSize: 12; font.bold: true; font.family: theme.uiFont; anchors.verticalCenter: parent.verticalCenter }
                }
            }

            // 2a. Zip Trigger Button (Enters Multi-Select Gallery Mode)
            Rectangle {
                visible: !shelfTab.zipSelectMode
                readonly property bool enabledAction: shell.shelfPaths.length > 0
                width: zipRow.implicitWidth + 22
                height: 32
                radius: 16
                opacity: enabledAction ? 1.0 : 0.45
                color: zipHover.hovered && enabledAction ? "#222228" : "#151519"
                border.color: "#28282E"
                border.width: 1
                HoverHandler { id: zipHover; cursorShape: parent.enabledAction ? Qt.PointingHandCursor : Qt.ArrowCursor }
                TapHandler { enabled: parent.enabledAction; onTapped: shelfTab.enterZipMode() }
                Row {
                    id: zipRow
                    anchors.centerIn: parent
                    spacing: 6
                    Text { text: "\uf187"; color: theme.text; font.pixelSize: 11; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                    Text { text: "Zip"; color: theme.text; font.pixelSize: 12; font.bold: true; font.family: theme.uiFont; anchors.verticalCenter: parent.verticalCenter }
                }
            }

            // 2b. Confirm "Zip (n) items" Pill
            Rectangle {
                visible: shelfTab.zipSelectMode
                readonly property bool canConfirm: shelfTab.selectedZipCount > 0
                width: confirmZipRow.implicitWidth + 24
                height: 32
                radius: 16
                opacity: canConfirm ? 1.0 : 0.45
                color: canConfirm ? theme.accent : "#151519"
                border.color: theme.accent
                border.width: 1
                HoverHandler { cursorShape: parent.canConfirm ? Qt.PointingHandCursor : Qt.ArrowCursor }
                TapHandler { enabled: parent.canConfirm; onTapped: shelfTab.executeZipSelected() }
                Row {
                    id: confirmZipRow
                    anchors.centerIn: parent
                    spacing: 6
                    Text { text: "\uf187"; color: parent.parent.canConfirm ? "#050505" : theme.text; font.pixelSize: 11; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                    Text {
                        text: "Zip (" + shelfTab.selectedZipCount + ") " + (shelfTab.selectedZipCount === 1 ? "item" : "items")
                        color: parent.parent.canConfirm ? "#050505" : theme.text
                        font.pixelSize: 12
                        font.bold: true
                        font.family: theme.uiFont
                        anchors.verticalCenter: parent.verticalCenter
                    }
                }
            }

            // 2c. Cancel Zip Selection Pill
            Rectangle {
                visible: shelfTab.zipSelectMode
                width: cancelZipTxt.implicitWidth + 22
                height: 32
                radius: 16
                color: cancelZipHover.hovered ? "#222228" : "#151519"
                border.color: "#28282E"
                border.width: 1
                HoverHandler { id: cancelZipHover; cursorShape: Qt.PointingHandCursor }
                TapHandler {
                    onTapped: {
                        shelfTab.zipSelectMode = false;
                        shelfTab.selectedForZip = ({});
                    }
                }
                Text {
                    id: cancelZipTxt
                    anchors.centerIn: parent
                    text: "Cancel"
                    color: theme.textMuted
                    font.pixelSize: 12
                    font.bold: true
                    font.family: theme.uiFont
                }
            }

            // 3. Unzip (Enabled only when a .zip file is selected)
            Rectangle {
                visible: !shelfTab.zipSelectMode
                readonly property var sel: shelfTab.selectedItem()
                readonly property bool enabledAction: sel !== null && shelfTab.isZipFile(sel.path)
                width: unzipRow.implicitWidth + 22
                height: 32
                radius: 16
                opacity: enabledAction ? 1.0 : 0.40
                color: unzipHover.hovered && enabledAction ? "#222228" : "#151519"
                border.color: enabledAction ? Qt.rgba(0.66, 0.50, 0.98, 0.45) : "#28282E"
                border.width: 1
                HoverHandler { id: unzipHover; cursorShape: parent.enabledAction ? Qt.PointingHandCursor : Qt.ArrowCursor }
                TapHandler { enabled: parent.enabledAction; onTapped: shelfTab.unzipSelectedFile() }
                Row {
                    id: unzipRow
                    anchors.centerIn: parent
                    spacing: 6
                    Text { text: "\uf07c"; color: theme.text; font.pixelSize: 11; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                    Text { text: "Unzip"; color: theme.text; font.pixelSize: 12; font.bold: true; font.family: theme.uiFont; anchors.verticalCenter: parent.verticalCenter }
                }
            }

            // 4. Convert ▾
            Rectangle {
                id: convertBtn
                visible: !shelfTab.zipSelectMode
                readonly property var sel: shelfTab.selectedItem()
                readonly property bool enabledAction: sel !== null && shelfTab.isImage(sel.path)
                width: convRow.implicitWidth + 22
                height: 32
                radius: 16
                opacity: enabledAction ? 1.0 : 0.40
                color: (convHover.hovered || convertMenu.visible) && enabledAction ? "#222228" : "#151519"
                border.color: convertMenu.visible ? theme.accent : "#28282E"
                border.width: 1
                HoverHandler { id: convHover; cursorShape: parent.enabledAction ? Qt.PointingHandCursor : Qt.ArrowCursor }
                TapHandler { enabled: parent.enabledAction; onTapped: convertMenu.visible ? convertMenu.close() : convertMenu.open() }
                Row {
                    id: convRow
                    anchors.centerIn: parent
                    spacing: 6
                    Text { text: "\uf03e"; color: theme.text; font.pixelSize: 11; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                    Text { text: "Convert"; color: theme.text; font.pixelSize: 12; font.bold: true; font.family: theme.uiFont; anchors.verticalCenter: parent.verticalCenter }
                    Text { text: "\uf0d7"; color: theme.textMuted; font.pixelSize: 9; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                }
                Popup {
                    id: convertMenu
                    y: parent.height + 6
                    width: 120
                    padding: 5
                    background: Rectangle {
                        color: "#15151A"
                        radius: 12
                        border.color: "#2C2C34"
                        border.width: 1
                    }
                    contentItem: Column {
                        spacing: 3
                        Repeater {
                            model: ["png", "jpg", "webp", "gif"]
                            Rectangle {
                                width: 110
                                height: 26
                                radius: 8
                                color: fmtHover.hovered ? theme.chipActiveBg : "transparent"
                                HoverHandler { id: fmtHover; cursorShape: Qt.PointingHandCursor }
                                TapHandler {
                                    onTapped: {
                                        shelfTab.convertSelectedImage(modelData);
                                        convertMenu.close();
                                    }
                                }
                                Text {
                                    anchors.centerIn: parent
                                    text: "To " + modelData.toUpperCase()
                                    color: fmtHover.hovered ? theme.accent : theme.text
                                    font.pixelSize: 11
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                            }
                        }
                    }
                }
            }

            // 5. Capture
            Rectangle {
                visible: !shelfTab.zipSelectMode
                width: capRow.implicitWidth + 22
                height: 32
                radius: 16
                color: capHover.hovered ? "#222228" : "#151519"
                border.color: "#28282E"
                border.width: 1
                HoverHandler { id: capHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: shelfTab.captureRegionToShelf() }
                Row {
                    id: capRow
                    anchors.centerIn: parent
                    spacing: 6
                    Text { text: "\uf125"; color: theme.text; font.pixelSize: 11; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                    Text { text: "Capture"; color: theme.text; font.pixelSize: 12; font.bold: true; font.family: theme.uiFont; anchors.verticalCenter: parent.verticalCenter }
                }
            }

            // 6. Clear
            Rectangle {
                visible: !shelfTab.zipSelectMode
                readonly property bool enabledAction: shell.shelfPaths.length > 0
                width: clearTxt.implicitWidth + 24
                height: 32
                radius: 16
                opacity: enabledAction ? 1.0 : 0.45
                color: clearHover.hovered && enabledAction ? "#2A181D" : "#151519"
                border.color: "#28282E"
                border.width: 1
                HoverHandler { id: clearHover; cursorShape: parent.enabledAction ? Qt.PointingHandCursor : Qt.ArrowCursor }
                TapHandler { enabled: parent.enabledAction; onTapped: shell.clearShelf() }
                Text {
                    id: clearTxt
                    anchors.centerIn: parent
                    text: "Clear"
                    color: clearHover.hovered && enabledAction ? "#F87171" : theme.text
                    font.pixelSize: 12
                    font.bold: true
                    font.family: theme.uiFont
                }
            }
        }

        // ---- Empty State Prompt ----
        Rectangle {
            visible: shell.shelfPaths.length === 0
            Layout.fillWidth: true
            Layout.fillHeight: true
            radius: 16
            color: "#0E0E11"
            border.color: "#1F1F24"
            border.width: 1
            Row {
                anchors.centerIn: parent
                spacing: 10
                Text { text: "\uf07c"; color: theme.accent; font.pixelSize: 18; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                Text {
                    text: "Drop files here, click + Add to open Files, or Capture a screenshot"
                    color: theme.textMuted
                    font.pixelSize: 12
                    font.family: theme.uiFont
                    anchors.verticalCenter: parent.verticalCenter
                }
            }
        }

        // ---- Horizontal Staged File Cards ----
        ListView {
            id: fileList
            visible: shell.shelfPaths.length > 0
            Layout.fillWidth: true
            Layout.fillHeight: true
            orientation: ListView.Horizontal
            spacing: 12
            clip: true
            interactive: true
            flickableDirection: Flickable.HorizontalFlick
            boundsBehavior: Flickable.StopAtBounds
            highlightFollowsCurrentItem: true
            highlightMoveDuration: 150
            currentIndex: 0
            model: shell.shelfPaths
            WheelHandler {
                acceptedDevices: WheelHandler.Mouse | WheelHandler.TouchPad
                onWheel: (event) => {
                    var delta = event.angleDelta.y !== 0 ? event.angleDelta.y : event.angleDelta.x;
                    var maxScroll = Math.max(0, fileList.contentWidth - fileList.width);
                    fileList.contentX = Math.max(0, Math.min(maxScroll, fileList.contentX - delta * 0.8));
                    event.accepted = true;
                }
            }
            Keys.onPressed: (event) => {
                if (fileList.count === 0) return;
                if (event.key === Qt.Key_Left) {
                    fileList.currentIndex = Math.max(0, fileList.currentIndex - 1);
                    event.accepted = true;
                } else if (event.key === Qt.Key_Right) {
                    fileList.currentIndex = Math.min(fileList.count - 1, fileList.currentIndex + 1);
                    event.accepted = true;
                } else if (event.key === Qt.Key_Space && shelfTab.zipSelectMode) {
                    var item = shell.shelfPaths[fileList.currentIndex];
                    if (item && item.path) shelfTab.toggleZipItem(item.path);
                    event.accepted = true;
                } else if (event.key === Qt.Key_Delete || event.key === Qt.Key_Backspace) {
                    var delIdx = fileList.currentIndex;
                    shell.removeShelfItem(delIdx);
                    fileList.currentIndex = Math.min(delIdx, Math.max(0, fileList.count - 1));
                    event.accepted = true;
                } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
                    if (shelfTab.zipSelectMode) {
                        shelfTab.executeZipSelected();
                    } else {
                        var cur = shell.shelfPaths[fileList.currentIndex];
                        if (cur && cur.path) Quickshell.execDetached(["xdg-open", cur.path]);
                    }
                    event.accepted = true;
                }
            }
            delegate: Item {
                width: 146
                height: Math.min(168, fileList.height)
                readonly property bool isSelected: ListView.isCurrentItem
                readonly property string itemPath: modelData.path || ""
                readonly property string itemUri: modelData.uri || ("file://" + itemPath)
                readonly property string itemSize: shelfTab.sizeMap[itemPath] || "-- KB"
                readonly property bool isCheckedForZip: shelfTab.zipSelectMode && !!shelfTab.selectedForZip[itemPath]
                Item {
                    id: dragProxy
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
                HoverHandler { id: cardHover; cursorShape: Qt.PointingHandCursor }
                TapHandler {
                    onTapped: {
                        fileList.currentIndex = index;
                        fileList.forceActiveFocus();
                        if (shelfTab.zipSelectMode) {
                            shelfTab.toggleZipItem(itemPath);
                        }
                    }
                    onDoubleTapped: {
                        if (!shelfTab.zipSelectMode) {
                            Quickshell.execDetached(["xdg-open", itemPath]);
                        }
                    }
                }
                DragHandler {
                    enabled: !shelfTab.zipSelectMode
                    target: null
                    yAxis.enabled: true
                    xAxis.enabled: false
                    dragThreshold: 16
                    onActiveChanged: {
                        if (active) {
                            fileList.currentIndex = index;
                            fileList.interactive = false;
                            dragProxy.Drag.active = true;
                        } else {
                            dragProxy.Drag.active = false;
                            fileList.interactive = true;
                        }
                    }
                }
                Rectangle {
                    anchors.fill: parent
                    radius: 16
                    color: isCheckedForZip ? "#241E36"
                    : (isSelected ? "#1D1A26" : (cardHover.hovered ? "#19191E" : "#131317"))
                    border.color: (isCheckedForZip || isSelected) ? theme.accent : "#222228"
                    border.width: (isCheckedForZip || isSelected) ? 2 : 1
                    Rectangle {
                        id: thumbBox
                        anchors.top: parent.top
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.topMargin: 10
                        anchors.leftMargin: 10
                        anchors.rightMargin: 10
                        height: 92
                        radius: 10
                        color: "#0B0B0E"
                        border.color: "#1E1E24"
                        border.width: 1
                        clip: true
                        Image {
                            anchors.fill: parent
                            source: shelfTab.isImage(itemPath) ? itemUri : ""
                            asynchronous: true
                            sourceSize: Qt.size(160, 120)
                            fillMode: Image.PreserveAspectCrop
                            visible: shelfTab.isImage(itemPath)
                        }
                        Text {
                            visible: !shelfTab.isImage(itemPath)
                            anchors.centerIn: parent
                            text: shelfTab.isZipFile(itemPath) ? "\uf187" : "\uf016"
                            color: theme.accent
                            font.pixelSize: 28
                            font.family: theme.iconFont
                        }
                    }
                    Text {
                        id: filenameText
                        text: shelfTab.baseName(itemPath)
                        anchors.top: thumbBox.bottom
                        anchors.topMargin: 9
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.leftMargin: 10
                        anchors.rightMargin: 10
                        horizontalAlignment: Text.AlignHCenter
                        color: "#F2F2F7"
                        font.pixelSize: 12
                        font.bold: true
                        font.family: theme.uiFont
                        elide: Text.ElideRight
                        maximumLineCount: 1
                    }
                    Text {
                        text: itemSize
                        anchors.top: filenameText.bottom
                        anchors.topMargin: 2
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.leftMargin: 10
                        anchors.rightMargin: 10
                        horizontalAlignment: Text.AlignHCenter
                        color: "#8E8E98"
                        font.pixelSize: 11
                        font.family: theme.uiFont
                        elide: Text.ElideRight
                        maximumLineCount: 1
                    }
                    Rectangle {
                        visible: shelfTab.zipSelectMode
                        width: 20
                        height: 20
                        radius: 10
                        anchors.top: parent.top
                        anchors.right: parent.right
                        anchors.topMargin: 6
                        anchors.rightMargin: 6
                        color: isCheckedForZip ? theme.accent : "#18181E"
                        border.color: isCheckedForZip ? theme.accent : "#555560"
                        border.width: 1
                        Text {
                            visible: isCheckedForZip
                            anchors.centerIn: parent
                            text: "\uf00c"
                            color: "#050505"
                            font.pixelSize: 10
                            font.family: theme.iconFont
                        }
                    }
                    Rectangle {
                        visible: !shelfTab.zipSelectMode && (cardHover.hovered || isSelected)
                        width: 18
                        height: 18
                        radius: 9
                        color: "#2A161B"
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
                            font.pixelSize: 9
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
