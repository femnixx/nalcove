import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io

Item {
    id: netTab

    width: parent.width
    height: parent.height

    property bool wifiEnabled: true
    property bool scanning: false
    property string activeIface: ""
    property string activeConnName: ""
    property string activeIp: ""
    property string statusMsg: ""

    // Inline password & enterprise editor state
    property string selectedSsid: ""
    property string selectedSecurity: ""
    property bool selectedSaved: false
    property bool advancedMode: false
    property string eapMethod: "peap"       // "peap" | "ttls" | "pwd"
    property string phase2Auth: "mschapv2"  // "mschapv2" | "pap"

    ListModel { id: wifiModel }

    Component.onCompleted: refreshNetwork()
    onVisibleChanged: {
        if (visible) {
            refreshNetwork();
            if (wifiModel.count === 0 && wifiEnabled) rescanWifi();
        }
    }

    function refreshNetwork() {
        scanNetProc.running = false;
        scanNetProc.running = true;
    }

    function rescanWifi() {
        if (scanning || !wifiEnabled) return;
        scanning = true;
        statusMsg = "Scanning Wi-Fi networks...";
        rescanProc.running = false;
        rescanProc.running = true;
    }

    function toggleWifiRadio() {
        var next = !wifiEnabled;
        wifiEnabled = next;
        Quickshell.execDetached(["nmcli", "radio", "wifi", next ? "on" : "off"]);
        reloadTimer.restart();
    }

    function disconnectActive() {
        if (activeIface === "") return;
        statusMsg = "Disconnecting " + activeIface + "...";
        Quickshell.execDetached(["nmcli", "device", "disconnect", activeIface]);
        reloadTimer.restart();
    }

    function forgetNetwork(ssid) {
        if (!ssid) return;
        statusMsg = "Removed saved profile: " + ssid;
        Quickshell.execDetached(["nmcli", "connection", "delete", "id", ssid]);
        if (selectedSsid === ssid) selectedSsid = "";
        reloadTimer.restart();
    }

    function connectStandard(ssid, password, isSaved) {
        if (!ssid) return;
        statusMsg = "Connecting to " + ssid + "...";
        var qSsid = ssid.replace(/'/g, "'\\''");
        var qPass = password.replace(/'/g, "'\\''");
        var cmd = "";

        if (isSaved && password === "") {
            cmd = "nmcli connection up id '" + qSsid + "'";
        } else if (password !== "") {
            cmd = "nmcli device wifi connect '" + qSsid + "' password '" + qPass + "'";
        } else {
            cmd = "nmcli device wifi connect '" + qSsid + "'";
        }

        connectProc.command = ["sh", "-c", cmd];
        connectProc.running = false;
        connectProc.running = true;
    }

    // Full 802.1X Enterprise (PEAP / TTLS + Identity + Phase2 + Optional Static IP/DNS) via nmcli
    function connectEnterprise(ssid, identity, anonId, password, manualIp, gateway, dns) {
        if (!ssid || !identity) {
            statusMsg = "Select an SSID and enter Identity for Enterprise Wi-Fi";
            return;
        }
        statusMsg = "Configuring Enterprise (" + eapMethod.toUpperCase() + ") for " + ssid + "...";

        var qSsid = ssid.replace(/'/g, "'\\''");
        var qId = identity.replace(/'/g, "'\\''");
        var qAnon = anonId.replace(/'/g, "'\\''");
        var qPass = password.replace(/'/g, "'\\''");

        var script =
            "WIFI_IF=$(nmcli -t -f DEVICE,TYPE device | awk -F: '$2==\"wifi\"{print $1; exit}'); " +
            "[ -z \"$WIFI_IF\" ] && exit 1; " +
            "nmcli connection delete id '" + qSsid + "' >/dev/null 2>&1; " +
            "nmcli connection add type wifi ifname \"$WIFI_IF\" con-name '" + qSsid + "' ssid '" + qSsid + "' " +
            "wifi-sec.key-mgmt wpa-eap " +
            "802-1x.eap " + eapMethod + " " +
            "802-1x.phase2-auth " + phase2Auth + " " +
            "802-1x.identity '" + qId + "' " +
            (qAnon !== "" ? ("802-1x.anonymous-identity '" + qAnon + "' ") : "") +
            "802-1x.password '" + qPass + "' ";

        if (manualIp.trim() !== "") {
            var qIp = manualIp.trim().replace(/'/g, "'\\''");
            var qGw = gateway.trim().replace(/'/g, "'\\''");
            script += "ipv4.method manual ipv4.addresses '" + qIp + "' ";
            if (qGw !== "") script += "ipv4.gateway '" + qGw + "' ";
        }
        if (dns.trim() !== "") {
            var qDns = dns.trim().replace(/'/g, "'\\''");
            script += "ipv4.dns '" + qDns + "' ";
        }

        script += "&& nmcli connection up id '" + qSsid + "'";

        connectProc.command = ["sh", "-c", script];
        connectProc.running = false;
        connectProc.running = true;
    }

    Timer {
        id: reloadTimer
        interval: 1500
        repeat: false
        onTriggered: {
            netTab.statusMsg = "";
            netTab.refreshNetwork();
        }
    }

    Process {
        id: rescanProc
        running: false
        command: ["nmcli", "device", "wifi", "rescan"]
        onExited: {
            netTab.scanning = false;
            netTab.statusMsg = "";
            netTab.refreshNetwork();
        }
    }

    Process {
        id: connectProc
        running: false
        stdout: StdioCollector {
            onStreamFinished: {
                netTab.statusMsg = "Connected!";
                netTab.selectedSsid = "";
                reloadTimer.restart();
            }
        }
        stderr: StdioCollector {
            onStreamFinished: {
                var err = text.trim();
                if (err !== "") netTab.statusMsg = err.split("\n")[0];
            }
        }
    }

    // Fetch Wi-Fi radio state, active connection + IPv4, saved profiles, and nearby SSIDs
    Process {
        id: scanNetProc
        running: false
        command: [
            "sh", "-c",
            "printf 'RADIO\\n'; nmcli radio wifi; " +
            "printf 'ACTIVE\\n'; nmcli -t -f DEVICE,TYPE,STATE,CONNECTION device | awk -F: '$3==\"connected\"{print $1\"|\"$4; exit}'; " +
            "printf 'IP\\n'; ip -4 -o addr show scope global | awk '{print $2\"|\"$4; exit}'; " +
            "printf 'SAVED\\n'; nmcli -t -f NAME,TYPE connection show | awk -F: '$2==\"802-11-wireless\"{print $1}'; " +
            "printf 'WIFI\\n'; nmcli -t -f IN-USE,SSID,SIGNAL,SECURITY device wifi list"
        ]
        stdout: StdioCollector {
            onStreamFinished: {
                var sections = text.split(/\n(?=RADIO|ACTIVE|IP|SAVED|WIFI)/);
                var radioRaw = "enabled", activeRaw = "", ipRaw = "", savedRaw = "", wifiRaw = "";

                for (var s = 0; s < sections.length; s++) {
                    var sec = sections[s];
                    if (sec.startsWith("RADIO\n")) radioRaw = sec.substring(6).trim();
                    else if (sec.startsWith("ACTIVE\n")) activeRaw = sec.substring(7).trim();
                    else if (sec.startsWith("IP\n")) ipRaw = sec.substring(3).trim();
                    else if (sec.startsWith("SAVED\n")) savedRaw = sec.substring(6).trim();
                    else if (sec.startsWith("WIFI\n")) wifiRaw = sec.substring(5).trim();
                }

                netTab.wifiEnabled = (radioRaw === "enabled");

                if (activeRaw !== "") {
                    var aParts = activeRaw.split("|");
                    netTab.activeIface = aParts[0] || "";
                    netTab.activeConnName = aParts[1] || aParts[0] || "";
                } else {
                    netTab.activeIface = "";
                    netTab.activeConnName = "";
                }

                if (ipRaw !== "") {
                    var ipParts = ipRaw.split("|");
                    if (netTab.activeIface === "") netTab.activeIface = ipParts[0] || "";
                    netTab.activeIp = (ipParts[1] || "").split("/")[0];
                } else {
                    netTab.activeIp = "";
                }

                var savedSet = {};
                if (savedRaw !== "") {
                    var sLines = savedRaw.split(/\r?\n/);
                    for (var i = 0; i < sLines.length; i++) {
                        if (sLines[i].trim() !== "") savedSet[sLines[i].trim()] = true;
                    }
                }

                wifiModel.clear();
                var seenSsid = {};
                if (wifiRaw !== "") {
                    var wLines = wifiRaw.split(/\r?\n/);
                    for (var j = 0; j < wLines.length; j++) {
                        var line = wLines[j].replace(/\\:/g, "__COLON__");
                        var parts = line.split(":");
                        if (parts.length < 4) continue;

                        var inUse = parts[0].trim() === "*";
                        var ssid = parts[1].replace(/__COLON__/g, ":").trim();
                        var sig = parseInt(parts[2].trim(), 10) || 0;
                        var secType = parts[3].replace(/__COLON__/g, ":").trim();

                        if (ssid === "" || seenSsid[ssid]) continue;
                        seenSsid[ssid] = true;

                        wifiModel.append({
                            ssid: ssid,
                            signal: sig,
                            security: secType,
                            inUse: inUse,
                            saved: !!savedSet[ssid]
                        });
                    }
                }
            }
        }
    }

    // ---- 2-Column Network Manager Layout ----
    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 8
        anchors.bottomMargin: 14
        spacing: 12

        // LEFT COLUMN: Current Connection Card + Password / 802.1X Enterprise Editor
        ColumnLayout {
            Layout.preferredWidth: 355
            Layout.minimumWidth: 355
            Layout.maximumWidth: 355
            Layout.fillHeight: true
            spacing: 10

            // 1. Current Connection Card
            Rectangle {
                Layout.fillWidth: true
                Layout.preferredHeight: 74
                radius: 16
                color: theme.cardBg
                border.color: theme.cardBorder
                border.width: 1
                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 12
                    spacing: 4
                    Text {
                        text: "Current Connection"
                        color: theme.text
                        font.pixelSize: 12
                        font.bold: true
                        font.family: theme.uiFont
                    }
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 8
                        Text {
                            text: netTab.activeIface !== "" ? netTab.activeIface : "Disconnected"
                            color: theme.text
                            font.pixelSize: 12
                            font.bold: true
                            font.family: theme.uiFont
                        }
                        Text {
                            Layout.fillWidth: true
                            text: netTab.activeIp !== "" ? netTab.activeIp : (netTab.activeConnName || "No active network")
                            color: theme.textMuted
                            font.pixelSize: 11
                            font.family: theme.uiFont
                            elide: Text.ElideRight
                        }
                        Rectangle {
                            visible: netTab.activeIface !== ""
                            width: 28
                            height: 26
                            radius: 8
                            color: "#4A252B"
                            border.color: "#F87171"
                            border.width: 1
                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: netTab.disconnectActive() }
                            Text {
                                anchors.centerIn: parent
                                text: "\uf127"
                                color: "#FCA5A5"
                                font.pixelSize: 11
                                font.family: theme.iconFont
                            }
                        }
                    }
                }
            }

            // 2. Network Auth & Enterprise (PEAP) Editor Card
            Rectangle {
                Layout.fillWidth: true
                Layout.fillHeight: true
                radius: 16
                color: theme.cardBg
                border.color: netTab.selectedSsid !== "" ? Qt.rgba(0.66, 0.50, 0.98, 0.45) : theme.cardBorder
                border.width: 1
                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 12
                    spacing: 8
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 6
                        Text {
                            Layout.fillWidth: true
                            text: netTab.selectedSsid !== ""
                            ? ("Connect: " + netTab.selectedSsid)
                            : "Network Auth & Editor"
                            color: theme.text
                            font.pixelSize: 11
                            font.bold: true
                            font.family: theme.uiFont
                            elide: Text.ElideRight
                        }
                        Rectangle {
                            width: modeTxt.implicitWidth + 14
                            height: 22
                            radius: 7
                            color: netTab.advancedMode ? theme.chipActiveBg : theme.controlBg
                            border.color: netTab.advancedMode ? theme.accent : theme.rimLight
                            border.width: 1
                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: netTab.advancedMode = !netTab.advancedMode }
                            Text {
                                id: modeTxt
                                anchors.centerIn: parent
                                text: netTab.advancedMode ? "Enterprise ▾" : "PSK / Simple"
                                color: netTab.advancedMode ? theme.accent : theme.textMuted
                                font.pixelSize: 10
                                font.bold: true
                                font.family: theme.uiFont
                            }
                        }
                        Rectangle {
                            width: 24; height: 22; radius: 7
                            color: theme.controlBg
                            border.color: theme.rimLight
                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: Quickshell.execDetached(["nm-connection-editor"]) }
                            Text { anchors.centerIn: parent; text: "\uf013"; color: theme.textMuted; font.pixelSize: 10; font.family: theme.iconFont }
                        }
                    }
                    Item {
                        visible: netTab.selectedSsid === "" && !netTab.advancedMode
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        Column {
                            anchors.centerIn: parent
                            spacing: 4
                            Text {
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: "Select a Wi-Fi network on the right"
                                color: theme.textMuted
                                font.pixelSize: 11
                                font.family: theme.uiFont
                            }
                            Text {
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: "Or switch to Enterprise for PEAP / MSCHAPv2 / Static IP"
                                color: theme.textDim
                                font.pixelSize: 10
                                font.family: theme.uiFont
                            }
                        }
                    }
                    // Standard Password Input + Connect Button
                    ColumnLayout {
                        visible: netTab.selectedSsid !== "" && !netTab.advancedMode
                        Layout.fillWidth: true
                        spacing: 8
                        Rectangle {
                            Layout.fillWidth: true
                            Layout.preferredHeight: 34
                            radius: 9
                            color: "#15151A"
                            border.color: pskInput.activeFocus ? theme.accent : "#26262E"
                            border.width: 1
                            TextInput {
                                id: pskInput
                                anchors.fill: parent
                                anchors.leftMargin: 10
                                anchors.rightMargin: 10
                                verticalAlignment: TextInput.AlignVCenter
                                color: theme.text
                                font.pixelSize: 11
                                font.family: theme.uiFont
                                echoMode: TextInput.Password
                                clip: true
                                Keys.onReturnPressed: {
                                    netTab.connectStandard(netTab.selectedSsid, pskInput.text, netTab.selectedSaved);
                                    pskInput.text = "";
                                }
                                Text {
                                    visible: pskInput.text === ""
                                    text: netTab.selectedSaved ? "Saved network (leave blank or enter new password)" : "Enter Wi-Fi password..."
                                    color: theme.textDim
                                    font.pixelSize: 10
                                    font.family: theme.uiFont
                                    anchors.verticalCenter: parent.verticalCenter
                                }
                            }
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 8
                            Rectangle {
                                Layout.fillWidth: true
                                Layout.preferredHeight: 30
                                radius: 9
                                color: theme.accent
                                HoverHandler { cursorShape: Qt.PointingHandCursor }
                                TapHandler {
                                    onTapped: {
                                        netTab.connectStandard(netTab.selectedSsid, pskInput.text, netTab.selectedSaved);
                                        pskInput.text = "";
                                    }
                                }
                                Text {
                                    anchors.centerIn: parent
                                    text: "Connect"
                                    color: "#050505"
                                    font.pixelSize: 11
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                            }
                            Rectangle {
                                visible: netTab.selectedSaved
                                Layout.preferredWidth: 74
                                Layout.preferredHeight: 30
                                radius: 9
                                color: "#2A161B"
                                border.color: "#F87171"
                                border.width: 1
                                HoverHandler { cursorShape: Qt.PointingHandCursor }
                                TapHandler { onTapped: netTab.forgetNetwork(netTab.selectedSsid) }
                                Text {
                                    anchors.centerIn: parent
                                    text: "Forget"
                                    color: "#F87171"
                                    font.pixelSize: 11
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                            }
                        }
                        Item { Layout.fillHeight: true }
                    }
                    // 802.1X Enterprise (PEAP / TTLS + MSCHAPv2) & Manual IPv4 Form
                    Flickable {
                        visible: netTab.advancedMode
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        contentWidth: width
                        contentHeight: entCol.implicitHeight
                        clip: true
                        ColumnLayout {
                            id: entCol
                            width: parent.width
                            spacing: 6
                            RowLayout {
                                Layout.fillWidth: true
                                spacing: 4
                                Repeater {
                                    model: ["peap", "ttls", "pwd"]
                                    Rectangle {
                                        readonly property bool active: netTab.eapMethod === modelData
                                        Layout.fillWidth: true
                                        height: 24
                                        radius: 6
                                        color: active ? theme.accent : "#16161C"
                                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                                        TapHandler { onTapped: netTab.eapMethod = modelData }
                                        Text {
                                            anchors.centerIn: parent
                                            text: modelData.toUpperCase()
                                            color: active ? "#050505" : theme.textMuted
                                            font.pixelSize: 10
                                            font.bold: true
                                            font.family: theme.uiFont
                                        }
                                    }
                                }
                                Repeater {
                                    model: ["mschapv2", "pap"]
                                    Rectangle {
                                        readonly property bool active: netTab.phase2Auth === modelData
                                        Layout.fillWidth: true
                                        height: 24
                                        radius: 6
                                        color: active ? theme.chipActiveBg : "#16161C"
                                        border.color: active ? theme.accent : "transparent"
                                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                                        TapHandler { onTapped: netTab.phase2Auth = modelData }
                                        Text {
                                            anchors.centerIn: parent
                                            text: modelData.toUpperCase()
                                            color: active ? theme.accent : theme.textMuted
                                            font.pixelSize: 9
                                            font.bold: true
                                            font.family: theme.uiFont
                                        }
                                    }
                                }
                            }
                            RowLayout {
                                Layout.fillWidth: true
                                spacing: 6
                                Rectangle {
                                    Layout.fillWidth: true; height: 28; radius: 7; color: "#15151A"; border.color: "#26262E"
                                    TextInput {
                                        id: entIdentity
                                        anchors.fill: parent; anchors.leftMargin: 8; anchors.rightMargin: 8
                                        verticalAlignment: TextInput.AlignVCenter; color: theme.text; font.pixelSize: 10; font.family: theme.uiFont; clip: true
                                        Text { visible: entIdentity.text === ""; text: "Identity / User"; color: theme.textDim; font.pixelSize: 10; anchors.verticalCenter: parent.verticalCenter }
                                    }
                                }
                                Rectangle {
                                    Layout.fillWidth: true; height: 28; radius: 7; color: "#15151A"; border.color: "#26262E"
                                    TextInput {
                                        id: entPass
                                        anchors.fill: parent; anchors.leftMargin: 8; anchors.rightMargin: 8
                                        verticalAlignment: TextInput.AlignVCenter; color: theme.text; font.pixelSize: 10; font.family: theme.uiFont; echoMode: TextInput.Password; clip: true
                                        Text { visible: entPass.text === ""; text: "Password"; color: theme.textDim; font.pixelSize: 10; anchors.verticalCenter: parent.verticalCenter }
                                    }
                                }
                            }
                            RowLayout {
                                Layout.fillWidth: true
                                spacing: 6
                                Rectangle {
                                    Layout.fillWidth: true; height: 28; radius: 7; color: "#15151A"; border.color: "#26262E"
                                    TextInput {
                                        id: staticIpInput
                                        anchors.fill: parent; anchors.leftMargin: 8; anchors.rightMargin: 8
                                        verticalAlignment: TextInput.AlignVCenter; color: theme.text; font.pixelSize: 10; font.family: theme.uiFont; clip: true
                                        Text { visible: staticIpInput.text === ""; text: "Static IP (192.168.1.50/24)"; color: theme.textDim; font.pixelSize: 10; anchors.verticalCenter: parent.verticalCenter }
                                    }
                                }
                                Rectangle {
                                    Layout.preferredWidth: 105; height: 28; radius: 7; color: "#15151A"; border.color: "#26262E"
                                    TextInput {
                                        id: dnsInput
                                        anchors.fill: parent; anchors.leftMargin: 8; anchors.rightMargin: 8
                                        verticalAlignment: TextInput.AlignVCenter; color: theme.text; font.pixelSize: 10; font.family: theme.uiFont; clip: true
                                        Text { visible: dnsInput.text === ""; text: "DNS (1.1.1.1)"; color: theme.textDim; font.pixelSize: 10; anchors.verticalCenter: parent.verticalCenter }
                                    }
                                }
                            }
                            Rectangle {
                                Layout.fillWidth: true
                                height: 28
                                radius: 8
                                color: theme.accent
                                HoverHandler { cursorShape: Qt.PointingHandCursor }
                                TapHandler {
                                    onTapped: netTab.connectEnterprise(
                                        netTab.selectedSsid,
                                        entIdentity.text,
                                        "",
                                        entPass.text,
                                        staticIpInput.text,
                                        "",
                                        dnsInput.text
                                    )
                                }
                                Text {
                                    anchors.centerIn: parent
                                    text: "Apply & Connect (" + netTab.eapMethod.toUpperCase() + ")"
                                    color: "#050505"
                                    font.pixelSize: 10
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                            }
                        }
                    }
                    Text {
                        visible: netTab.statusMsg !== ""
                        Layout.fillWidth: true
                        text: netTab.statusMsg
                        color: theme.accent
                        font.pixelSize: 10
                        font.family: theme.uiFont
                        elide: Text.ElideRight
                    }
                }
            }
        }

        // RIGHT COLUMN: Wi-Fi Networks Card
        Rectangle {
            Layout.fillWidth: true
            Layout.minimumWidth: 320
            Layout.fillHeight: true
            radius: 16
            color: theme.cardBg
            border.color: theme.cardBorder
            border.width: 1
            clip: true
            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 12
                spacing: 8
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10
                    Text {
                        text: "Wi-Fi"
                        color: theme.text
                        font.pixelSize: 13
                        font.bold: true
                        font.family: theme.uiFont
                    }
                    Item { Layout.fillWidth: true }
                    Item {
                        width: 24; height: 24
                        HoverHandler { id: scanHov; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: netTab.rescanWifi() }
                        Text {
                            anchors.centerIn: parent
                            text: "\uf021"
                            color: netTab.scanning || scanHov.hovered ? theme.accent : theme.textMuted
                            font.pixelSize: 12
                            font.family: theme.iconFont
                        }
                    }
                    Rectangle {
                        width: 40
                        height: 22
                        radius: 11
                        color: netTab.wifiEnabled ? "#E5E5EA" : "#2E2E36"
                        Rectangle {
                            width: 18
                            height: 18
                            radius: 9
                            y: 2
                            x: netTab.wifiEnabled ? 20 : 2
                            color: "#050505"
                        }
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: netTab.toggleWifiRadio() }
                    }
                }
                Rectangle {
                    visible: netTab.wifiEnabled && wifiModel.count > 0
                    width: availTxt.implicitWidth + 14
                    height: 20
                    radius: 6
                    color: "#1B1B22"
                    border.color: "#2A2A34"
                    border.width: 1
                    Text {
                        id: availTxt
                        anchors.centerIn: parent
                        text: "Available"
                        color: theme.textMuted
                        font.pixelSize: 10
                        font.bold: true
                        font.family: theme.uiFont
                    }
                }
                Item {
                    visible: !netTab.wifiEnabled || wifiModel.count === 0
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Text {
                        anchors.centerIn: parent
                        text: !netTab.wifiEnabled ? "Wi-Fi is turned off" : (netTab.scanning ? "Scanning..." : "No Wi-Fi networks found")
                        color: theme.textDim
                        font.pixelSize: 11
                        font.family: theme.uiFont
                    }
                }
                ListView {
                    visible: netTab.wifiEnabled && wifiModel.count > 0
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 6
                    clip: true
                    boundsBehavior: Flickable.StopAtBounds
                    model: wifiModel
                    ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
                    delegate: Rectangle {
                        width: ListView.view.width
                        height: 40
                        radius: 11
                        readonly property bool isChosen: netTab.selectedSsid === model.ssid
                        color: model.inUse ? "#211C30" : (isChosen ? "#1C1B26" : (wHov.hovered ? "#191920" : "#141418"))
                        border.color: model.inUse || isChosen ? theme.accent : "#222228"
                        border.width: 1
                        HoverHandler { id: wHov; cursorShape: Qt.PointingHandCursor }
                        TapHandler {
                            onTapped: {
                                netTab.selectedSsid = model.ssid;
                                netTab.selectedSecurity = model.security;
                                netTab.selectedSaved = model.saved;
                                if (model.security.indexOf("802.1X") !== -1) {
                                    netTab.advancedMode = true;
                                }
                                pskInput.forceActiveFocus();
                            }
                        }
                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 12
                            anchors.rightMargin: 10
                            spacing: 10
                            Text {
                                text: "\uf1eb"
                                color: model.inUse ? theme.accent : theme.text
                                font.pixelSize: 12
                                font.family: theme.iconFont
                            }
                            Text {
                                Layout.fillWidth: true
                                text: model.ssid
                                color: theme.text
                                font.pixelSize: 12
                                font.bold: true
                                font.family: theme.uiFont
                                elide: Text.ElideRight
                            }
                            Text {
                                visible: model.security !== "" && model.security !== "--"
                                text: "\uf023"
                                color: theme.textMuted
                                font.pixelSize: 10
                                font.family: theme.iconFont
                            }
                            Text {
                                text: model.signal + "%"
                                color: theme.textMuted
                                font.pixelSize: 11
                                font.family: theme.uiFont
                                Layout.preferredWidth: 32
                                horizontalAlignment: Text.AlignRight
                            }
                            Rectangle {
                                width: 26
                                height: 24
                                radius: 7
                                color: model.inUse ? theme.accent : "#1D1D24"
                                border.color: "#2C2C36"
                                border.width: 1
                                Text {
                                    anchors.centerIn: parent
                                    text: model.inUse ? "\uf00c" : (model.saved ? "\uf0c1" : "\uf061")
                                    color: model.inUse ? "#050505" : theme.textMuted
                                    font.pixelSize: 10
                                    font.family: theme.iconFont
                                }
                                HoverHandler { cursorShape: Qt.PointingHandCursor }
                                TapHandler {
                                    onTapped: {
                                        if (model.saved && !model.inUse) {
                                            netTab.connectStandard(model.ssid, "", true);
                                        } else {
                                            netTab.selectedSsid = model.ssid;
                                            netTab.selectedSecurity = model.security;
                                            netTab.selectedSaved = model.saved;
                                            pskInput.forceActiveFocus();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
