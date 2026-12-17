import QtQuick
import Quickshell

QtObject {
    id: theme

    // ---- Core palette (glossy obsidian) ----
    readonly property color obsidian: "#050505"
    readonly property color surface: "#0b0b0b"
    readonly property color surfaceLite: "#141414"
    readonly property color rimLight: "#2a2a2e"
    readonly property color text: "#eaeaea"
    readonly property color textMuted: "#8e8e93"
    readonly property color textDim: "#6e6e75"
    readonly property color accent: "#A87FFB"
    readonly property color accentHover: "#b78cff"
    readonly property color playGreen: "#00c853"
    readonly property color warn: "#ff6b6b"
    readonly property color glow: Qt.rgba(1, 1, 1, 0.05)
    readonly property color shadow: Qt.rgba(0, 0, 0, 0.45)

    // NotchX header / pill chips
    readonly property color chipActiveBg: "#241F31"
    readonly property color chipInactiveText: "#8e8e93"
    readonly property color darkPill: "#141417"
    readonly property color darkPillBorder: "#26262A"
    readonly property color cardBg: "#111114"
    readonly property color cardBorder: "#222226"
    readonly property color cardInner: "#18181C"
    readonly property color controlBg: "#1A1A1E"
    readonly property color sliderTrack: "#2a2a2e"
    readonly property color sliderHandle: "#ffffff"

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
}
