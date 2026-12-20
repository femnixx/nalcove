import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io

Item {
    id: settingsTab

    width: parent.width
    height: parent.height

    // Other modules read persisted options here, e.g. settingsTab.config.notchWidth
    readonly property alias config: cfg
    readonly property string settingsPath: Quickshell.env("HOME") + "/.config/notch/settings.json"

    readonly property var defaults: ({
        autoHide: false,
        hoverExpand: true,
        notchWidth: 320,
        showBattery: true,
        accent: "#A78BFA",
        animSpeed: 100,
        uiOpacity: 95
    })

    readonly property var accentChoices: ["#A78BFA", "#60A5FA", "#34D399", "#F472B6", "#FBBF24", "#F87171"]

    function save() {
        settingsFile.writeAdapter();
    }

    function resetDefaults() {
        cfg.autoHide = defaults.autoHide;
        cfg.hoverExpand = defaults.hoverExpand;
        cfg.notchWidth = defaults.notchWidth;
        cfg.showBattery = defaults.showBattery;
        cfg.accent = defaults.accent;
        cfg.animSpeed = defaults.animSpeed;
        cfg.uiOpacity = defaults.uiOpacity;
        save();
        if (typeof shell.showToast === "function") shell.showToast("Settings reset to defaults", "\uf0e2");
    }

    // ---- Persistence for the options this tab owns ----
    FileView {
        id: settingsFile
        path: settingsTab.settingsPath
        printErrors: false
        atomicWrites: true
        onLoadFailed: settingsFile.writeAdapter()   // first run: create the file with defaults

        JsonAdapter {
            id: cfg
            property bool autoHide: settingsTab.defaults.autoHide
            property bool hoverExpand: settingsTab.defaults.hoverExpand
            property int notchWidth: settingsTab.defaults.notchWidth
            property bool showBattery: settingsTab.defaults.showBattery
            property string accent: settingsTab.defaults.accent
            property int animSpeed: settingsTab.defaults.animSpeed
            property int uiOpacity: settingsTab.defaults.uiOpacity
        }
    }

    Component.onCompleted: Quickshell.execDetached(["mkdir", "-p", Quickshell.env("HOME") + "/.config/notch"])

    // ---- Reusable rows ----
    component SectionHeader: Text {
        Layout.topMargin: 8
        color: theme.textMuted
        font.pixelSize: 10
        font.bold: true
        font.letterSpacing: 1
        font.capitalization: Font.AllUppercase
        font.family: theme.uiFont
    }

    component ToggleRow: Rectangle {
        id: row
        property string label: ""
        property string hint: ""
        property bool checked: false
        signal edited(bool value)

        Layout.fillWidth: true
        implicitHeight: 48
        radius: 8
        color: "#18181E"
        border.color: "#24242C"
        border.width: 1

        Binding { target: sw; property: "checked"; value: row.checked }

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 12
            anchors.rightMargin: 12
            spacing: 8

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0
                Text {
                    text: row.label
                    color: theme.text
                    font.pixelSize: 11
                    font.bold: true
                    font.family: theme.uiFont
                }
                Text {
                    visible: row.hint !== ""
                    Layout.fillWidth: true
                    text: row.hint
                    color: theme.textDim
                    font.pixelSize: 9
                    font.family: theme.uiFont
                    wrapMode: Text.WordWrap
                }
            }
            Switch {
                id: sw
                onToggled: row.edited(checked)
            }
        }
    }

    component SliderRow: Rectangle {
        id: srow
        property string label: ""
        property real from: 0
        property real to: 100
        property real stepSize: 1
        property real value: 0
        property string suffix: ""
        signal edited(real value)

        Layout.fillWidth: true
        implicitHeight: 58
        radius: 8
        color: "#18181E"
        border.color: "#24242C"
        border.width: 1

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: 10
            spacing: 2

            RowLayout {
                Layout.fillWidth: true
                Text {
                    Layout.fillWidth: true
                    text: srow.label
                    color: theme.text
                    font.pixelSize: 11
                    font.bold: true
                    font.family: theme.uiFont
                }
                Text {
                    text: Math.round(sl.value) + srow.suffix
                    color: theme.accent
                    font.pixelSize: 10
                    font.bold: true
                    font.family: theme.uiFont
                }
            }
            Slider {
                id: sl
                Layout.fillWidth: true
                from: srow.from
                to: srow.to
                stepSize: srow.stepSize
                onMoved: srow.edited(value)
            }
        }

        // Follow external changes (e.g. reset), but not while the user is dragging.
        Binding { target: sl; property: "value"; value: srow.value; when: !sl.pressed }
    }

    // ---- Layout ----
    Flickable {
        anchors.fill: parent
        anchors.margins: 4
        contentWidth: width
        contentHeight: column.implicitHeight
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        ColumnLayout {
            id: column
            width: parent.width
            spacing: 8

            Text {
                text: "Settings"
                color: theme.text
                font.pixelSize: 16
                font.bold: true
                font.family: theme.uiFont
            }

            SectionHeader { text: "General" }

            ToggleRow {
                label: "Launch on login"
                checked: shell.launchOnLogin
                onEdited: (v) => shell.launchOnLogin = v
            }
            ToggleRow {
                label: "Notifications"
                hint: "Turn off to enable Do Not Disturb"
                checked: !shell.dndEnabled
                onEdited: (v) => shell.dndEnabled = !v
            }

            SectionHeader { text: "Wallpaper" }

            ToggleRow {
                label: "Wallpaper sync"
                hint: "Wallpaper follows the Noto wallpaper folder"
                checked: shell.wallpaperSync
                onEdited: (v) => shell.wallpaperSync = v
            }

            SectionHeader { text: "Notch" }

            ToggleRow {
                label: "Auto-hide"
                hint: "Hide the notch until the cursor reaches the top edge"
                checked: cfg.autoHide
                onEdited: (v) => { cfg.autoHide = v; settingsTab.save(); }
            }
            ToggleRow {
                label: "Expand on hover"
                checked: cfg.hoverExpand
                onEdited: (v) => { cfg.hoverExpand = v; settingsTab.save(); }
            }
            ToggleRow {
                label: "Show battery percentage"
                checked: cfg.showBattery
                onEdited: (v) => { cfg.showBattery = v; settingsTab.save(); }
            }
            SliderRow {
                label: "Notch width"
                from: 240; to: 600; stepSize: 10
                suffix: " px"
                value: cfg.notchWidth
                onEdited: (v) => { cfg.notchWidth = Math.round(v); settingsTab.save(); }
            }

            SectionHeader { text: "Appearance" }

            Rectangle {
                Layout.fillWidth: true
                implicitHeight: 48
                radius: 8
                color: "#18181E"
                border.color: "#24242C"
                border.width: 1

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 12
                    anchors.rightMargin: 12
                    spacing: 8

                    Text {
                        Layout.fillWidth: true
                        text: "Accent color"
                        color: theme.text
                        font.pixelSize: 11
                        font.bold: true
                        font.family: theme.uiFont
                    }
                    Repeater {
                        model: settingsTab.accentChoices
                        Rectangle {
                            required property string modelData
                            width: 18; height: 18; radius: 9
                            color: modelData
                            border.width: cfg.accent === modelData ? 2 : 0
                            border.color: "#FFFFFF"
                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler {
                                onTapped: { cfg.accent = modelData; settingsTab.save(); }
                            }
                        }
                    }
                }
            }

            SliderRow {
                label: "Animation speed"
                from: 50; to: 200; stepSize: 5
                suffix: "%"
                value: cfg.animSpeed
                onEdited: (v) => { cfg.animSpeed = Math.round(v); settingsTab.save(); }
            }
            SliderRow {
                label: "Panel opacity"
                from: 50; to: 100; stepSize: 1
                suffix: "%"
                value: cfg.uiOpacity
                onEdited: (v) => { cfg.uiOpacity = Math.round(v); settingsTab.save(); }
            }

            SectionHeader { text: "Maintenance" }

            Rectangle {
                Layout.fillWidth: true
                Layout.topMargin: 4
                implicitHeight: 36
                radius: 8
                color: "#26181B"
                border.color: "#F87171"
                border.width: 1
                Text {
                    anchors.centerIn: parent
                    text: "Reset to defaults"
                    color: "#F87171"
                    font.pixelSize: 11
                    font.bold: true
                    font.family: theme.uiFont
                }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: settingsTab.resetDefaults() }
            }
        }
    }
}
