import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io

Item {
    id: connectTab

    width: parent.width
    height: parent.height

    ListModel { id: btModel }
    ListModel { id: wifiModel }

    property bool btPowered: false
    property bool wifiEnabled: true
    property string pendingWifiSsid: ""
    property string wifiPassword: ""
    property bool wifiPasswordVisible: false

    function exec(cmd, args) {
        Quickshell.execDetached(cmd, args);
    }

    function execSh(script) {
        Quickshell.execDetached("sh", ["-c", script]);
    }

    // ---- Bluetooth: power state ----
    Process {
        id: btPowerProc
        running: true
        command: ["bluetoothctl", "show"]
        stdout: StdioCollector {
            onStreamFinished: {
                connectTab.btPowered = text.indexOf("Powered: yes") !== -1;
            }
        }
    }

    function setBtPower(on) {
        exec("bluetoothctl", ["power", on ? "on" : "off"]);
        connectTab.btPowered = on;
    }

    // ---- Bluetooth device list ----
    function refreshBt() {
        btModel.clear();
        btScanProc.running = true;
    }

    Process {
        id: btScanProc
        running: true
        command: ["sh", "-c", "bluetoothctl devices | while read -r _ mac name; do conn=$(bluetoothctl info \"$mac\" 2>/dev/null | grep -q 'Connected: yes' && echo 1 || echo 0); bat=$(bluetoothctl info \"$mac\" 2>/dev/null | grep -i 'Battery Percentage' | sed 's/.*: //'); printf '%s|%s|%s|%s\\n' \"$mac\" \"$conn\" \"$name\" \"$bat\"; done"]
        stdout: SplitParser {
            splitMarker: "\n"
            onRead: (line) => {
                var p = line.split("|");
                if (p.length >= 3) {
                    btModel.append({
                        mac: p[0],
                        connected: p[1] === "1",
                        devName: p[2] || "Unknown",
                        batPct: p[3] !== "" ? parseInt(p[3], 10) : -1
                    });
                }
            }
        }
    }

    function toggleBtDevice(index) {
        var m = btModel.get(index);
        var action = m.connected ? "disconnect" : "connect";
        exec("bluetoothctl", [action, m.mac]);
        btModel.setProperty(index, "connected", !m.connected);
    }

    function btBatteryText(m) {
        if (m.batPct >= 0) return m.batPct + "%";
        return m.connected ? "Connected" : "Not connected";
    }

    // ---- Wi-Fi: radio state ----
    Process {
        id: wifiRadioProc
        running: true
        command: ["nmcli", "-t", "-f", "WIFI", "radio"]
        stdout: StdioCollector {
            onStreamFinished: {
                connectTab.wifiEnabled = text.indexOf("enabled") !== -1;
            }
        }
    }

    function setWifiRadio(on) {
        exec("nmcli", ["radio", "wifi", on ? "on" : "off"]);
        connectTab.wifiEnabled = on;
    }

    // ---- Wi-Fi network list ----
    function refreshWifi() {
        wifiModel.clear();
        wifiScanProc.running = true;
    }

    Process {
        id: wifiScanProc
        running: true
        command: ["nmcli", "-t", "-f", "IN-USE,SSID,SIGNAL,SECURITY", "device", "wifi", "list"]
        stdout: SplitParser {
            splitMarker: "\n"
            onRead: (line) => {
                var p = line.split(":");
                if (p.length >= 4) {
                    wifiModel.append({
                        inUse: p[0] === "*",
                        ssid: p[1],
                        signal: parseInt(p[2], 10) || 0,
                        security: p[3]
                    });
                }
            }
        }
    }

    function signalBars(sig) {
        if (sig < 0) return "\uf1ec";
        if (sig > 75) return "\uf1eb";
        if (sig > 50) return "\uf1ea";
        if (sig > 25) return "\uf1e9";
        return "\uf1e8";
    }

    function connectWifi(index) {
        var m = wifiModel.get(index);
        if (m.inUse) return;
        connectTab.pendingWifiSsid = m.ssid;
        if (m.security && m.security !== "--") {
            connectTab.wifiPasswordVisible = true;
        } else {
            exec("nmcli", ["device", "wifi", "connect", m.ssid]);
        }
    }

    function submitWifiPassword() {
        if (connectTab.pendingWifiSsid === "") return;
        var script = "nmcli device wifi connect '" + connectTab.pendingWifiSsid + "' password '" + connectTab.wifiPassword + "'";
        execSh(script);
        connectTab.wifiPasswordVisible = false;
        connectTab.pendingWifiSsid = "";
        connectTab.wifiPassword = "";
        refreshWifi();
    }

    // ---- Password prompt overlay ----
    Rectangle {
        id: wifiPwdDialog
        width: 300
        height: 140
        color: "#121216"
        radius: 12
        border.color: theme.accent
        border.width: 1
        visible: connectTab.wifiPasswordVisible
        anchors.centerIn: parent
        z: 100

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: 16
            spacing: 12

            Text {
                text: "Wi‑Fi password"
                color: theme.text
                font.pixelSize: 12
                font.bold: true
                font.family: theme.uiFont
            }
            Text {
                text: connectTab.pendingWifiSsid
                color: theme.accent
                font.pixelSize: 10
                font.family: theme.uiFont
            }
            Rectangle {
                Layout.fillWidth: true
                height: 26
                radius: 6
                color: "#1A1A1E"
                border.color: theme.rimLight
                border.width: 1
                TextField {
                    id: wifiPwdInput
                    anchors.fill: parent
                    anchors.margins: 4
                    text: connectTab.wifiPassword
                    echoMode: TextInput.Password
                    color: theme.text
                    placeholderText: "Enter password"
                    placeholderTextColor: theme.textDim
                    font.pixelSize: 11
                    font.family: theme.uiFont
                    onTextChanged: connectTab.wifiPassword = text
                    Keys.onPressed: (event) => {
                        if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) { connectTab.submitWifiPassword(); event.accepted = true; }
                        else if (event.key === Qt.Key_Escape) { connectTab.wifiPasswordVisible = false; event.accepted = true; }
                    }
                }
            }
            RowLayout {
                Layout.fillWidth: true
                Item { Layout.fillWidth: true }
                Rectangle {
                    width: 70; height: 24; radius: 6; color: theme.controlBg
                    Text { anchors.centerIn: parent; text: "Cancel"; color: theme.textMuted; font.pixelSize: 10; font.family: theme.uiFont }
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: connectTab.wifiPasswordVisible = false }
                }
                Rectangle {
                    width: 70; height: 24; radius: 6; color: theme.accent
                    Text { anchors.centerIn: parent; text: "Connect"; color: "#050505"; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont }
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: connectTab.submitWifiPassword() }
                }
            }
        }
    }

    // ---- 2-Column Bento Layout ----
    RowLayout {
        id: bento
        anchors.fill: parent
        anchors.leftMargin: 14
        anchors.rightMargin: 14
        anchors.topMargin: 8
        anchors.bottomMargin: 14
        spacing: 12

        // Left Card — Bluetooth Manager
        Rectangle {
            Layout.preferredWidth: 330
            Layout.fillHeight: true
            color: theme.cardBg
            radius: 18
            border.color: theme.cardBorder
            border.width: 1

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 14
                spacing: 10

                RowLayout {
                    Layout.fillWidth: true
                    Text { text: "BLUETOOTH"; color: theme.textMuted; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont }
                    Item { Layout.fillWidth: true }
                    Rectangle {
                        width: 92; height: 26; radius: 8
                        color: connectTab.btPowered ? theme.accent : theme.controlBg
                        Row {
                            anchors.centerIn: parent
                            spacing: 4
                            Text {
                                text: connectTab.btPowered ? "\uf00d" : "\uf110"
                                color: connectTab.btPowered ? "#050505" : theme.text
                                font.pixelSize: 10
                                font.family: theme.iconFont
                            }
                            Text {
                                text: connectTab.btPowered ? "On" : "Off"
                                color: connectTab.btPowered ? "#050505" : theme.text
                                font.pixelSize: 9
                                font.bold: true
                                font.family: theme.uiFont
                            }
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: connectTab.setBtPower(!connectTab.btPowered)
                        }
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    Rectangle {
                        Layout.fillWidth: true
                        height: 28
                        radius: 8
                        color: theme.controlBg
                        Text { anchors.centerIn: parent; text: "Scan"; color: theme.text; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: connectTab.refreshBt() }
                    }
                    Rectangle {
                        width: 90; height: 28; radius: 8
                        color: theme.controlBg
                        Text { anchors.centerIn: parent; text: "Blueman"; color: theme.textMuted; font.pixelSize: 10; font.family: theme.uiFont }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: exec("blueman-manager", []) }
                    }
                }

                ListView {
                    id: btList
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    spacing: 6
                    model: btModel
                    delegate: Rectangle {
                        width: btList.width
                        height: 40
                        radius: 10
                        color: model.connected ? theme.chipActiveBg : theme.cardInner
                        border.color: model.connected ? theme.accent : theme.cardBorder
                        border.width: 1
                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 8
                            anchors.rightMargin: 8
                            spacing: 6
                            Text {
                                text: "\uf294"
                                color: model.connected ? theme.accent : theme.textMuted
                                font.pixelSize: 11
                                font.family: theme.iconFont
                            }
                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 0
                                Text {
                                    Layout.fillWidth: true
                                    text: model.devName
                                    color: theme.text
                                    font.pixelSize: 11
                                    font.bold: true
                                    font.family: theme.uiFont
                                    elide: Text.ElideRight
                                }
                                Text {
                                    text: connectTab.btBatteryText(model)
                                    color: model.connected ? theme.accent : theme.textDim
                                    font.pixelSize: 9
                                    font.family: theme.uiFont
                                }
                            }
                            Text {
                                text: model.batPct >= 0 ? model.batPct + "%" : ""
                                color: model.connected ? theme.accent : theme.textDim
                                font.pixelSize: 9
                                font.family: theme.uiFont
                                visible: model.batPct >= 0
                            }
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: connectTab.toggleBtDevice(index)
                        }
                    }
                }
            }
        }

        // Right Card — Wi-Fi & Network Manager
        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            color: theme.cardBg
            radius: 18
            border.color: theme.cardBorder
            border.width: 1

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 14
                spacing: 10

                RowLayout {
                    Layout.fillWidth: true
                    Text { text: "WI‑FI"; color: theme.textMuted; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont }
                    Item { Layout.fillWidth: true }
                    Rectangle {
                        width: 92; height: 26; radius: 8
                        color: connectTab.wifiEnabled ? theme.accent : theme.controlBg
                        Row {
                            anchors.centerIn: parent
                            spacing: 4
                            Text {
                                text: connectTab.wifiEnabled ? "\uf00d" : "\uf110"
                                color: connectTab.wifiEnabled ? "#050505" : theme.text
                                font.pixelSize: 10
                                font.family: theme.iconFont
                            }
                            Text {
                                text: connectTab.wifiEnabled ? "On" : "Off"
                                color: connectTab.wifiEnabled ? "#050505" : theme.text
                                font.pixelSize: 9
                                font.bold: true
                                font.family: theme.uiFont
                            }
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: connectTab.setWifiRadio(!connectTab.wifiEnabled)
                        }
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    Rectangle {
                        Layout.fillWidth: true
                        height: 28
                        radius: 8
                        color: theme.controlBg
                        Text { anchors.centerIn: parent; text: "Rescan"; color: theme.text; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: connectTab.refreshWifi() }
                    }
                }

                ListView {
                    id: wifiList
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    spacing: 6
                    model: wifiModel
                    delegate: Rectangle {
                        width: wifiList.width
                        height: 40
                        radius: 10
                        color: model.inUse ? theme.chipActiveBg : theme.cardInner
                        border.color: model.inUse ? theme.accent : theme.cardBorder
                        border.width: 1
                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 8
                            anchors.rightMargin: 8
                            spacing: 6
                            Text {
                                text: model.inUse ? "\uf00c" : connectTab.signalBars(model.signal)
                                color: model.inUse ? theme.accent : theme.text
                                font.pixelSize: 11
                                font.family: theme.iconFont
                            }
                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 0
                                Text {
                                    Layout.fillWidth: true
                                    text: model.ssid
                                    color: theme.text
                                    font.pixelSize: 11
                                    font.bold: true
                                    font.family: theme.uiFont
                                    elide: Text.ElideRight
                                }
                                Text {
                                    text: model.signal + "%"
                                    color: theme.textDim
                                    font.pixelSize: 9
                                    font.family: theme.uiFont
                                }
                            }
                            Text {
                                text: model.security && model.security !== "--" ? "\uf023" : ""
                                color: theme.textMuted
                                font.pixelSize: 9
                                font.family: theme.iconFont
                            }
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: connectTab.connectWifi(index)
                        }
                    }
                }
            }
        }
    }
}
