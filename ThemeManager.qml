import QtQuick
import Quickshell

QtObject {
    id: themeManager

    readonly property color accent: "#A78BFA"
    readonly property color cardBg: "#17171B"
    readonly property color cardBorder: "#2D2D35"

    property int selectedScheme: 0
    property bool wallpaperSync: false
    property string wallpaperPath: ""

    readonly property var schemes: [
        { background: "#0D0D11", card: "#1E1E2E", border: "#A78BFA", text: "#F2F2F5", accent: "#A78BFA", secondary: "#FFB6FA" }
    ]

    function setScheme(index) {}
    function applyScheme(index) {}
    function lighten(color, factor) { return color; }
}