import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io

Item {
    id: clipboardTab

    width: parent.width
    height: parent.height

    property var allClips: []
    property var pinnedIds: ({})
    property var clipTimes: ({})    // clip id -> timestamp (ms) when first seen
    property string searchQuery: ""

    ListModel { id: filteredModel }

    Component.onCompleted: {
        // Ensure thumbnail dir exists; liveWatchProc (below) starts cliphist watchers automatically
        Quickshell.execDetached(["mkdir", "-p", "/tmp/notch-clip-thumbs"]);
        refreshClips();
        searchInput.forceActiveFocus();
    }

    onVisibleChanged: {
        if (visible) {
            refreshClips();
            searchInput.forceActiveFocus();
        }
    }

    function refreshClips() {
        listProc.running = false;
        listProc.running = true;
    }

    function rebuildFilteredModel() {
        filteredModel.clear();
        var q = searchQuery.trim().toLowerCase();

        var sorted = allClips.slice().sort(function(a, b) {
            var pa = !!pinnedIds[a.id];
            var pb = !!pinnedIds[b.id];
            if (pa !== pb) return pa ? -1 : 1;
            return parseInt(b.id, 10) - parseInt(a.id, 10);
        });

        for (var i = 0; i < sorted.length; i++) {
            var item = sorted[i];
            var hayTitle = item.preview.toLowerCase();
            var hayOcr = (item.ocrText || "").toLowerCase();
            if (q === "" || hayTitle.indexOf(q) !== -1 || hayOcr.indexOf(q) !== -1) {
                filteredModel.append({
                    clipId: item.id,
                    preview: item.preview,
                    ocrText: item.ocrText || "",
                    isImage: item.isImage,
                    thumbPath: item.thumbPath,
                    pinned: !!pinnedIds[item.id],
                    timeStr: item.timeStr || ""
                });
            }
        }
    }

    onSearchQueryChanged: rebuildFilteredModel()

    function copyClip(clipId) {
        Quickshell.execDetached(["sh", "-c", "cliphist decode " + clipId + " | wl-copy"]);
    }

    function deleteClip(clipId) {
        Quickshell.execDetached(["sh", "-c", "printf '%s\\t\\n' '" + clipId + "' | cliphist delete"]);
        delete pinnedIds[clipId];
        allClips = allClips.filter(function(c) { return c.id !== clipId; });
        rebuildFilteredModel();
    }

    function togglePin(clipId) {
        var next = Object.assign({}, pinnedIds);
        if (next[clipId]) delete next[clipId];
        else next[clipId] = true;
        pinnedIds = next;
        rebuildFilteredModel();
    }

    function formatClipTime(ms) {
        var d = new Date(ms);
        var now = Date.now();
        var diff = now - ms;
        if (diff < 60000) return "just now";
        return Qt.formatTime(d, "h:mm AP") + " · " + Qt.formatDate(d, "d MMM");
    }

    function clearAllUnpinned() {
        Quickshell.execDetached(["cliphist", "wipe"]);
        Quickshell.execDetached(["sh", "-c", "rm -f /tmp/notch-clip-thumbs/*"]);
        pinnedIds = ({});
        allClips = [];
        filteredModel.clear();
    }

    // Fetch up to 60 entries + read cached OCR .txt files
    Process {
        id: listProc
        running: false
        command: ["sh", "-c", "cliphist list | head -n 60 | while IFS=$'\\t' read -r id rest; do ocr=''; if [ -f \"/tmp/notch-clip-thumbs/${id}.txt\" ]; then ocr=$(tr '\\n' ' ' < \"/tmp/notch-clip-thumbs/${id}.txt\" | cut -c1-240); fi; thumbAvail=0; if [ -f \"/tmp/notch-clip-thumbs/${id}.png\" ]; then thumbAvail=1; fi; printf '%s\\t%s\\t%s\\t%s\\n' \"$id\" \"$rest\" \"$ocr\" \"$thumbAvail\"; done"]
        stdout: StdioCollector {
            onStreamFinished: {
                var lines = text.split(/\r?\n/);
                var parsed = [];
                var decodeAndOcrCmds = [];

                for (var i = 0; i < lines.length; i++) {
                    var line = lines[i];
                    var parts = line.split("\t");
                    if (parts.length < 2) continue;

                    var id = parts[0].trim();
                    var rawPreview = parts[1].trim();
                    var cachedOcr = (parts[2] || "").trim();
                    var thumbAvail = (parts[3] || "").trim() === "1";
                    var isImg = /^\[\[ binary data .* (png|jpg|jpeg|webp|bmp|gif)/i.test(rawPreview);
                    var thumb = "/tmp/notch-clip-thumbs/" + id + ".png";
                    var ocrFile = "/tmp/notch-clip-thumbs/" + id + ".txt";

                    // Preserve first-seen timestamp across refreshes
                    if (!clipboardTab.clipTimes[id]) clipboardTab.clipTimes[id] = Date.now();

                    if (isImg) {
                        // Decode image + run fast Tesseract OCR once, caching the result in .txt
                        decodeAndOcrCmds.push(
                            "[ -f '" + thumb + "' ] || cliphist decode " + id + " > '" + thumb + "' 2>/dev/null; " +
                            "if [ -f '" + thumb + "' ] && [ ! -f '" + ocrFile + "' ]; then " +
                            "tesseract '" + thumb + "' stdout --oem 1 -l eng 2>/dev/null | tr -s '[:space:]' ' ' > '" + ocrFile + "'; fi"
                        );
                    }

                    var displayTitle = rawPreview;
                    if (isImg) {
                        displayTitle = cachedOcr !== ""
                            ? ("Image · " + cachedOcr)
                            : ("Image · " + rawPreview.replace(/^\[\[|\]\]$/g, ""));
                    }

                    parsed.push({
                        id: id,
                        preview: displayTitle,
                        ocrText: cachedOcr,
                        isImage: isImg,
                        thumbPath: (isImg && thumbAvail) ? ("file://" + thumb) : "",
                        timeStr: clipboardTab.formatClipTime(clipboardTab.clipTimes[id])
                    });
                }

                clipboardTab.allClips = parsed;
                clipboardTab.rebuildFilteredModel();

                if (decodeAndOcrCmds.length > 0 && !thumbDecodeProc.running) {
                    thumbDecodeProc.command = ["sh", "-c", decodeAndOcrCmds.join(" ; ")];
                    thumbDecodeProc.running = true;
                }
            }
        }
    }

    Process {
        id: thumbDecodeProc
        running: false
        onExited: clipboardTab.refreshClips()
    }

    // Live watcher with debounce: batches rapid clipboard updates into a single
    // refresh to avoid ListView delegate rebuild flicker on every copy.
    Timer {
        id: liveDebounceTimer
        interval: 150
        repeat: false
        onTriggered: clipboardTab.refreshClips()
    }

    Process {
        id: liveWatchProc
        running: true
        command: ["sh", "-c", "command -v cliphist >/dev/null && wl-paste --watch sh -c 'cliphist store && echo UPDATED'"]
        stdout: SplitParser {
            splitMarker: "\n"
            onRead: (line) => {
                if (line.trim() === "UPDATED") {
                    liveDebounceTimer.restart();
                }
            }
        }
    }

    // ---- Main NotchX Clipboard Layout ----
    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 8
        anchors.bottomMargin: 14
        spacing: 10

        // Fixed-Height Top Search Bar + Clear Button (38px tall, never stretches!)
        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: 38
            Layout.maximumHeight: 38
            spacing: 10

            Rectangle {
                Layout.fillWidth: true
                Layout.fillHeight: true
                radius: 12
                color: "#151519"
                border.color: searchInput.activeFocus ? theme.accent : "#26262C"
                border.width: 1

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 14
                    anchors.rightMargin: 10
                    spacing: 8

                    Text {
                        text: "\uf002"
                        color: theme.textMuted
                        font.pixelSize: 12
                        font.family: theme.iconFont
                    }

                    TextInput {
                        id: searchInput
                        Layout.fillWidth: true
                        color: theme.text
                        font.pixelSize: 12
                        font.family: theme.uiFont
                        selectionColor: theme.accent
                        selectedTextColor: "#050505"
                        clip: true
                        onTextChanged: clipboardTab.searchQuery = text

                        Text {
                            visible: searchInput.text === ""
                            text: "Search clips..."
                            color: theme.textDim
                            font.pixelSize: 12
                            font.family: theme.uiFont
                            anchors.verticalCenter: parent.verticalCenter
                        }
                    }

                    Text {
                        visible: searchInput.text !== ""
                        text: "\uf00d"
                        color: theme.textMuted
                        font.pixelSize: 11
                        font.family: theme.iconFont
                        MouseArea {
                            anchors.fill: parent
                            anchors.margins: -4
                            cursorShape: Qt.PointingHandCursor
                            onClicked: searchInput.text = ""
                        }
                    }
                }
            }

            // Clear Button
            Rectangle {
                Layout.preferredWidth: 68
                Layout.fillHeight: true
                radius: 12
                color: clearHover.hovered ? "#2A181D" : "#151519"
                border.color: "#26262C"
                border.width: 1

                HoverHandler { id: clearHover }
                Text {
                    anchors.centerIn: parent
                    text: "Clear"
                    color: clearHover.hovered ? "#F87171" : theme.text
                    font.pixelSize: 12
                    font.bold: true
                    font.family: theme.uiFont
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: clipboardTab.clearAllUnpinned()
                }
            }
        }

        // Empty State (Takes full remaining height cleanly)
        Rectangle {
            visible: filteredModel.count === 0
            Layout.fillWidth: true
            Layout.fillHeight: true
            radius: 14
            color: theme.cardBg
            border.color: theme.cardBorder
            border.width: 1

            Text {
                anchors.centerIn: parent
                text: clipboardTab.searchQuery !== "" ? "No matching clips found" : "Clipboard history is empty — copy text or an image to test"
                color: theme.textMuted
                font.pixelSize: 12
                font.family: theme.uiFont
            }
        }

        // Scrollable Clip List
        ListView {
            id: clipList
            visible: filteredModel.count > 0
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 7
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: filteredModel

            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
            delegate: Rectangle {
                width: clipList.width
                height: 48
                radius: 12
                color: (rowHover.hovered || copyBtnHover.hovered || pinBtnHover.hovered || delBtnHover.hovered) ? "#1B1B22" : "#131317"
                border.color: model.pinned ? Qt.rgba(0.66, 0.50, 0.98, 0.5) : "#222228"
                border.width: 1

                HoverHandler {
                    id: rowHover
                    cursorShape: Qt.PointingHandCursor
                }

                // TapHandler clicks the row without ever fighting child button cursors!
                TapHandler {
                    onTapped: clipboardTab.copyClip(model.clipId)
                }

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 8
                    anchors.rightMargin: 12
                    spacing: 12
                    // Left Thumbnail / Type Icon Box
                    Rectangle {
                        Layout.preferredWidth: 34
                        Layout.preferredHeight: 34
                        radius: 8
                        color: "#0C0C10"
                        border.color: "#222228"
                        border.width: 1
                        clip: true
                        Image {
                            anchors.fill: parent
                            source: model.isImage ? model.thumbPath : ""
                            asynchronous: true
                            sourceSize: Qt.size(64, 64)
                            fillMode: Image.PreserveAspectCrop
                            visible: !!model.isImage
                        }
                        Text {
                            visible: !model.isImage
                            anchors.centerIn: parent
                            text: "\uf0f6"
                            color: theme.accent
                            font.pixelSize: 14
                            font.family: theme.iconFont
                        }
                    }
                    // Center Two-Line Clip Text + Tag
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1
                        Text {
                            Layout.fillWidth: true
                            text: model.preview
                            color: theme.text
                            font.pixelSize: 12
                            font.bold: true
                            font.family: theme.uiFont
                            elide: Text.ElideRight
                            maximumLineCount: 1
                            textFormat: Text.PlainText
                        }
                        Row {
                            spacing: 6
                            Text {
                                text: model.timeStr || (model.isImage ? "Image" : "Text")
                                color: theme.textDim
                                font.pixelSize: 10
                                font.family: theme.uiFont
                                textFormat: Text.PlainText
                            }
                            Text {
                                visible: model.pinned
                                text: "· Pinned"
                                color: theme.accent
                                font.pixelSize: 10
                                font.bold: true
                                font.family: theme.uiFont
                            }
                        }
                    }
                    // Right Action Buttons: Copy | Pin | Delete (Using HoverHandler + TapHandler = zero cursor flicker)
                    Row {
                        spacing: 10
                        Layout.alignment: Qt.AlignVCenter

                        Item {
                            width: 24; height: 24
                            HoverHandler { id: copyBtnHover; cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: clipboardTab.copyClip(model.clipId) }
                            Text {
                                anchors.centerIn: parent
                                text: "\uf0c5"
                                color: copyBtnHover.hovered ? theme.accent : theme.textMuted
                                font.pixelSize: 12
                                font.family: theme.iconFont
                            }
                        }

                        Item {
                            width: 24; height: 24
                            HoverHandler { id: pinBtnHover; cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: clipboardTab.togglePin(model.clipId) }
                            Text {
                                anchors.centerIn: parent
                                text: "\uf08d"
                                color: model.pinned ? theme.accent : (pinBtnHover.hovered ? theme.text : theme.textMuted)
                                font.pixelSize: 12
                                font.family: theme.iconFont
                            }
                        }

                        Item {
                            width: 24; height: 24
                            HoverHandler { id: delBtnHover; cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: clipboardTab.deleteClip(model.clipId) }
                            Text {
                                anchors.centerIn: parent
                                text: "\uf1f8"
                                color: delBtnHover.hovered ? "#F87171" : theme.textMuted
                                font.pixelSize: 12
                                font.family: theme.iconFont
                            }
                        }
                    }
                }
            }
        }
    }
}
