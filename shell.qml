import Quickshell
import Quickshell._Window
import Quickshell.Wayland._WlrLayerShell
import Quickshell.Services.Mpris
import Quickshell.Services.Pipewire
import Quickshell.Io
import QtQuick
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
    property int pairedDeviceRevision: 0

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
    }
    property bool userSelected: false
    property bool dragOver: false
    property bool dragOpened: false

    // ---- Smart Active Media Player (ignores WhatsApp/browser stubs, prefers playing, then oldest first-seen) ----
    property var playerFirstSeen: ({})
    property int playerSeqCounter: 0

    // Periodically record first-seen order for each MPRIS identity (separate from activeMediaPlayer to avoid binding loops)
    Timer {
        id: mediaPlayerOrderTimer
        interval: 1500
        repeat: true
        running: true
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
    }

    function initBluetoothState() {
        bluetoothStateProc.running = false;
        bluetoothStateProc.running = true;
    }

    Process {
        id: bluetoothStateProc
        running: false
        command: ["sh", "-c", "bluetoothctl show | awk '/Powered:/ {print $2; exit}'"]
        stdout: StdioCollector {
            onStreamFinished: {
                var pwr = text.trim();
                shell.bluetoothPowered = (pwr === "yes");
            }
        }
        stderr: StdioCollector {}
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

    function openCalendarReminder(dateStr, reminderId) {
        shell.selectedCalendarDate = dateStr || Qt.formatDate(new Date(), "yyyy-MM-dd");
        shell.focusedReminderId = reminderId || "";
        shell.notchState = 2;
        shell.currentTab = "Calendar";
        shell.userSelected = true;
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

    readonly property string autoTab: "Notes"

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
        margins.top: shell.testModeOffset ? theme.headerH : 0
        // Keep Wayland surface height STATIC so animations never flood Niri with configure events!
        implicitHeight: theme.expandedH + 220

        mask: Region { item: (tabLoader.item && tabLoader.item.dropdownOpen) ? panel : notchContainer }

        Item {
            id: notchContainer
            anchors.top: parent.top
            anchors.horizontalCenter: parent.horizontalCenter
            width:  shell.notchState === 0 ? theme.pillW
                  : shell.notchState === 1 ? theme.peekW
                  : theme.expandedW
            height: shell.notchState === 0 ? theme.pillH
                  : shell.notchState === 1 ? theme.peekH
                  : header.implicitHeight + theme.expandedH

                Behavior on width { SpringAnimation { spring: theme.spring; damping: theme.damping; mass: theme.mass; epsilon: 1.0 } }
            Behavior on height { SpringAnimation { spring: theme.spring; damping: theme.damping; mass: theme.mass; epsilon: 1.0 } }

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
                           : shell.currentTab === "Network"   ? connectComp
                           : shell.currentTab === "Power"     ? powerComp
                           : shell.currentTab === "Bluetooth" ? bluetoothComp
                           : shell.currentTab === "Notifs"    ? notifsComp
                           : shell.currentTab === "Apps"      ? appsComp
                           : shell.currentTab === "Wallpaper" ? wallpaperComp
                           : shell.currentTab === "Weather"   ? weatherComp
                           : homeComp
            }


            Keys.onPressed: (event) => {
                if (event.key === Qt.Key_Escape && shell.notchState === 2) {
                    shell.collapse();
                    event.accepted = true;
                } else if (event.key === Qt.Key_F12) {
                    shell.notchState === 2 ? shell.collapse() : shell.open();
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

    LockScreen {
        id: lockScreen
    }

    function peek() {
        if (shell.notchState === 2) return;
        shell.notchState = 1;
        shell.userSelected = false;
        shell.dragOpened = false;
    }

    function open() {
        shell.notchState = 2;
        shell.currentTab = shell.autoTab;
        shell.userSelected = false;
        shell.dragOpened = false;
    }

    function openShelf() {
        shell.notchState = 2;
        shell.currentTab = "Shelf";
        shell.dragOpened = true;
        shell.userSelected = false;
    }

    function collapse() {
        shell.notchState = 0;
        shell.currentTab = "Home";
        shell.userSelected = false;
        shell.dragOpened = false;
    }

    function lockSession() {
        shell.collapse();
        lockScreen.lock();
    }

    function selectTab(tab) {
        shell.currentTab = tab;
        shell.userSelected = true;
        shell.dragOpened = false;
    }
}
