import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io

Item {
    id: btTab

    width: parent.width
    height: parent.height

    property bool btPowered: true
    property bool scanning: false
    property string statusMsg: ""

    ListModel { id: pairedModel }
    ListModel { id: availableModel }

    Component.onCompleted: refreshBluetooth()
    onVisibleChanged: {
        if (visible) refreshBluetooth();
    }

    function refreshBluetooth() {
        statusProc.running = false;
        statusProc.running = true;
    }

    function startScan() {
        if (scanning || !btPowered) return;
        scanning = true;
        statusMsg = "Scanning for nearby devices...";
        scanProc.running = false;
        scanProc.running = true;
    }

    function toggleAdapterPower() {
        var nextState = !btPowered;
        btPowered = nextState;
        Quickshell.execDetached(["bluetoothctl", "power", nextState ? "on" : "off"]);
        refreshDelayTimer.restart();
    }

    function toggleDeviceConnection(mac, currentlyConnected) {
        var action = currentlyConnected ? "disconnect" : "connect";
        statusMsg = (currentlyConnected ? "Disconnecting " : "Connecting ") + mac + "...";
        Quickshell.execDetached(["bluetoothctl", action, mac]);
        refreshDelayTimer.restart();
    }

    function pairAndConnect(mac) {
        statusMsg = "Pairing & connecting " + mac + "...";
        var script = "bluetoothctl trust '" + mac + "' && bluetoothctl pair '" + mac + "' && bluetoothctl connect '" + mac + "'";
        Quickshell.execDetached(["sh", "-c", script]);
        refreshDelayTimer.restart();
    }

    function forgetDevice(mac) {
        Quickshell.execDetached(["bluetoothctl", "remove", mac]);
        refreshDelayTimer.restart();
    }

    function deviceIcon(name) {
        var n = (name || "").toLowerCase();
        if (n.indexOf("headphone") !== -1 || n.indexOf("buds") !== -1 || n.indexOf("pod") !== -1 || n.indexOf("wh-") !== -1 || n.indexOf("wf-") !== -1) return "\uf025";
        if (n.indexOf("mouse") !== -1 || n.indexOf("g304") !== -1 || n.indexOf("mx ") !== -1) return "\uf8cc";
        if (n.indexOf("key") !== -1 || n.indexOf("kbd") !== -1) return "\uf11c";
        if (n.indexOf("controller") !== -1 || n.indexOf("xbox") !== -1 || n.indexOf("dualsense") !== -1) return "\uf11b";
        if (n.indexOf("speaker") !== -1 || n.indexOf("sound") !== -1 || n.indexOf("jbl") !== -1) return "\uf028";
        if (n.indexOf("phone") !== -1 || n.indexOf("pixel") !== -1 || n.indexOf("galaxy") !== -1 || n.indexOf("iphone") !== -1) return "\uf3cd";
        return "\uf294";
    }

    Timer {
        id: refreshDelayTimer
        interval: 1800
        repeat: false
        onTriggered: {
            btTab.statusMsg = "";
            btTab.refreshBluetooth();
        }
    }

    Process {
        id: statusProc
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

                btTab.btPowered = (pwr === "yes");
                pairedModel.clear();
                availableModel.clear();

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
                        pairedModel.append({
                            mac: mac,
                            devName: devName,
                            connected: isConn,
                            battery: isNaN(batPct) ? -1 : batPct
                        });
                    }
                }

                if (allRaw !== "") {
                    var aLines = allRaw.split(/\r?\n/);
                    for (var j = 0; j < aLines.length; j++) {
                        var aParts = aLines[j].split("|");
                        if (aParts.length < 2) continue;
                        var aMac = aParts[0].trim();
                        var aName = aParts[1].trim();
                        if (!pairedMacs[aMac] && aName !== "" && aName !== aMac.replace(/:/g, "-")) {
                            availableModel.append({ mac: aMac, devName: aName });
                        }
                    }
                }
            }
        }
    }

    Process {
        id: scanProc
        running: false
        command: ["bluetoothctl", "--timeout", "6", "scan", "on"]
        onExited: {
            btTab.scanning = false;
            btTab.statusMsg = "";
            btTab.refreshBluetooth();
        }
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 8
        anchors.bottomMargin: 14
        spacing: 10

        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: 36
            Layout.maximumHeight: 36
            spacing: 10

            Rectangle {
                width: pwrRow.implicitWidth + 20
                Layout.fillHeight: true
                radius: 11
                color: btTab.btPowered ? theme.chipActiveBg : "#151519"
                border.color: btTab.btPowered ? theme.accent : "#26262C"
                border.width: 1

                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: btTab.toggleAdapterPower() }

                Row {
                    id: pwrRow
                    anchors.centerIn: parent
                    spacing: 8
                    Text {
                        text: "\uf294"
                        color: btTab.btPowered ? theme.accent : theme.textMuted
                        font.pixelSize: 12
                        font.family: theme.iconFont
                        anchors.verticalCenter: parent.verticalCenter
                    }
                    Text {
                        text: btTab.btPowered ? "Bluetooth On" : "Bluetooth Off"
                        color: btTab.btPowered ? theme.text : theme.textMuted
                        font.pixelSize: 12
                        font.bold: true
                        font.family: theme.uiFont
                        anchors.verticalCenter: parent.verticalCenter
                    }
                }
            }

            Text {
                Layout.fillWidth: true
                text: btTab.statusMsg
                color: theme.accent
                font.pixelSize: 11
                font.family: theme.uiFont
                elide: Text.ElideRight
            }

            Rectangle {
                width: scanRow.implicitWidth + 20
                Layout.fillHeight: true
                radius: 11
                opacity: btTab.btPowered ? 1.0 : 0.45
                color: scanHov.hovered && btTab.btPowered ? "#222228" : "#151519"
                border.color: btTab.scanning ? theme.accent : "#26262C"
                border.width: 1

                HoverHandler { id: scanHov; cursorShape: btTab.btPowered ? Qt.PointingHandCursor : Qt.ArrowCursor }
                TapHandler { enabled: btTab.btPowered; onTapped: btTab.startScan() }

                Row {
                    id: scanRow
                    anchors.centerIn: parent
                    spacing: 6
                    Text {
                        text: "\uf021"
                        color: btTab.scanning ? theme.accent : theme.text
                        font.pixelSize: 11
                        font.family: theme.iconFont
                        anchors.verticalCenter: parent.verticalCenter
                    }
                    Text {
                        text: btTab.scanning ? "Scanning..." : "Scan"
                        color: theme.text
                        font.pixelSize: 11
                        font.bold: true
                        font.family: theme.uiFont
                        anchors.verticalCenter: parent.verticalCenter
                    }
                }
            }

            Rectangle {
                width: 36
                Layout.fillHeight: true
                radius: 11
                color: cfgHov.hovered ? "#222228" : "#151519"
                border.color: "#26262C"
                border.width: 1
                HoverHandler { id: cfgHov; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: Quickshell.execDetached(["blueman-manager"]) }
                Text {
                    anchors.centerIn: parent
                    text: "\uf013"
                    color: cfgHov.hovered ? theme.accent : theme.textMuted
                    font.pixelSize: 12
                    font.family: theme.iconFont
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 12
            opacity: btTab.btPowered ? 1.0 : 0.45

            Rectangle {
                Layout.fillWidth: true
                Layout.fillHeight: true
                radius: 16
                color: theme.cardBg
                border.color: theme.cardBorder
                border.width: 1
                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 12
                    spacing: 8
                    Text {
                        text: "PAIRED DEVICES (" + pairedModel.count + ")"
                        color: theme.textMuted
                        font.pixelSize: 10
                        font.bold: true
                        font.family: theme.uiFont
                    }
                    Item {
                        visible: pairedModel.count === 0
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        Text {
                            anchors.centerIn: parent
                            text: "No paired Bluetooth devices"
                            color: theme.textDim
                            font.pixelSize: 11
                            font.family: theme.uiFont
                        }
                    }
                    ListView {
                        visible: pairedModel.count > 0
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        spacing: 6
                        clip: true
                        boundsBehavior: Flickable.StopAtBounds
                        model: pairedModel
                        delegate: Rectangle {
                            width: ListView.view.width
                            height: 44
                            radius: 11
                            color: model.connected ? "#211C30" : (pDevHov.hovered ? "#1A1A20" : "#141418")
                            border.color: model.connected ? theme.accent : "#222228"
                            border.width: 1
                            HoverHandler { id: pDevHov; cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: btTab.toggleDeviceConnection(model.mac, model.connected) }
                            RowLayout {
                                anchors.fill: parent
                                anchors.leftMargin: 10
                                anchors.rightMargin: 10
                                spacing: 10
                                Rectangle {
                                    Layout.preferredWidth: 28
                                    Layout.preferredHeight: 28
                                    radius: 8
                                    color: model.connected ? theme.accent : "#1E1E24"
                                    Text {
                                        anchors.centerIn: parent
                                        text: btTab.deviceIcon(model.devName)
                                        color: model.connected ? "#050505" : theme.textMuted
                                        font.pixelSize: 12
                                        font.family: theme.iconFont
                                    }
                                }
                                ColumnLayout {
                                    Layout.fillWidth: true
                                    spacing: 1
                                    Text {
                                        Layout.fillWidth: true
                                        text: model.devName
                                        color: theme.text
                                        font.pixelSize: 12
                                        font.bold: true
                                        font.family: theme.uiFont
                                        elide: Text.ElideRight
                                    }
                                    Text {
                                        text: model.connected
                                        ? ("Connected" + (model.battery >= 0 ? " · " + model.battery + "% battery" : ""))
                                        : "Saved · Click to connect"
                                        color: model.connected ? theme.accent : theme.textDim
                                        font.pixelSize: 10
                                        font.family: theme.uiFont
                                    }
                                }
                                Item {
                                    width: 22; height: 22
                                    HoverHandler { id: fgtHov; cursorShape: Qt.PointingHandCursor }
                                    TapHandler { onTapped: btTab.forgetDevice(model.mac) }
                                    Text {
                                        anchors.centerIn: parent
                                        text: "\uf1f8"
                                        color: fgtHov.hovered ? "#F87171" : theme.textDim
                                        font.pixelSize: 11
                                        font.family: theme.iconFont
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Rectangle {
                Layout.fillWidth: true
                Layout.fillHeight: true
                radius: 16
                color: theme.cardBg
                border.color: theme.cardBorder
                border.width: 1
                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 12
                    spacing: 8
                    Text {
                        text: "AVAILABLE NEARBY (" + availableModel.count + ")"
                        color: theme.textMuted
                        font.pixelSize: 10
                        font.bold: true
                        font.family: theme.uiFont
                    }
                    Item {
                        visible: availableModel.count === 0
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        Text {
                            anchors.centerIn: parent
                            text: btTab.scanning ? "Listening for devices..." : "Click Scan to discover nearby devices"
                            color: theme.textDim
                            font.pixelSize: 11
                            font.family: theme.uiFont
                        }
                    }
                    ListView {
                        visible: availableModel.count > 0
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        spacing: 6
                        clip: true
                        boundsBehavior: Flickable.StopAtBounds
                        model: availableModel
                        delegate: Rectangle {
                            width: ListView.view.width
                            height: 44
                            radius: 11
                            color: aDevHov.hovered ? "#1A1A20" : "#141418"
                            border.color: aDevHov.hovered ? theme.accent : "#222228"
                            border.width: 1
                            HoverHandler { id: aDevHov; cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: btTab.pairAndConnect(model.mac) }
                            RowLayout {
                                anchors.fill: parent
                                anchors.leftMargin: 10
                                anchors.rightMargin: 12
                                spacing: 10
                                Rectangle {
                                    Layout.preferredWidth: 28
                                    Layout.preferredHeight: 28
                                    radius: 8
                                    color: "#1E1E24"
                                    Text {
                                        anchors.centerIn: parent
                                        text: btTab.deviceIcon(model.devName)
                                        color: theme.textMuted
                                        font.pixelSize: 12
                                        font.family: theme.iconFont
                                    }
                                }
                                ColumnLayout {
                                    Layout.fillWidth: true
                                    spacing: 1
                                    Text {
                                        Layout.fillWidth: true
                                        text: model.devName
                                        color: theme.text
                                        font.pixelSize: 12
                                        font.bold: true
                                        font.family: theme.uiFont
                                        elide: Text.ElideRight
                                    }
                                    Text {
                                        text: model.mac
                                        color: theme.textDim
                                        font.pixelSize: 10
                                        font.family: theme.uiFont
                                    }
                                }
                                Text {
                                    text: "Pair"
                                    color: theme.accent
                                    font.pixelSize: 11
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
