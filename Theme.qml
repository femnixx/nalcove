import QtQuick
import Quickshell

QtObject {
    id: theme

    // ---- Core palette (glossy macOS dark) ----
    readonly property color obsidian: "#0C0C0F"
    readonly property color surface: "#141418"
    readonly property color surfaceLite: "#1B1B20"
    readonly property color rimLight: "#3A3A42"
    readonly property color text: "#F2F2F5"
    readonly property color textMuted: "#A1A1AA"
    readonly property color textDim: "#72727A"
    readonly property color accent: "#A78BFA"
    readonly property color accentHover: "#B79CFF"
    readonly property color playGreen: "#34D399"
    readonly property color warn: "#FB7185"
    readonly property color glow: Qt.rgba(1, 1, 1, 0.06)
    readonly property color shadow: Qt.rgba(0, 0, 0, 0.45)

    // NotchX header / pill chips
    readonly property color chipActiveBg: "#2A2535"
    readonly property color chipInactiveText: "#9A9AA3"
    readonly property color darkPill: "#1A1A1F"
    readonly property color darkPillBorder: "#34343C"
    readonly property color cardBg: "#17171B"
    readonly property color cardBorder: "#2D2D35"
    readonly property color cardInner: "#1E1E23"
    readonly property color controlBg: "#1D1D22"
    readonly property color sliderTrack: "#34343C"
    readonly property color sliderHandle: "#FFFFFF"

    // Typography
    readonly property string uiFont: "Cantarell"
    readonly property string iconFont: "FontAwesome"

    // Geometry
    readonly property real radiusExpanded: 20
    readonly property real radiusCollapsed: 16
    readonly property real pillW: 290
    readonly property real pillH: 38
    readonly property real peekW: 495
    readonly property real peekH: 158
    readonly property real expandedW: 1040
    readonly property real expandedH: 295
    readonly property real headerH: 44
    readonly property real tabChipH: 30

    // Motion
    readonly property real spring: 4.0
    readonly property real damping: 0.3
    readonly property real mass: 1.0
    readonly property int hoverGrace: 220

    property string shelfPath: "/home/arch3/.config/notch-niri/shelf.json"
    property string notesPath: Quickshell.dataPath("glossy-notch-notes.txt")
    property string bluetoothHistoryPath: Quickshell.dataPath("glossy-notch-bt-history.json")
}
