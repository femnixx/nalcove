import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell

Item {
    id: calendarTab

    width: parent.width
    height: parent.height

    property int viewYear: new Date().getFullYear()
    property int viewMonth: new Date().getMonth()

    readonly property var monthNames: [
        "January", "February", "March", "April", "May", "June",
        "July", "August", "September", "October", "November", "December"
    ]
    readonly property var dayHeaders: ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]

    function dateKey(y, m, d) {
        var mm = (m + 1 < 10 ? "0" : "") + (m + 1);
        var dd = (d < 10 ? "0" : "") + d;
        return y + "-" + mm + "-" + dd;
    }

    function parseSelectedDate() {
        var parts = (shell.selectedCalendarDate || "").split("-");
        if (parts.length === 3) {
            return new Date(parseInt(parts[0], 10), parseInt(parts[1], 10) - 1, parseInt(parts[2], 10));
        }
        return new Date();
    }

    onVisibleChanged: {
        if (visible) {
            var d = parseSelectedDate();
            viewYear = d.getFullYear();
            viewMonth = d.getMonth();
        }
    }

    Component.onCompleted: {
        var d = parseSelectedDate();
        viewYear = d.getFullYear();
        viewMonth = d.getMonth();
    }

    readonly property var gridCells: {
        var firstDayOfWeek = new Date(viewYear, viewMonth, 1).getDay();
        var daysInCurrent = new Date(viewYear, viewMonth + 1, 0).getDate();
        var daysInPrev = new Date(viewYear, viewMonth, 0).getDate();

        var cells = [];
        for (var p = firstDayOfWeek - 1; p >= 0; p--) {
            var py = viewMonth === 0 ? viewYear - 1 : viewYear;
            var pm = viewMonth === 0 ? 11 : viewMonth - 1;
            var pd = daysInPrev - p;
            cells.push({ day: pd, inMonth: false, key: dateKey(py, pm, pd) });
        }
        for (var c = 1; c <= daysInCurrent; c++) {
            cells.push({ day: c, inMonth: true, key: dateKey(viewYear, viewMonth, c) });
        }
        var trailing = 1;
        while (cells.length < 42) {
            var ny = viewMonth === 11 ? viewYear + 1 : viewYear;
            var nm = viewMonth === 11 ? 0 : viewMonth + 1;
            cells.push({ day: trailing, inMonth: false, key: dateKey(ny, nm, trailing) });
            trailing++;
        }
        return cells;
    }

    readonly property var activeDayEvents: shell.calendarEvents[shell.selectedCalendarDate] || []

    function prevMonth() {
        if (viewMonth === 0) { viewMonth = 11; viewYear--; }
        else viewMonth--;
    }

    function nextMonth() {
        if (viewMonth === 11) { viewMonth = 0; viewYear++; }
        else viewMonth++;
    }

    function addReminder(titleText, timeText) {
        var cleanTitle = titleText.trim();
        if (cleanTitle === "") return;
        var key = shell.selectedCalendarDate;
        var nextMap = Object.assign({}, shell.calendarEvents);
        var list = (nextMap[key] || []).slice();
        var newId = String(Date.now());
        list.push({
            id: newId,
            title: cleanTitle,
            time: timeText.trim()
        });
        nextMap[key] = list;
        shell.saveCalendarEvents(nextMap);
        shell.focusedReminderId = newId;
    }

    function removeReminder(remId) {
        var key = shell.selectedCalendarDate;
        var nextMap = Object.assign({}, shell.calendarEvents);
        var list = (nextMap[key] || []).filter(function(item) { return item.id !== remId; });
        if (list.length === 0) delete nextMap[key];
        else nextMap[key] = list;
        shell.saveCalendarEvents(nextMap);
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 8
        anchors.bottomMargin: 14
        spacing: 12

        Rectangle {
            Layout.preferredWidth: 395
            Layout.fillHeight: true
            color: theme.cardBg
            radius: 18
            border.color: theme.cardBorder
            border.width: 1

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 12
                spacing: 6

                Text {
                    text: Qt.formatDate(calendarTab.parseSelectedDate(), "dddd, MM/dd/yyyy")
                    color: theme.textMuted
                    font.pixelSize: 11
                    font.family: theme.uiFont
                }

                RowLayout {
                    Layout.fillWidth: true
                    height: 24

                    Item {
                        width: 24; height: 24
                        HoverHandler { id: prevHov; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: calendarTab.prevMonth() }
                        Text {
                            anchors.centerIn: parent
                            text: "\uf053"
                            color: prevHov.hovered ? theme.accent : theme.textMuted
                            font.pixelSize: 11
                            font.family: theme.iconFont
                        }
                    }

                    Text {
                        Layout.fillWidth: true
                        horizontalAlignment: Text.AlignHCenter
                        text: calendarTab.monthNames[calendarTab.viewMonth] + " " + calendarTab.viewYear
                        color: theme.text
                        font.pixelSize: 14
                        font.bold: true
                        font.family: theme.uiFont
                    }

                    Item {
                        width: 24; height: 24
                        HoverHandler { id: nextHov; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: calendarTab.nextMonth() }
                        Text {
                            anchors.centerIn: parent
                            text: "\uf054"
                            color: nextHov.hovered ? theme.accent : theme.textMuted
                            font.pixelSize: 11
                            font.family: theme.iconFont
                        }
                    }
                }

                Row {
                    Layout.fillWidth: true
                    Repeater {
                        model: calendarTab.dayHeaders
                        Text {
                            width: Math.floor((395 - 24) / 7)
                            horizontalAlignment: Text.AlignHCenter
                            text: modelData
                            color: theme.textDim
                            font.pixelSize: 10
                            font.bold: true
                            font.family: theme.uiFont
                        }
                    }
                }

                Grid {
                    id: daysGrid
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    columns: 7

                    readonly property real cellW: Math.floor(width / 7)
                    readonly property real cellH: Math.floor(height / 6)

                    Repeater {
                        model: calendarTab.gridCells

                        Item {
                            width: daysGrid.cellW
                            height: daysGrid.cellH

                            readonly property bool isSelected: modelData.key === shell.selectedCalendarDate
                            readonly property bool hasEvents: (shell.calendarEvents[modelData.key] || []).length > 0

                            Rectangle {
                                width: 32
                                height: 24
                                radius: 7
                                anchors.centerIn: parent
                                color: isSelected ? theme.accent : "transparent"

                                Text {
                                    anchors.centerIn: parent
                                    text: modelData.day
                                    color: isSelected ? "#050505"
                                         : (modelData.inMonth ? theme.text : theme.textDim)
                                    font.pixelSize: 11
                                    font.bold: isSelected || modelData.inMonth
                                    font.family: theme.uiFont
                                }

                                Rectangle {
                                    visible: hasEvents && !isSelected
                                    width: 4
                                    height: 4
                                    radius: 2
                                    color: theme.accent
                                    anchors.bottom: parent.bottom
                                    anchors.bottomMargin: 1
                                    anchors.horizontalCenter: parent.horizontalCenter
                                }
                            }

                            TapHandler {
                                onTapped: {
                                    shell.selectedCalendarDate = modelData.key;
                                    shell.focusedReminderId = "";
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

                    Text {
                        Layout.fillWidth: true
                        text: Qt.formatDate(calendarTab.parseSelectedDate(), "dddd d MMMM")
                        color: theme.text
                        font.pixelSize: 15
                        font.bold: true
                        font.family: theme.uiFont
                        elide: Text.ElideRight
                    }

                    Text {
                        visible: calendarTab.activeDayEvents.length > 0
                        text: calendarTab.activeDayEvents.length + (calendarTab.activeDayEvents.length === 1 ? " reminder" : " reminders")
                        color: theme.accent
                        font.pixelSize: 11
                        font.bold: true
                        font.family: theme.uiFont
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 34
                    Layout.maximumHeight: 34
                    spacing: 8

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        radius: 10
                        color: "#151519"
                        border.color: remTitleInput.activeFocus ? theme.accent : "#26262C"
                        border.width: 1

                        TextInput {
                            id: remTitleInput
                            anchors.fill: parent
                            anchors.leftMargin: 10
                            anchors.rightMargin: 10
                            verticalAlignment: TextInput.AlignVCenter
                            color: theme.text
                            font.pixelSize: 11
                            font.family: theme.uiFont
                            clip: true
                            Keys.onReturnPressed: {
                                calendarTab.addReminder(remTitleInput.text, remTimeInput.text);
                                remTitleInput.text = "";
                                remTimeInput.text = "";
                            }
                        }

                        Text {
                            visible: remTitleInput.text === ""
                            text: "Add a reminder and press Enter..."
                            color: theme.textDim
                            font.pixelSize: 11
                            font.family: theme.uiFont
                            anchors.verticalCenter: parent.verticalCenter
                        }
                    }

                    Rectangle {
                        Layout.preferredWidth: 68
                        Layout.fillHeight: true
                        radius: 10
                        color: "#151519"
                        border.color: remTimeInput.activeFocus ? theme.accent : "#26262C"
                        border.width: 1

                        TextInput {
                            id: remTimeInput
                            anchors.fill: parent
                            horizontalAlignment: TextInput.AlignHCenter
                            verticalAlignment: TextInput.AlignVCenter
                            color: theme.accent
                            font.pixelSize: 11
                            font.bold: true
                            font.family: theme.uiFont
                            clip: true
                            Keys.onReturnPressed: {
                                calendarTab.addReminder(remTitleInput.text, remTimeInput.text);
                                remTitleInput.text = "";
                                remTimeInput.text = "";
                            }
                        }

                        Text {
                            visible: remTimeInput.text === ""
                            text: "Time"
                            color: theme.textDim
                            font.pixelSize: 11
                            font.family: theme.uiFont
                            anchors.centerIn: parent
                        }
                    }

                    Rectangle {
                        Layout.preferredWidth: 34
                        Layout.fillHeight: true
                        radius: 10
                        color: theme.accent

                        Text {
                            anchors.centerIn: parent
                            text: "\uf067"
                            color: "#050505"
                            font.pixelSize: 12
                            font.family: theme.iconFont
                        }

                        TapHandler {
                            onTapped: {
                                calendarTab.addReminder(remTitleInput.text, remTimeInput.text);
                                remTitleInput.text = "";
                                remTimeInput.text = "";
                            }
                        }
                    }
                }

                Item {
                    visible: calendarTab.activeDayEvents.length === 0
                    Layout.fillWidth: true
                    Layout.fillHeight: true

                    Text {
                        anchors.top: parent.top
                        anchors.topMargin: 4
                        text: "No events."
                        color: theme.textMuted
                        font.pixelSize: 12
                        font.family: theme.uiFont
                    }
                }

                ListView {
                    visible: calendarTab.activeDayEvents.length > 0
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 7
                    clip: true
                    boundsBehavior: Flickable.StopAtBounds
                    model: calendarTab.activeDayEvents

                    delegate: Rectangle {
                        width: ListView.view.width
                        height: 40
                        radius: 11

                        readonly property bool isFocused: shell.focusedReminderId !== "" && shell.focusedReminderId === modelData.id

                        color: isFocused ? "#231D33" : "#15151A"
                        border.color: isFocused ? theme.accent : "#24242C"
                        border.width: isFocused ? 2 : 1

                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 12
                            anchors.rightMargin: 10
                            spacing: 10

                            Rectangle {
                                width: 6
                                height: 6
                                radius: 3
                                color: theme.accent
                            }

                            Text {
                                Layout.fillWidth: true
                                text: modelData.title
                                color: theme.text
                                font.pixelSize: 12
                                font.bold: true
                                font.family: theme.uiFont
                                elide: Text.ElideRight
                            }

                            Rectangle {
                                visible: (modelData.time || "") !== ""
                                width: timeBadgeTxt.implicitWidth + 12
                                height: 20
                                radius: 6
                                color: theme.chipActiveBg

                                Text {
                                    id: timeBadgeTxt
                                    anchors.centerIn: parent
                                    text: modelData.time || ""
                                    color: theme.accent
                                    font.pixelSize: 10
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                            }

                            Item {
                                width: 22; height: 22
                                TapHandler { onTapped: calendarTab.removeReminder(modelData.id) }
                                Text {
                                    anchors.centerIn: parent
                                    text: "\uf00d"
                                    color: "#F87171"
                                    font.pixelSize: 11
                                    font.family: theme.iconFont
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
