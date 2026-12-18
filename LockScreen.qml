import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import Quickshell.Services.Pam
import Quickshell.Services.Mpris
import Quickshell.Io

Scope {
    id: lockRoot

    property bool locked: false
    property string passwordText: ""
    property string statusMessage: ""
    property bool authenticating: false
    property bool showPassword: false
    property var cavaBars: [4, 7, 11, 15, 10, 18, 13, 8, 16, 12, 6, 9, 14, 7]

    readonly property var currentPlayer: shell.activeMediaPlayer
    readonly property bool isPlaying: currentPlayer !== null && currentPlayer.isPlaying
    readonly property bool hasMedia: currentPlayer !== null && (isPlaying || (currentPlayer.trackTitle && currentPlayer.trackTitle !== ""))

    readonly property string userName: Quickshell.env("USER") || "User"

    // Fallback animated visualizer (runs when cava is not available or as supplement)
    property int visualizerPhase: 0

    Timer {
        id: visualizerTimer
        interval: 80
        repeat: true
        running: lockRoot.locked && lockRoot.isPlaying
        onTriggered: {
            var newBars = [];
            var phase = lockRoot.visualizerPhase;
            for (var i = 0; i < 14; i++) {
                var base = 4 + Math.abs(Math.sin((phase + i * 0.5) * 0.3)) * 14;
                var variation = Math.sin((phase + i * 0.7) * 0.15) * 3;
                newBars.push(Math.max(4, Math.round(base + variation)));
            }
            lockRoot.cavaBars = newBars;
            lockRoot.visualizerPhase = (phase + 1) % 1000;
        }
    }

    function lock() {
        passwordText = "";
        statusMessage = "";
        authenticating = false;
        showPassword = false;
        locked = true;
    }

    // Live Cava Audio Visualizer (Active ONLY while locked AND audio is playing!)
    Process {
        id: lockCavaProc
        running: lockRoot.locked && lockRoot.isPlaying
        command: [
            "sh", "-c",
            "command -v cava >/dev/null 2>&1 && printf '[general]\\nbars=14\\nframerate=30\\n[output]\\nmethod=raw\\nraw_target=/dev/stdout\\ndata_format=ascii\\nascii_max_range=18\\n' | cava -p /dev/stdin"
        ]
        stdout: SplitParser {
            onRead: (line) => {
                var parts = line.trim().split(";");
                var vals = [];
                for (var i = 0; i < parts.length; i++) {
                    if (parts[i] !== "") vals.push(Math.max(3, parseInt(parts[i], 10) || 3));
                }
                if (vals.length >= 8) lockRoot.cavaBars = vals.slice(0, 14);
            }
        }
    }

    PamContext {
        id: pam
        configDirectory: "/etc/pam.d"
        config: "login"

        onPamMessage: {
            if (responseRequired) {
                pam.respond(lockRoot.passwordText);
            }
        }

        onCompleted: (result) => {
            lockRoot.authenticating = false;
            if (result === PamResult.Success) {
                lockRoot.passwordText = "";
                lockRoot.statusMessage = "";
                lockRoot.locked = false;
            } else {
                lockRoot.passwordText = "";
                lockRoot.statusMessage = "Incorrect password. Try again.";
            }
        }
    }

    function submitPassword() {
        if (authenticating || passwordText === "") return;
        authenticating = true;
        statusMessage = "Authenticating...";
        pam.start();
    }

    SystemClock {
        id: lockClock
        enabled: lockRoot.locked
        precision: SystemClock.Minutes
    }

    WlSessionLock {
        id: sessionLock
        locked: lockRoot.locked

        WlSessionLockSurface {
            id: lockSurface

            // 1. User's Persisted Wallpaper Background
            Image {
                anchors.fill: parent
                source: shell.currentWallpaper !== "" ? ("file://" + shell.currentWallpaper) : ""
                fillMode: Image.PreserveAspectCrop
                asynchronous: true
                visible: source.toString() !== ""
            }

            Rectangle {
                anchors.fill: parent
                visible: shell.currentWallpaper === ""
                gradient: Gradient {
                    GradientStop { position: 0.0; color: "#09090E" }
                    GradientStop { position: 1.0; color: "#151221" }
                }
            }

            // Subtle Dark Vignette
            Rectangle {
                anchors.fill: parent
                color: Qt.rgba(0.02, 0.02, 0.03, 0.42)
            }

            // 2. Top Center: Clean Minimal Clock & Date
            Column {
                anchors.top: parent.top
                anchors.topMargin: Math.round(parent.height * 0.10)
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: 4

                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: Qt.formatTime(lockClock.date, "HH:mm")
                    color: "#FFFFFF"
                    font.pixelSize: 88
                    font.bold: true
                    font.family: theme.uiFont
                }

                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: Qt.formatDate(lockClock.date, "dddd, d MMMM")
                    color: "#E4E4EC"
                    font.pixelSize: 16
                    font.bold: true
                    font.family: theme.uiFont
                }
            }

            // 3. Bottom Noctalia Dock Stack (Status Pill + Unified Media/Password/Session Card)
            Column {
                id: bottomDock
                anchors.bottom: parent.bottom
                anchors.bottomMargin: 32
                anchors.horizontalCenter: parent.horizontalCenter
                width: Math.min(720, parent.width - 48)
                spacing: 10

                // Top Status Instruction Pill ("Type your password and press Enter.")
                Rectangle {
                    width: parent.width
                    height: 36
                    radius: 12
                    color: Qt.rgba(0.11, 0.11, 0.14, 0.82)
                    border.color: lockRoot.statusMessage === "Incorrect password. Try again."
                                ? "#F87171"
                                : Qt.rgba(1, 1, 1, 0.16)
                    border.width: 1

                    Text {
                        anchors.centerIn: parent
                        text: lockRoot.statusMessage !== ""
                              ? lockRoot.statusMessage
                              : "Type your password and press Enter."
                        color: lockRoot.statusMessage === "Incorrect password. Try again." ? "#FCA5A5" : "#F2F2F7"
                        font.pixelSize: 12
                        font.bold: true
                        font.family: theme.uiFont
                    }
                }

                // Main Frosted Noctalia Glass Container
                Rectangle {
                    width: parent.width
                    implicitHeight: dockCol.implicitHeight + 24
                    radius: 18
                    color: Qt.rgba(0.10, 0.10, 0.13, 0.85)
                    border.color: Qt.rgba(1, 1, 1, 0.18)
                    border.width: 1

                    ColumnLayout {
                        id: dockCol
                        anchors.top: parent.top
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.margins: 12
                        spacing: 10

                        // Row 1: Circular Album Art + Track Title/Artist + Live Visualizer + Media Controls
                        RowLayout {
                            Layout.fillWidth: true
                            Layout.preferredHeight: 40
                            spacing: 12

                            // Circular Album Art Thumbnail
                            Rectangle {
                                Layout.preferredWidth: 38
                                Layout.preferredHeight: 38
                                radius: 19
                                color: "#1C1C24"
                                border.color: Qt.rgba(1, 1, 1, 0.22)
                                border.width: 1
                                clip: true

                                MediaArtwork {
                                    id: mediaArtwork
                                    player: lockRoot.currentPlayer
                                }

                                Image {
                                    id: lockArt
                                    anchors.fill: parent
                                    source: mediaArtwork.artworkSource
                                    fillMode: Image.PreserveAspectCrop
                                    asynchronous: true
                                    visible: source.toString() !== "" && status !== Image.Error
                                }

                                Text {
                                    visible: !lockArt.visible
                                    anchors.centerIn: parent
                                    text: mediaArtwork.fallbackGlyph
                                    color: theme.accent
                                    font.pixelSize: 14
                                    font.family: theme.iconFont
                                }
                            }

                            // Track Title & Artist
                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 1

                                Text {
                                    Layout.fillWidth: true
                                    text: lockRoot.hasMedia
                                          ? (lockRoot.currentPlayer.trackTitle || "Nothing Playing")
                                          : ("Locked · " + lockRoot.userName)
                                    color: "#FFFFFF"
                                    font.pixelSize: 13
                                    font.bold: true
                                    font.family: theme.uiFont
                                    elide: Text.ElideRight
                                }

                                Text {
                                    Layout.fillWidth: true
                                    text: lockRoot.hasMedia
                                          ? (lockRoot.currentPlayer.trackArtist || "Unknown Artist")
                                          : "Session locked"
                                    color: "#C4C4CE"
                                    font.pixelSize: 11
                                    font.family: theme.uiFont
                                    elide: Text.ElideRight
                                }
                            }

                            // Live Audio Visualizer Bars
                            Row {
                                visible: lockRoot.hasMedia
                                spacing: 3
                                Layout.alignment: Qt.AlignVCenter
                                Layout.rightMargin: 8
                                Repeater {
                                    model: lockRoot.cavaBars
                                    Rectangle {
                                        width: 3
                                        height: lockRoot.isPlaying ? Math.max(4, modelData) : 4
                                        radius: 2
                                        anchors.verticalCenter: parent.verticalCenter
                                        color: lockRoot.isPlaying ? theme.accent : "#555562"
                                        Behavior on height { NumberAnimation { duration: 90 } }
                                    }
                                }
                            }

                            // Media Transport Controls (Previous | Play/Pause | Next)
                            Row {
                                visible: lockRoot.hasMedia
                                spacing: 14
                                Layout.alignment: Qt.AlignVCenter
                                Layout.rightMargin: 4
                                Item {
                                    width: 22; height: 22
                                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                                    TapHandler { onTapped: if (lockRoot.currentPlayer) lockRoot.currentPlayer.previous() }
                                    Text { anchors.centerIn: parent; text: "\uf048"; color: "#F2F2F7"; font.pixelSize: 13; font.family: theme.iconFont }
                                }
                                Item {
                                    width: 24; height: 24
                                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                                    TapHandler { onTapped: if (lockRoot.currentPlayer) lockRoot.currentPlayer.togglePlaying() }
                                    Text {
                                        anchors.centerIn: parent
                                        text: lockRoot.isPlaying ? "\uf04c" : "\uf04b"
                                        color: "#FFFFFF"
                                        font.pixelSize: 14
                                        font.family: theme.iconFont
                                    }
                                }
                                Item {
                                    width: 22; height: 22
                                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                                    TapHandler { onTapped: if (lockRoot.currentPlayer) lockRoot.currentPlayer.next() }
                                    Text { anchors.centerIn: parent; text: "\uf051"; color: "#F2F2F7"; font.pixelSize: 13; font.family: theme.iconFont }
                                }
                            }
                        }

                        // Row 2: Password Field + Show/Hide Eye + Checkmark Submit Button
                        RowLayout {
                            Layout.fillWidth: true
                            Layout.preferredHeight: 38
                            spacing: 8
                            Rectangle {
                                Layout.fillWidth: true
                                Layout.fillHeight: true
                                radius: 10
                                color: Qt.rgba(0.14, 0.14, 0.18, 0.78)
                                border.color: passField.activeFocus ? Qt.rgba(1, 1, 1, 0.45) : Qt.rgba(1, 1, 1, 0.16)
                                border.width: 1
                                RowLayout {
                                    anchors.fill: parent
                                    anchors.leftMargin: 12
                                    anchors.rightMargin: 10
                                    spacing: 8
                                    TextInput {
                                        id: passField
                                        Layout.fillWidth: true
                                        color: "#FFFFFF"
                                        font.pixelSize: 12
                                        font.family: theme.uiFont
                                        echoMode: lockRoot.showPassword ? TextInput.Normal : TextInput.Password
                                        focus: true
                                        text: lockRoot.passwordText
                                        onTextChanged: lockRoot.passwordText = text

                                        Keys.onReturnPressed: lockRoot.submitPassword()
                                        Keys.onEnterPressed: lockRoot.submitPassword()

                                        Component.onCompleted: forceActiveFocus()

                                        Text {
                                            visible: passField.text === ""
                                            text: "Password"
                                            color: "#A8A8B4"
                                            font.pixelSize: 12
                                            font.family: theme.uiFont
                                            anchors.verticalCenter: parent.verticalCenter
                                        }
                                    }

                                    // Show / Hide Password Eye Toggle
                                    Item {
                                        width: 24; height: 24
                                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                                        TapHandler { onTapped: lockRoot.showPassword = !lockRoot.showPassword }
                                        Text {
                                            anchors.centerIn: parent
                                            text: lockRoot.showPassword ? "\uf070" : "\uf06e"
                                            color: "#E4E4EC"
                                            font.pixelSize: 12
                                            font.family: theme.iconFont
                                        }
                                    }
                                }
                            }
                            // Bright White Checkmark Unlock Button (Matching Reference Screenshot)
                            Rectangle {
                                Layout.preferredWidth: 40
                                Layout.fillHeight: true
                                radius: 10
                                color: "#F4F4F8"
                                HoverHandler { cursorShape: Qt.PointingHandCursor }
                                TapHandler { onTapped: lockRoot.submitPassword() }
                                Text {
                                    anchors.centerIn: parent
                                    text: "\uf00c"
                                    color: "#121216"
                                    font.pixelSize: 13
                                    font.family: theme.iconFont
                                }
                            }
                        }

                        // Row 3: 4 Bottom Power Buttons (Log Out | Suspend | Reboot | Shut Down)
                        RowLayout {
                            Layout.fillWidth: true
                            Layout.preferredHeight: 36
                            spacing: 8
                            Repeater {
                                model: [
                                    { label: "Log Out",   icon: "\uf2f5", primary: false, cmd: ["loginctl", "terminate-session", Quickshell.env("XDG_SESSION_ID")] },
                                    { label: "Suspend",   icon: "\uf186", primary: false, cmd: ["systemctl", "suspend"] },
                                    { label: "Reboot",    icon: "\uf01e", primary: false, cmd: ["systemctl", "reboot"] },
                                    { label: "Shut Down", icon: "\uf011", primary: true,  cmd: ["systemctl", "poweroff"] }
                                ]
                                Rectangle {
                                    Layout.fillWidth: true
                                    Layout.fillHeight: true
                                    radius: 10
                                    color: modelData.primary
                                    ? "#F4F4F8"
                                    : (actHov.hovered ? Qt.rgba(0.22, 0.22, 0.27, 0.85) : Qt.rgba(0.15, 0.15, 0.19, 0.78))
                                    border.color: modelData.primary ? "#FFFFFF" : Qt.rgba(1, 1, 1, 0.16)
                                    border.width: 1
                                    HoverHandler { id: actHov; cursorShape: Qt.PointingHandCursor }
                                    TapHandler { onTapped: Quickshell.execDetached(modelData.cmd) }
                                    Row {
                                        anchors.centerIn: parent
                                        spacing: 6
                                        Text {
                                            text: modelData.icon
                                            color: modelData.primary ? "#121216" : "#F2F2F7"
                                            font.pixelSize: 11
                                            font.family: theme.iconFont
                                            anchors.verticalCenter: parent.verticalCenter
                                        }
                                        Text {
                                            text: modelData.label
                                            color: modelData.primary ? "#121216" : "#F2F2F7"
                                            font.pixelSize: 11
                                            font.bold: true
                                            font.family: theme.uiFont
                                            anchors.verticalCenter: parent.verticalCenter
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
