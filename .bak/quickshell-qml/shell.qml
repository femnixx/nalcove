import Quickshell
import Quickshell._Window
import Quickshell.Wayland._WlrLayerShell
import Quickshell.Services.Mpris
import Quickshell.Services.Pipewire
import Quickshell.Services.Notifications
import Quickshell.Services.SystemTray
import Quickshell.Io
import QtQuick
import QtQuick.Layouts
import "./"

ShellRoot {
    id: shell

    property bool testModeOffset: false
    // Renamed from `state` to `notchState` so it never collides with Item.state
    // 0 = collapsed pill, 1 = hover peek, 2 = expanded hub
    property int notchState: 0
    property string currentTab: "Home"
    property string currentWallpaper: ""
    property bool bluetoothPowered: false
    property string lastOpenedTab: "Home"
    property bool wallpaperSync: false
    property bool launchOnLogin: false
    property int pairedDeviceRevision: 0
    property var btPairedDevices: []
    property var btAvailableDevices: []
    property string btStatusMsg: ""

    function setWallpaper(imgPath) {
        if (!imgPath || imgPath === shell.currentWallpaper) return;

        wallpaperLayer.applyWallpaper(imgPath);
        shell.currentWallpaper = imgPath;

        Quickshell.execDetached(["mkdir", "-p", Quickshell.env("HOME") + "/.config/notch-niri"]);
        startupWallFile.setText(JSON.stringify({ wallpaper: imgPath }));
    }

    function setBluetoothPowered(enabled) {
        if (shell.bluetoothPowered === enabled) return;
        shell.bluetoothPowered = enabled;
        if (enabled) {
            Quickshell.execDetached(["sh", "-c", "rfkill unblock bluetooth; bluetoothctl power on"]);
        } else {
            Quickshell.execDetached(["bluetoothctl", "power", "off"]);
        }
        shell.refreshBluetoothState();
    }

    function refreshBluetoothState() {
        bluetoothStateProc.running = false;
        bluetoothStateProc.running = true;
    }
    property bool userSelected: false
    property bool dragOver: false
    property bool dragOpened: false

    // ---- Notification System ----
    property bool dndEnabled: false
    property var notifHistory: []
    property var activeToast: null

    property string toastMsg: ""
    property string toastIcon: ""
    property bool toastVisible: false

    function showToast(msg, icon) {
        shell.toastMsg = msg;
        shell.toastIcon = icon;
        shell.toastVisible = true;
        toastHideTimer.restart();
    }

    function pushNotification(appName, summary, body, urgency) {
        var entry = {
            id: String(Date.now()) + "_" + Math.floor(Math.random() * 1000),
            appName: appName || "System",
            summary: summary || "Notification",
            body: body || "",
            urgency: urgency !== undefined ? urgency : 1,
            timestamp: Date.now()
        };
        var next = [entry].concat(shell.notifHistory);
        if (next.length > 100) next = next.slice(0, 100);
        shell.notifHistory = next;

        if (!shell.dndEnabled) {
            shell.activeToast = entry;
            toastTimer.restart();
        }
    }

    function dismissNotification(notifId) {
        shell.notifHistory = shell.notifHistory.filter(function(n) { return n.id !== notifId; });
    }

    function dismissAppNotifications(appName) {
        shell.notifHistory = shell.notifHistory.filter(function(n) { return n.appName !== appName; });
    }

    function clearAllNotifications() {
        shell.notifHistory = [];
    }

    Timer {
        id: toastTimer
        interval: 4500
        repeat: false
        onTriggered: shell.activeToast = null
    }

    Timer {
        id: toastHideTimer
        interval: 2500
        repeat: false
        onTriggered: shell.toastVisible = false
    }

    // ---- Smart Active Media Player (ignores WhatsApp/browser stubs, prefers playing, then oldest first-seen) ----
    property var playerFirstSeen: ({})
    property int playerSeqCounter: 0

    // Periodically record first-seen order for each MPRIS identity (separate from activeMediaPlayer to avoid binding loops)
    Timer {
        id: mediaPlayerOrderTimer
        interval: 1500
        repeat: true
        running: shell.notchState === 2
        onTriggered: {
            var list = Mpris.players.values;
            if (!list || list.length === 0) return;
            var seen = Object.assign({}, shell.playerFirstSeen);
            var changed = false;
            for (var i = 0; i < list.length; i++) {
                var id = list[i].identity || ("player" + i);
                if (!(id in seen)) {
                    seen[id] = ++shell.playerSeqCounter;
                    changed = true;
                }
            }
            if (changed) shell.playerFirstSeen = seen;
        }
    }

    readonly property var activeMediaPlayer: {
        var list = Mpris.players.values;
        if (!list || list.length === 0) return null;

        var isStub = function(p) {
            var ident = (p.identity || "").toLowerCase();
            var title = p.trackTitle || "";
            var stubs = ["whatsapp", "telegram", "discord", "signal", "slack", "teams", "zoom"];
            for (var s = 0; s < stubs.length; s++) {
                if (ident.indexOf(stubs[s]) !== -1) return true;
            }
            return title === "";
        };

        var realPlayers = [];
        var stubPlayers = [];
        for (var i = 0; i < list.length; i++) {
            if (isStub(list[i])) stubPlayers.push(list[i]);
            else realPlayers.push(list[i]);
        }

        // Only fall back to stubs when there are no real media players at all
        var candidates = realPlayers.length > 0 ? realPlayers : stubPlayers;

        var best = null;
        var bestScore = -1;
        for (var i = 0; i < candidates.length; i++) {
            var p = candidates[i];
            var score = 0;
            if (p.isPlaying) score += 10000;                      // actively playing wins
            var seq = shell.playerFirstSeen[p.identity || ("player" + i)] || 999999;
            score += (100000 - seq);                              // older first-seen = higher score (primary player stays)
            if (score > bestScore) {
                bestScore = score;
                best = p;
            }
        }
        return best;
    }

    Theme { id: theme }

    IpcHandler {
        id: ipcHandler
        enabled: true
        target: "notch"
        function open() { shell.open(); }
        function collapse() { shell.collapse(); }
        function peek() { shell.peek(); }
        function lock() { shell.lockSession(); }
    }

    FileView {
        id: shelfFile
        path: theme.shelfPath
        blockWrites: false
    }

    FileView {
        id: calendarFile
        path: shell.calendarPath
        blockWrites: false
        onLoaded: {
            var raw = text().trim();
            if (raw !== "") {
                try { shell.calendarEvents = JSON.parse(raw); } catch (e) { shell.calendarEvents = ({}); }
            }
        }
    }

    FileView {
        id: startupWallFile
        path: Quickshell.env("HOME") + "/.config/notch-niri/wallpaper.json"
        blockWrites: false
        onLoaded: {
            try {
                var obj = JSON.parse(text());
                if (obj && obj.wallpaper) {
                    shell.currentWallpaper = obj.wallpaper;
                    wallpaperLayer.applyWallpaper(obj.wallpaper);
                }
            } catch (e) {}
        }
    }

    property var shelfPaths: []

    property string calendarPath: Quickshell.env("HOME") + "/.local/share/glossy-notch-events.json"
    property var calendarEvents: ({})
    property string selectedCalendarDate: Qt.formatDate(new Date(), "yyyy-MM-dd")
    property string focusedReminderId: ""

    Component.onCompleted: {
        shell.loadShelf();
        shell.ensureShelfDir();
        shell.initBluetoothState();
        bluetoothRefreshTimer.running = true;
        syncAnim()
    }

    function initBluetoothState() {
        bluetoothStateProc.running = false;
        bluetoothStateProc.running = true;
    }

    Timer {
        id: bluetoothRefreshTimer
        interval: 5000
        repeat: true
        running: false
        onTriggered: shell.initBluetoothState()
    }

    Process {
        id: bluetoothStateProc
        running: false
        command: [
            "sh", "-c",
            "printf 'POWER\\n'; bluetoothctl show | awk '/Powered:/ {print $2; exit}'; " +
            "printf 'PAIRED\\n'; bluetoothctl devices Paired | while read -r _ mac name; do " +
            "info=$(bluetoothctl info \"$mac\"); " +
            "conn=$(printf '%s\\n' \"$info\" | awk '/Connected:/ {print $2; exit}'); " +
            "bat=$(printf '%s\\n' \"$info\" | sed -n 's/.*Battery Percentage:.*(\\([0-9]*\\)).*/\\1/p' | head -n1); " +
            "printf '%s|%s|%s|%s\\n' \"$mac\" \"$name\" \"$conn\" \"$bat\"; done; " +
            "printf 'ALL\\n'; bluetoothctl devices | while read -r _ mac name; do printf '%s|%s\\n' \"$mac\" \"$name\"; done"
        ]
        stdout: StdioCollector {
            onStreamFinished: {
                var sections = text.split(/\n(?=POWER|PAIRED|ALL)/);
                var pwr = "yes", pairedRaw = "", allRaw = "";

                for (var s = 0; s < sections.length; s++) {
                    var sec = sections[s];
                    if (sec.startsWith("POWER\n")) pwr = sec.substring(6).trim();
                    else if (sec.startsWith("PAIRED\n")) pairedRaw = sec.substring(7).trim();
                    else if (sec.startsWith("ALL\n")) allRaw = sec.substring(4).trim();
                }

                shell.bluetoothPowered = (pwr === "yes");

                var pairedList = [];
                var pairedMacs = {};
                if (pairedRaw !== "") {
                    var pLines = pairedRaw.split(/\r?\n/);
                    for (var i = 0; i < pLines.length; i++) {
                        var parts = pLines[i].split("|");
                        if (parts.length < 2) continue;
                        var mac = parts[0].trim();
                        var devName = parts[1].trim() || mac;
                        var isConn = (parts[2] || "").trim() === "yes";
                        var batPct = parseInt((parts[3] || "").trim(), 10);

                        pairedMacs[mac] = true;
                        pairedList.push({
                            mac: mac,
                            devName: devName,
                            connected: isConn,
                            battery: isNaN(batPct) ? -1 : batPct
                        });
                    }
                }
                shell.btPairedDevices = pairedList;

                var availableList = [];
                if (allRaw !== "") {
                    var aLines = allRaw.split(/\r?\n/);
                    for (var j = 0; j < aLines.length; j++) {
                        var aParts = aLines[j].split("|");
                        if (aParts.length < 2) continue;
                        var aMac = aParts[0].trim();
                        var aName = aParts[1].trim();
                        if (!pairedMacs[aMac] && aName !== "" && aName !== aMac.replace(/:/g, "-")) {
                            availableList.push({ mac: aMac, devName: aName });
                        }
                    }
                }
                shell.btAvailableDevices = availableList;
                shell.pairedDeviceRevision++;
            }
        }
        stderr: StdioCollector {
            onStreamFinished: {
                if (text && text.trim().length > 0) {
                    console.warn("[shell] bluetoothStateProc stderr: " + text);
                }
            }
        }
    }

    function loadShelf() {
        var txt = shelfFile.text();
        if (txt && txt.trim().length > 0) {
            try { shelfPaths = JSON.parse(txt); } catch (e) { shelfPaths = []; }
        }
        console.debug("[notch-shelf] loadShelf: count=" + shelfPaths.length + " path=" + theme.shelfPath);
    }

    function saveShelf() {
        shelfFile.setText(JSON.stringify(shelfPaths));
        console.debug("[notch-shelf] saveShelf: count=" + shelfPaths.length);
    }

    function ensureShelfDir() {
        var p = Qt.createQmlObject('import Quickshell.Io; Process {}', shell);
        var dir = theme.shelfPath.lastIndexOf("/") > -1 ? theme.shelfPath.substring(0, theme.shelfPath.lastIndexOf("/")) : ".";
        p.command = ["sh", ["-c", "mkdir -p \"" + dir + "\""]];
        p.startDetached();
    }

    function exec(cmd, args) {
        var p = Qt.createQmlObject('import Quickshell.Io; Process {}', shell);
        p.command = [cmd].concat(args);
        p.startDetached();
    }

    function handleDropEvent(drop) {
        var rawList = [];
        if (drop.urls && drop.urls.length > 0) {
            for (var i = 0; i < drop.urls.length; i++) {
                rawList.push(drop.urls[i].toString());
            }
        } else {
            var txt = "";
            if (drop.getDataAsString) txt = drop.getDataAsString("text/uri-list") || "";
            if (!txt && drop.text) txt = drop.text;
            var lines = txt.split(/\r?\n/);
            for (var j = 0; j < lines.length; j++) {
                var line = lines[j].trim();
                if (line !== "" && !line.startsWith("#")) rawList.push(line);
            }
        }
        if (rawList.length > 0) {
            addRawUris(rawList);
            openShelf();
        }
    }

    function addRawUris(uriList) {
        var added = false;
        for (var i = 0; i < uriList.length; i++) {
            var u = uriList[i].toString().trim();
            if (u === "") continue;
            var localPath = u.startsWith("file://") ? decodeURIComponent(u.substring(7)) : u;
            var canonicalUri = u.startsWith("file://") ? u : ("file://" + localPath);

            var exists = false;
            for (var k = 0; k < shelfPaths.length; k++) {
                if (shelfPaths[k].path === localPath) { exists = true; break; }
            }
            if (!exists) {
                shelfPaths.unshift({ path: localPath, uri: canonicalUri });
                added = true;
            }
        }
        if (added) {
            saveShelf();
            shelfPaths = shelfPaths.slice();
        }
    }

    function removeShelfItem(index) {
        var removed = shelfPaths.splice(index, 1);
        saveShelf();
        shelfPaths = shelfPaths.slice();
        console.debug("[notch-shelf] removeShelfItem: removed=" + (removed && removed[0] ? removed[0].path : index) + " count=" + shelfPaths.length);
    }

    function clearShelf() {
        shelfPaths = [];
        saveShelf();
        console.debug("[notch-shelf] clearShelf: cleared");
    }

    function saveCalendarEvents(nextMap) {
        shell.calendarEvents = nextMap;
        Quickshell.execDetached(["mkdir", "-p", Quickshell.env("HOME") + "/.local/share"]);
        calendarFile.setText(JSON.stringify(nextMap));
    }

    function refreshCalendarEvents() {
        calendarFile.reload();
    }

    function openCalendarReminder(dateStr, reminderId) {
        shell.selectedCalendarDate = dateStr || Qt.formatDate(new Date(), "yyyy-MM-dd");
        shell.focusedReminderId = reminderId || "";
        shell.notchState = 2;
        shell.currentTab = "Calendar";
        shell.userSelected = true;
        syncAnim()
    }

    SystemClock {
        id: clock
        enabled: true
        precision: SystemClock.Minutes
    }

    readonly property bool playing: {
        var v = Mpris.players.values;
        if (!v) return false;
        for (var i = 0; i < v.length; i++) {
            if (v[i].isPlaying) return true;
        }
        return false;
    }

    // Native Noctalia-Style Background Layer with Smooth Animated Transition
    WlrLayershell {
        id: wallpaperLayer
        layer: WlrLayer.Background
        namespace: "notch-wallpaper"
        exclusionMode: ExclusionMode.Ignore
        mask: Region {}
        anchors { left: true; right: true; top: true; bottom: true }
        visible: shell.currentWallpaper !== ""

        property string currentSource: ""

        // Outgoing previous wallpaper fading out smoothly
        Image {
            id: prevWallImg
            anchors.fill: parent
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            smooth: true
            sourceSize: Qt.size(Screen.width, Screen.height)
            opacity: 0.0
            visible: opacity > 0.01

            NumberAnimation {
                id: wallFadeAnim
                target: prevWallImg
                property: "opacity"
                from: 1.0
                to: 0.0
                duration: 600
                easing.type: Easing.OutCubic
            }
        }

        // Incoming new wallpaper
        Image {
            id: nextWallImg
            anchors.fill: parent
            source: wallpaperLayer.currentSource
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            smooth: true
            sourceSize: Qt.size(Screen.width, Screen.height)
            opacity: 0.0
            scale: (prevWallImg && wallFadeAnim && wallFadeAnim.running) ? 1.05 : 1.0
            Behavior on scale { NumberAnimation { duration: 700; easing.type: Easing.OutBack } }
            NumberAnimation {
                id: wallFadeInAnim
                target: nextWallImg
                property: "opacity"
                from: 0.0
                to: 1.0
                duration: 700
                easing.type: Easing.OutCubic
            }
        }

        function applyWallpaper(newPath) {
            if (!newPath || newPath === wallpaperLayer.currentSource) return;

            var hasPrev = wallpaperLayer.currentSource !== "";
            if (hasPrev) {
                prevWallImg.source = wallpaperLayer.currentSource;
                prevWallImg.opacity = 1.0;
                wallFadeAnim.restart();
            }
            wallpaperLayer.currentSource = "file://" + newPath;
            wallFadeInAnim.restart();
        }
    }

    // Always-on D-Bus Notification Daemon (Runs even when NotifsTab is closed)
    NotificationServer {
        id: globalNotifServer
        keepOnReload: false
        onNotification: (notification) => {
            notification.tracked = true;
            shell.pushNotification(notification.appName, notification.summary, notification.body, notification.urgency);
        }
    }

    // Top-Right Floating Toast Popup
    WlrLayershell {
        id: toastLayer
        layer: WlrLayer.Overlay
        namespace: "notch-toast"
        exclusionMode: ExclusionMode.Ignore
        color: "transparent"
        anchors { top: true; right: true }
        margins.top: 14
        margins.right: 16
        implicitWidth: 360
        implicitHeight: toastCard.implicitHeight + 10
        visible: shell.activeToast !== null

        Rectangle {
            id: toastCard
            width: 350
            implicitHeight: toastCol.implicitHeight + 22
            radius: 18
            color: "#17171B"
            border.color: "#3A3445"
            border.width: 1



            HoverHandler { cursorShape: Qt.PointingHandCursor }
            TapHandler {
                onTapped: {
                    shell.activeToast = null;
                    shell.open();
                    shell.selectTab("Notifs");
                }
            }

            ColumnLayout {
                id: toastCol
                anchors.top: parent.top
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.margins: 12
                spacing: 8

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10

                    Rectangle {
                        width: 28; height: 28; radius: 8
                        color: "#26222E"
                        border.color: "#3B3347"
                        border.width: 1
                        Text {
                            anchors.centerIn: parent
                            text: "\uf0f3"
                            color: theme.accent
                            font.pixelSize: 11
                            font.family: theme.iconFont
                        }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1

                        Text {
                            Layout.fillWidth: true
                            text: shell.activeToast ? (shell.activeToast.appName || "System") : ""
                            color: theme.text
                            font.pixelSize: 11
                            font.bold: true
                            font.family: theme.uiFont
                            elide: Text.ElideRight
                        }

                        Text {
                            text: "Just now"
                            color: theme.textDim
                            font.pixelSize: 9
                            font.family: theme.uiFont
                        }
                    }

                    Rectangle {
                        width: 20; height: 20; radius: 10
                        color: closeToastHover.hovered ? "#352126" : "transparent"
                        border.color: closeToastHover.hovered ? "#6B343C" : "transparent"
                        border.width: 1
                        HoverHandler { id: closeToastHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: shell.activeToast = null }
                        Text {
                            anchors.centerIn: parent
                            text: "\uf00d"
                            color: closeToastHover.hovered ? "#F87171" : theme.textMuted
                            font.pixelSize: 9
                            font.family: theme.iconFont
                        }
                    }
                }

                Text {
                    Layout.fillWidth: true
                    text: shell.activeToast ? (shell.activeToast.summary || "Notification") : ""
                    color: theme.text
                    font.pixelSize: 12
                    font.bold: true
                    font.family: theme.uiFont
                    wrapMode: Text.WordWrap
                    maximumLineCount: 2
                    elide: Text.ElideRight
                }

                Text {
                    visible: shell.activeToast && (shell.activeToast.body || "") !== ""
                    Layout.fillWidth: true
                    text: shell.activeToast ? (shell.activeToast.body || "") : ""
                    color: theme.textMuted
                    font.pixelSize: 10
                    font.family: theme.uiFont
                    wrapMode: Text.WordWrap
                    maximumLineCount: 3
                    elide: Text.ElideRight
                }
            }
        }
    }

    // Top-Right Volume/Brightness/Screenshot Toast Popup
    WlrLayershell {
        id: toastLayer2
        layer: WlrLayer.Overlay
        namespace: "notch-toast2"
        exclusionMode: ExclusionMode.Ignore
        color: "transparent"
        anchors { top: true; right: true }
        margins.top: 78
        margins.right: 16
        implicitWidth: 340
        implicitHeight: toastCard2.implicitHeight + 10
        visible: shell.toastVisible

        Rectangle {
            id: toastCard2
            width: 330
            implicitHeight: toastCol2.implicitHeight + 20
            radius: 14
            color: "#17171B"
            border.color: "#3A3445"
            border.width: 1

            ColumnLayout {
                id: toastCol2
                anchors.top: parent.top
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.margins: 12
                spacing: 8

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10

                    Rectangle {
                        width: 30; height: 30; radius: 8
                        color: "#26222E"
                        border.color: "#3B3347"
                        border.width: 1
                        Text {
                            anchors.centerIn: parent
                            text: shell.toastIcon
                            color: theme.accent
                            font.pixelSize: 13
                            font.family: theme.iconFont
                        }
                    }

                    Text {
                        Layout.fillWidth: true
                        text: shell.toastMsg
                        color: theme.text
                        font.pixelSize: 12
                        font.bold: true
                        font.family: theme.uiFont
                        wrapMode: Text.WordWrap
                        elide: Text.ElideRight
                    }
                }
            }
        }
    }

    WlrLayershell {
        id: panel
        layer: WlrLayer.Top
        namespace: "notch"
        exclusionMode: ExclusionMode.Ignore
        color: "transparent"
        aboveWindows: true
        // Keep static so Niri never drops pointer/click events during state transitions!
        focusable: true
        keyboardFocus: WlrKeyboardFocus.OnDemand
        anchors { left: true; right: true; top: true }
        exclusiveZone: 0
        // Keep Wayland surface height STATIC so animations never flood Niri with configure events!
        implicitHeight: theme.expandedH + 220

        mask: Region { item: (tabLoader.item && tabLoader.item.dropdownOpen) ? panel : notchContainer }

            Item {
                id: notchContainer
                focus: true
                anchors.top: parent.top
            anchors.horizontalCenter: parent.horizontalCenter
            // Size via proxy props (_animW/_animH), assigned directly by syncAnim()
            // (continuous animations on width/height spin the CPU in this layershell).
            property real _animW: 290
            property real _animH: 38
            width: _animW
            height: _animH

            NotchShape {
                id: notchBg
                anchors.fill: parent
                radius: shell.notchState === 2 ? theme.radiusExpanded
                      : shell.notchState === 1 ? 20
                      : theme.pillH / 2
            }

            // ---- Hover & Tap Interaction (States 0 & 1) ----
            // HoverHandler stays true even when hovering child cards/buttons (zero flicker!)
            HoverHandler {
                id: containerHoverHandler
                enabled: shell.notchState < 2
                onHoveredChanged: {
                    if (hovered) {
                        collapseGrace.stop();
                        if (shell.notchState === 0) shell.peek();
                    } else {
                        if (shell.notchState === 1 && !peek.peekLocked && !peek.isInteracting) {
                            collapseGrace.start();
                        }
                    }
                }
            }

            // TapHandler fires only on clean clicks and never blocks ListView drag-scrolling
            TapHandler {
                id: containerTapHandler
                enabled: shell.notchState < 2
                onTapped: {
                    collapseGrace.stop();
                    shell.open();
                }
            }

            // Container-level DropArea: catches file drags on empty space in states 0 & 1.
            // Declared before pills so pill/peek DropAreas on top catch drops on them first.
            DropArea {
                id: containerDropArea
                anchors.fill: parent
                enabled: shell.notchState < 2
                visible: shell.notchState < 2
                onEntered: {
                    collapseGrace.stop();
                    if (shell.notchState === 0) shell.peek();
                }
                onDropped: (event) => {
                    console.debug("[notch-shelf] containerDropArea onDropped");
                    shell.handleDropEvent(event);
                    event.accepted = true;
                }
            }

            // State 2: click anywhere on empty space to collapse.
            // Declared before header/tabLoader so those catch their own clicks first.
            MouseArea {
                id: containerCollapse
                anchors.fill: parent
                enabled: shell.notchState === 2
                visible: shell.notchState === 2
                onClicked: shell.collapse()
            }

            // ---- Collapsed live pill (State 0 only) ----
            LivePill {
                id: pill
                anchors.top: parent.top
                anchors.horizontalCenter: parent.horizontalCenter
                width: theme.pillW
                height: theme.pillH
                visible: shell.notchState === 0
                onDragOver: shell.dragOver = true
            }

            // ---- Hover peek content (State 1 only) ----
            PeekPill {
                id: peek
                activeWorkspace: pill.activeWorkspace
                anchors.fill: parent
                visible: shell.notchState === 1
            }

            // ---- NotchX header bar (State 2 only) ----
            NotchXHeader {
                id: header
                z: 5
                anchors.top: parent.top
                anchors.left: parent.left
                anchors.right: parent.right
                height: moreExpanded ? 90 : 44
                visible: shell.notchState === 2
                onCollapse: shell.collapse()
            }

            // ---- Expanded tab views (State 2 only) ----
            Loader {
                id: tabLoader
                z: 2
                anchors.top: header.bottom
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                visible: shell.notchState === 2
                active: shell.notchState === 2
                sourceComponent: shell.currentTab === "Home"      ? homeComp
                           : shell.currentTab === "Media"     ? mediaComp
                           : shell.currentTab === "Shelf"     ? shelfComp
                           : shell.currentTab === "Notes"     ? notesComp
                           : shell.currentTab === "Calendar"  ? calendarComp
                           : shell.currentTab === "Clipboard" ? clipboardComp
                           : shell.currentTab === "Audio"     ? audioComp
                           : shell.currentTab === "Timer"     ? timerComp
                           : shell.currentTab === "Network"   ? connectComp
                           : shell.currentTab === "Power"     ? powerComp
                           : shell.currentTab === "Bluetooth" ? bluetoothComp
                           : shell.currentTab === "Notifs"    ? notifsComp
                           : shell.currentTab === "Apps"      ? appsComp
                           : shell.currentTab === "Wallpaper" ? wallpaperComp
                           : shell.currentTab === "Weather"   ? weatherComp
                           : shell.currentTab === "System"    ? systemComp
                           : (shell.currentTab === "Monitor" || shell.currentTab === "Settings") ? null
                           : homeComp
            }

            // MonitorTab - lazy loaded only when the Monitor tab is selected
             Loader {
                 id: monitorLoader
                 anchors.top: header.bottom
                 anchors.left: parent.left
                 anchors.right: parent.right
                 anchors.bottom: parent.bottom
                 visible: shell.notchState === 2 && shell.currentTab === "Monitor"
                 active: shell.notchState === 2 && shell.currentTab === "Monitor"
                 source: "MonitorTab.qml"
             }

             // SettingsTab - lazy loaded only when the Settings tab is selected
             Loader {
                 id: settingsLoader
                 anchors.top: header.bottom
                 anchors.left: parent.left
                 anchors.right: parent.right
                 anchors.bottom: parent.bottom
                 visible: shell.notchState === 2 && shell.currentTab === "Settings"
                 active: shell.notchState === 2 && shell.currentTab === "Settings"
                 source: "SettingsTab.qml"
             }


             Keys.onPressed: (event) => {
                if (event.key === Qt.Key_Escape && shell.notchState === 2) {
                    shell.collapse();
                    event.accepted = true;
                } else if (event.key === Qt.Key_F12) {
                    shell.notchState === 2 ? shell.collapse() : shell.open();
                    event.accepted = true;
                } else if (event.modifiers & Qt.KeyboardModifier.MetaModifier) {
                    shell.open();
                    if (event.key === Qt.Key_V) shell.selectTab("Clipboard");
                    else if (event.key === Qt.Key_N) shell.selectTab("Notes");
                    else if (event.key === Qt.Key_C) shell.selectTab("Calendar");
                    else if (event.key === Qt.Key_M) shell.selectTab("Media");
                    else if (event.key === Qt.Key_B) shell.selectTab("Bluetooth");
                    else if (event.key === Qt.Key_P) shell.selectTab("Power");
                    else if (event.key === Qt.Key_T) shell.selectTab("Timer");
                    else if (event.key === Qt.Key_W) shell.selectTab("Wallpaper");
                    else if (event.key === Qt.Key_S) shell.selectTab("System");
                    else if (event.key === Qt.Key_A) shell.selectTab("Apps");
                    else if (event.key === Qt.Key_R) shell.selectTab("Notifs");
                    else if (event.key === Qt.Key_O) shell.selectTab("Weather");
                    else if (event.key === Qt.Key_E) shell.selectTab("Monitor");
                    else if (event.key === Qt.Key_G) shell.selectTab("Audio");
                    else if (event.key === Qt.Key_X) shell.selectTab("Network");
                    else if (event.key === Qt.Key_H) shell.selectTab("Home");
                    event.accepted = true;
                }
            }

            Timer {
                id: collapseGrace
                interval: theme.hoverGrace
                repeat: false
                onTriggered: if (shell.notchState === 1 && !containerHoverHandler.hovered && !peek.isInteracting) shell.collapse()
            }
        }
    }

    // System Tray Panel (StatusNotifierItem) - Right side
    WlrLayershell {
        id: systemTrayPanel
        layer: WlrLayer.Top
        namespace: "notch-systray"
        exclusionMode: ExclusionMode.Ignore
        color: "transparent"
        aboveWindows: true
        anchors { right: true; top: true }
        margins.top: shell.testModeOffset ? theme.headerH : 0
        margins.right: 16
        implicitWidth: 400
        implicitHeight: 44

        SystemTray {
            id: systemTray
            anchors.fill: parent
            anchors.verticalCenter: parent.verticalCenter
            anchors.right: parent.right
            anchors.rightMargin: 0
        }
    }

    // macOS-style Dock - Bottom center (PanelWindow, top-level)
    Dock {}

    Component {
        id: homeComp
        HomeTab { width: tabLoader.width; height: tabLoader.height }
    }
    Component {
        id: mediaComp
        MediaTab { width: tabLoader.width; height: tabLoader.height }
    }
    Component {
        id: shelfComp
        ShelfTab { width: tabLoader.width; height: tabLoader.height }
    }
    Component {
        id: notesComp
        NotesTab { width: tabLoader.width; height: tabLoader.height }
    }
    Component {
        id: calendarComp
        CalendarTab { width: tabLoader.width; height: tabLoader.height }
    }
    Component {
        id: clipboardComp
        ClipboardTab { width: tabLoader.width; height: tabLoader.height }
    }
    Component {
        id: audioComp
        AudioTab { width: tabLoader.width; height: tabLoader.height }
    }
    Component {
        id: timerComp
        TimerTab { width: tabLoader.width; height: tabLoader.height }
    }
    Component {
        id: connectComp
        ConnectTab { width: tabLoader.width; height: tabLoader.height }
    }
    Component {
        id: powerComp
        PowerTab { width: tabLoader.width; height: tabLoader.height }
    }
    Component {
        id: bluetoothComp
        BluetoothTab { width: tabLoader.width; height: tabLoader.height }
    }
    Component {
        id: notifsComp
        NotifsTab { width: tabLoader.width; height: tabLoader.height }
    }
    Component {
        id: appsComp
        AppsTab { width: tabLoader.width; height: tabLoader.height }
    }
    Component {
        id: wallpaperComp
        WallpaperTab { width: tabLoader.width; height: tabLoader.height }
    }
    Component {
        id: weatherComp
        WeatherTab { width: tabLoader.width; height: tabLoader.height }
    }
    Component {
        id: systemComp
        SystemTab { width: tabLoader.width; height: tabLoader.height }
    }

    LockScreen {
        id: lockScreen
    }

    function syncAnim() {
        // Direct assignment to the proxy size properties. (Animations on width/height or
        // these proxies spin the CPU persistently in this layershell, so we assign directly.)
        if (shell.notchState === 0) {
            notchContainer._animW = theme.pillW
            notchContainer._animH = theme.pillH
        } else if (shell.notchState === 1) {
            notchContainer._animW = theme.peekW
            notchContainer._animH = theme.peekH
        } else {
            notchContainer._animW = theme.expandedW
            notchContainer._animH = header.implicitHeight + theme.expandedH
        }
    }

    function peek() {
        if (shell.notchState === 2) return;
        shell.notchState = 1;
        shell.userSelected = false;
        shell.dragOpened = false;
        syncAnim()
    }

    function open() {
        shell.notchState = 2;
        shell.currentTab = shell.lastOpenedTab;
        shell.userSelected = false;
        shell.dragOpened = false;
        syncAnim()
    }

    function openShelf() {
        shell.notchState = 2;
        shell.currentTab = "Shelf";
        shell.dragOpened = true;
        shell.userSelected = false;
        syncAnim()
    }

    function collapse() {
        shell.notchState = 0;
        shell.currentTab = "Home";
        shell.userSelected = false;
        shell.dragOpened = false;
        syncAnim()
    }

    function lockSession() {
        shell.collapse();
        lockScreen.lock();
    }

    function selectTab(tab) {
        shell.currentTab = tab;
        shell.lastOpenedTab = tab;
        shell.userSelected = true;
        shell.dragOpened = false;
    }
}
