import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell

Item {
    id: notifsTab
    width: parent.width
    height: parent.height

    property string timeFilter: "All"
    property var expandedGroups: ({})

    function toggleGroup(appName) {
        var next = Object.assign({}, expandedGroups);
        if (next[appName]) delete next[appName];
        else next[appName] = true;
        expandedGroups = next;
    }

    readonly property var groupedNotifs: {
        var list = (shell.notifHistory || []);
        var groups = {};
        var order = [];
        var now = Date.now();
        var dayMs = 86400000;

        for (var i = 0; i < list.length; i++) {
            var n = list[i];
            var age = now - (n.timestamp || now);
            if (timeFilter === "Today" && age > dayMs) continue;
            if (timeFilter === "Yesterday" && (age <= dayMs || age > dayMs * 2)) continue;
            if (timeFilter === "Older" && age <= dayMs * 2) continue;

            var app = n.appName || "System";
            if (!groups[app]) {
                groups[app] = { appName: app, items: [], latestTime: n.timestamp || now };
                order.push(app);
            }
            groups[app].items.push(n);
        }

        var res = [];
        for (var g = 0; g < order.length; g++) res.push(groups[order[g]]);
        return res;
    }

    function timeAgo(ts) {
        var diffSec = Math.max(1, Math.floor((Date.now() - ts) / 1000));
        if (diffSec < 60) return "Just now";
        if (diffSec < 3600) return Math.floor(diffSec / 60) + "m ago";
        if (diffSec < 86400) return Math.floor(diffSec / 3600) + "h ago";
        return Math.floor(diffSec / 86400) + "d ago";
    }

    function urgencyColor(u) {
        if (u >= 2) return "#FF6B6B";
        if (u === 0) return "#8E8E93";
        return theme.accent;
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 18
        anchors.rightMargin: 18
        anchors.topMargin: 10
        anchors.bottomMargin: 14
        spacing: 10

        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: 32
            spacing: 10

            Text {
                text: "Notifications"
                color: theme.text
                font.pixelSize: 16
                font.bold: true
                font.family: theme.uiFont
                Layout.alignment: Qt.AlignVCenter
            }

            Rectangle {
                visible: (shell.notifHistory || []).length > 0
                Layout.alignment: Qt.AlignVCenter
                implicitWidth: countLabel.implicitWidth + 14
                implicitHeight: 20
                radius: 10
                color: "#2A2633"
                border.color: "#4A3F63"
                border.width: 1



                Text {
                    id: countLabel
                    anchors.centerIn: parent
                    text: (shell.notifHistory || []).length
                    color: "#D8CCFF"
                    font.pixelSize: 10
                    font.bold: true
                    font.family: theme.uiFont
                }
            }

            Item { Layout.fillWidth: true }

            Rectangle {
                Layout.alignment: Qt.AlignVCenter
                implicitWidth: dndRow.implicitWidth + 18
                implicitHeight: 28
                radius: 14
                color: shell.dndEnabled ? Qt.rgba(theme.accent.r, theme.accent.g, theme.accent.b, 0.18) : "#1A1A1F"
                border.color: shell.dndEnabled ? Qt.rgba(theme.accent.r, theme.accent.g, theme.accent.b, 0.45) : "#2E2E35"
                border.width: 1



                Row {
                    id: dndRow
                    anchors.centerIn: parent
                    spacing: 6
                    Text {
                        text: shell.dndEnabled ? "\uf1f6" : "\uf0f3"
                        color: shell.dndEnabled ? theme.accent : theme.textMuted
                        font.pixelSize: 10
                        font.family: theme.iconFont
                        anchors.verticalCenter: parent.verticalCenter
                    }
                    Text {
                        text: shell.dndEnabled ? "Focus" : "Alerts"
                        color: shell.dndEnabled ? theme.accent : theme.textMuted
                        font.pixelSize: 10
                        font.family: theme.uiFont
                        font.weight: Font.Medium
                        anchors.verticalCenter: parent.verticalCenter
                    }
                }

                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: shell.dndEnabled = !shell.dndEnabled }
            }

            Rectangle {
                Layout.alignment: Qt.AlignVCenter
                width: 28; height: 26; radius: 13
                color: clearHover.hovered ? "#3A1F24" : "#1A1A1F"
                border.color: clearHover.hovered ? "#7F3A44" : "#2A2A30"
                border.width: 1
                scale: clearHover.hovered ? 1.03 : 1.0
                Behavior on color { ColorAnimation { duration: 120 } }
                Behavior on border.color { ColorAnimation { duration: 120 } }
                Behavior on scale { NumberAnimation { duration: 120 } }

                HoverHandler { id: clearHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: shell.clearAllNotifications() }

                Text {
                    anchors.centerIn: parent
                    text: "\uf2ed"
                    color: clearHover.hovered ? "#FCA5A5" : theme.textMuted
                    font.pixelSize: 11
                    font.family: theme.iconFont
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 34
            radius: 12
            color: "#151519"
            border.color: "#2C2C33"
            border.width: 1



            RowLayout {
                anchors.fill: parent
                anchors.margins: 3
                spacing: 4

                Repeater {
                    model: ["All", "Today", "Yesterday", "Older"]

                    Rectangle {
                        readonly property bool active: notifsTab.timeFilter === modelData
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        radius: 8
                        color: active ? "#E7E7EC" : (segHover.hovered ? "#1E1E24" : "transparent")
                        border.color: active ? "#F2F2F5" : "transparent"
                        border.width: 1

                        Behavior on color { ColorAnimation { duration: 120 } }

                        HoverHandler { id: segHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: notifsTab.timeFilter = modelData }

                        Text {
                            anchors.centerIn: parent
                            text: modelData
                            color: active ? "#111114" : theme.textMuted
                            font.pixelSize: 11
                            font.bold: active
                            font.family: theme.uiFont
                        }
                    }
                }
            }
        }

        Item {
            visible: notifsTab.groupedNotifs.length === 0
            Layout.fillWidth: true
            Layout.fillHeight: true

            Column {
                anchors.centerIn: parent
                spacing: 10
                width: parent.width

                Rectangle {
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: 54; height: 54; radius: 27
                    color: "#18181D"
                    border.color: "#2A2A31"
                    border.width: 1

                    Text {
                        anchors.centerIn: parent
                        text: shell.dndEnabled ? "\uf1f6" : "\uf0a2"
                        color: shell.dndEnabled ? theme.accent : "#7F7F87"
                        font.pixelSize: 20
                        font.family: theme.iconFont
                    }
                }

                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: shell.dndEnabled ? "Focus is on" : "No New Notifications"
                    color: theme.text
                    font.pixelSize: 14
                    font.bold: true
                    font.family: theme.uiFont
                }

                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: shell.dndEnabled ? "Alerts are muted while Do Not Disturb is enabled."
                                         : "You're all caught up."
                    color: theme.textMuted
                    font.pixelSize: 11
                    font.family: theme.uiFont
                    horizontalAlignment: Text.AlignHCenter
                    wrapMode: Text.WordWrap
                    width: Math.min(320, parent.width - 20)
                }
            }
        }

        ListView {
            visible: notifsTab.groupedNotifs.length > 0
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 8
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: notifsTab.groupedNotifs
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }

            delegate: Rectangle {
                id: notifCard
                required property var modelData
                required property int index
                width: ListView.view.width
                height: cardCol.implicitHeight + 18
                radius: 16
                color: "#17171B"
                border.color: cardHover.hovered ? "#3A3A42" : "#2A2A31"
                border.width: 1

                readonly property var items: modelData.items || []
                readonly property var headItem: items.length > 0 ? items[0] : ({})
                readonly property bool hasMore: items.length > 1
                readonly property bool isExp: !!notifsTab.expandedGroups[modelData.appName]

                Behavior on border.color { ColorAnimation { duration: 120 } }

                HoverHandler { id: cardHover }



                ColumnLayout {
                    id: cardCol
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.top: parent.top
                    anchors.margins: 10
                    spacing: 8

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10

                        Rectangle {
                            Layout.alignment: Qt.AlignTop
                            width: 34; height: 34; radius: 10
                            color: "#24242A"
                            border.color: "#3A3A42"
                            border.width: 1

                            Text {
                                anchors.centerIn: parent
                                text: "\uf0f3"
                                color: notifsTab.urgencyColor(headItem.urgency)
                                font.pixelSize: 13
                                font.family: theme.iconFont
                            }
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            Layout.alignment: Qt.AlignVCenter
                            spacing: 2

                            RowLayout {
                                Layout.fillWidth: true
                                spacing: 6

                                Text {
                                    text: modelData.appName
                                    color: theme.text
                                    font.pixelSize: 12
                                    font.bold: true
                                    font.family: theme.uiFont
                                    elide: Text.ElideRight
                                    Layout.fillWidth: true
                                }

                                Text {
                                    text: notifsTab.timeAgo(modelData.latestTime)
                                    color: theme.textDim
                                    font.pixelSize: 10
                                    font.family: theme.uiFont
                                    Layout.alignment: Qt.AlignVCenter
                                }
                            }

                            Text {
                                Layout.fillWidth: true
                                text: headItem.summary || "Notification"
                                color: "#E2E2E7"
                                font.pixelSize: 11
                                font.weight: Font.Medium
                                font.family: theme.uiFont
                                wrapMode: Text.WordWrap
                                maximumLineCount: 2
                                elide: Text.ElideRight
                            }

                            Text {
                                visible: (headItem.body || "") !== ""
                                Layout.fillWidth: true
                                text: headItem.body || ""
                                color: theme.textMuted
                                font.pixelSize: 10
                                font.family: theme.uiFont
                                wrapMode: Text.WordWrap
                                maximumLineCount: isExp ? 8 : 2
                                elide: Text.ElideRight
                            }
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        Layout.leftMargin: 44
                        spacing: 8

                        Rectangle {
                            visible: hasMore
                            implicitWidth: moreLabel.implicitWidth + 14
                            implicitHeight: 20
                            radius: 10
                            color: moreHover.hovered ? "#2A2A30" : "#1E1E23"
                            border.color: moreHover.hovered ? "#44444D" : "#33333B"
                            border.width: 1

                            HoverHandler { id: moreHover; cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: notifsTab.toggleGroup(modelData.appName) }

                            Row {
                                anchors.centerIn: parent
                                spacing: 5
                                Text {
                                    id: moreLabel
                                    text: isExp ? "Show less" : (items.length - 1) + " more"
                                    color: theme.textMuted
                                    font.pixelSize: 9
                                    font.family: theme.uiFont
                                }
                                Text {
                                    text: isExp ? "\uf077" : "\uf078"
                                    color: theme.textMuted
                                    font.pixelSize: 8
                                    font.family: theme.iconFont
                                    anchors.verticalCenter: parent.verticalCenter
                                }
                            }
                        }

                        Item { Layout.fillWidth: true }

                        Text {
                            text: "Clear"
                            color: dismissHover.hovered ? "#F87171" : "#8A8A93"
                            font.pixelSize: 9
                            font.family: theme.uiFont
                            visible: true
                        }

                        Rectangle {
                            implicitWidth: 22
                            implicitHeight: 20
                            radius: 10
                            color: dismissHover.hovered ? "#3A1F24" : "transparent"
                            border.color: dismissHover.hovered ? "#6B343C" : "transparent"
                            border.width: 1

                            HoverHandler { id: dismissHover; cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: shell.dismissAppNotifications(modelData.appName) }

                            Text {
                                anchors.centerIn: parent
                                text: "\uf00d"
                                color: dismissHover.hovered ? "#F87171" : "#8A8A93"
                                font.pixelSize: 10
                                font.family: theme.iconFont
                            }
                        }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        Layout.leftMargin: 44
                        spacing: 0
                        visible: isExp && hasMore

                        Repeater {
                            model: isExp ? notifCard.items.slice(1) : []

                            ColumnLayout {
                                id: extraNotif
                                required property var modelData
                                Layout.fillWidth: true
                                spacing: 4

                                Rectangle {
                                    Layout.fillWidth: true
                                    Layout.topMargin: 6
                                    Layout.bottomMargin: 6
                                    height: 1
                                    color: "#2A2A31"
                                }

                                RowLayout {
                                    Layout.fillWidth: true
                                    spacing: 8

                                    Text {
                                        Layout.fillWidth: true
                                        text: (extraNotif.modelData && extraNotif.modelData.summary) || "Notification"
                                        color: "#E2E2E7"
                                        font.pixelSize: 10
                                        font.bold: true
                                        font.family: theme.uiFont
                                        elide: Text.ElideRight
                                    }

                                    Text {
                                        text: notifsTab.timeAgo((extraNotif.modelData && extraNotif.modelData.timestamp) || Date.now())
                                        color: theme.textDim
                                        font.pixelSize: 9
                                        font.family: theme.uiFont
                                    }
                                }

                                Text {
                                    visible: ((extraNotif.modelData && extraNotif.modelData.body) || "") !== ""
                                    Layout.fillWidth: true
                                    text: (extraNotif.modelData && extraNotif.modelData.body) || ""
                                    color: notifsTab ? theme.textMuted : theme.textMuted
                                    font.pixelSize: 10
                                    font.family: notifsTab ? theme.uiFont : theme.uiFont
                                    wrapMode: Text.WordWrap
                                    maximumLineCount: 4
                                    elide: Text.ElideRight
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
