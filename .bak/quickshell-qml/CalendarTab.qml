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
    property string selectedDateKey: Qt.formatDate(new Date(), "yyyy-MM-dd")

    // Toggleable Time Picker state: when unselected (false), defaults to current local time
    property bool timeSelected: false
    property bool use24Hour: true
    property int pickedHour: new Date().getHours()
    property int pickedMinute: new Date().getMinutes()
    property string pickedAmPm: new Date().getHours() >= 12 ? "PM" : "AM"

    readonly property bool dropdownOpen: timePopup.visible

    SystemClock {
        id: localClock
        enabled: true
        precision: SystemClock.Minutes
    }

    readonly property string defaultLocalTimeStr: {
        return use24Hour
            ? Qt.formatTime(localClock.date, "HH:mm")
            : Qt.formatTime(localClock.date, "h:mm AP");
    }

    readonly property string effectiveTimeStr: {
        if (!timeSelected) return defaultLocalTimeStr;
        var hh = (pickedHour < 10 ? "0" : "") + pickedHour;
        var mm = (pickedMinute < 10 ? "0" : "") + pickedMinute;
        return use24Hour ? (hh + ":" + mm) : (pickedHour + ":" + mm + " " + pickedAmPm);
    }

    readonly property string monthYearLabel: {
        var d = new Date(viewYear, viewMonth, 1);
        return Qt.formatDate(d, "MMMM yyyy");
    }

    readonly property string selectedHeaderLabel: {
        var parts = selectedDateKey.split("-");
        if (parts.length !== 3) return selectedDateKey;
        var d = new Date(parseInt(parts[0], 10), parseInt(parts[1], 10) - 1, parseInt(parts[2], 10));
        return Qt.formatDate(d, "dddd d MMMM");
    }

    readonly property var selectedReminders: {
        var raw = shell.calendarEvents ? shell.calendarEvents[selectedDateKey] : null;
        if (!raw) return [];
        // Handle legacy single-object entries seamlessly by wrapping into an array
        if (!Array.isArray(raw)) return [raw];
        return raw;
    }

    // Build 42-day (6 rows x 7 cols) calendar matrix
    readonly property var calendarCells: {
        var firstDay = new Date(viewYear, viewMonth, 1);
        var startWeekday = firstDay.getDay(); // 0=Sun .. 6=Sat
        var daysInMonth = new Date(viewYear, viewMonth + 1, 0).getDate();
        var prevMonthDays = new Date(viewYear, viewMonth, 0).getDate();
        var todayKey = Qt.formatDate(localClock.date, "yyyy-MM-dd");

        var cells = [];
        for (var i = 0; i < 42; i++) {
            var dayNum = 0;
            var cellMonth = viewMonth;
            var cellYear = viewYear;
            var inCurrentMonth = false;

            if (i < startWeekday) {
                dayNum = prevMonthDays - startWeekday + i + 1;
                cellMonth = viewMonth - 1;
                if (cellMonth < 0) { cellMonth = 11; cellYear--; }
            } else if (i < startWeekday + daysInMonth) {
                dayNum = i - startWeekday + 1;
                inCurrentMonth = true;
            } else {
                dayNum = i - (startWeekday + daysInMonth) + 1;
                cellMonth = viewMonth + 1;
                if (cellMonth > 11) { cellMonth = 0; cellYear++; }
            }

            var mm = (cellMonth + 1 < 10 ? "0" : "") + (cellMonth + 1);
            var dd = (dayNum < 10 ? "0" : "") + dayNum;
            var key = cellYear + "-" + mm + "-" + dd;
            var rawEvs = shell.calendarEvents ? shell.calendarEvents[key] : null;
            var evCount = Array.isArray(rawEvs) ? rawEvs.length : (rawEvs ? 1 : 0);

            cells.push({
                dayNum: dayNum,
                dateKey: key,
                inMonth: inCurrentMonth,
                isToday: key === todayKey,
                eventCount: evCount
            });
        }
        return cells;
    }

    function prevMonth() {
        if (viewMonth === 0) { viewMonth = 11; viewYear--; }
        else viewMonth--;
    }

    function nextMonth() {
        if (viewMonth === 11) { viewMonth = 0; viewYear++; }
        else viewMonth++;
    }

    function addReminder(rawTitle) {
        var t = rawTitle.trim();
        if (t === "") return;

        var chosenTime = effectiveTimeStr;
        var currentEvents = shell.calendarEvents || {};
        var map = {};
        var keys = Object.keys(currentEvents);
        for (var i = 0; i < keys.length; i++) {
            var k = keys[i];
            var val = currentEvents[k];
            map[k] = Array.isArray(val) ? val.slice() : (val ? [val] : []);
        }

        var list = map[selectedDateKey] ? map[selectedDateKey].slice() : [];
        list.push({
            id: Date.now() + "-" + Math.floor(Math.random() * 100000),
            title: t,
            time: chosenTime
        });

        // Keep reminders sorted chronologically by time string
        list.sort(function(a, b) {
            return (a.time || "").localeCompare(b.time || "");
        });

        map[selectedDateKey] = list;
        shell.calendarEvents = map;

        if (typeof shell.saveCalendarEvents === "function") {
            shell.saveCalendarEvents();
        }
    }

    function removeReminder(remId, remIndex) {
        var currentEvents = shell.calendarEvents || {};
        var map = {};
        var keys = Object.keys(currentEvents);
        for (var i = 0; i < keys.length; i++) {
            var k = keys[i];
            var val = currentEvents[k];
            map[k] = Array.isArray(val) ? val.slice() : (val ? [val] : []);
        }

        var list = (map[selectedDateKey] || []).filter(function(item, idx) {
            if (remId !== undefined && remId !== null && item.id !== undefined) {
                return item.id !== remId;
            }
            return idx !== remIndex;
        });

        if (list.length > 0) map[selectedDateKey] = list;
        else delete map[selectedDateKey];

        shell.calendarEvents = map;
        if (typeof shell.saveCalendarEvents === "function") {
            shell.saveCalendarEvents();
        }
    }

    // ---- 2-Column Calendar & Reminders Bento Layout ----
    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 8
        anchors.bottomMargin: 14
        spacing: 12

        // LEFT COLUMN: Month Calendar Grid Card (330px)
        Rectangle {
            Layout.preferredWidth: 330
            Layout.minimumWidth: 330
            Layout.maximumWidth: 330
            Layout.fillHeight: true
            radius: 18
            color: theme.cardBg
            border.color: theme.cardBorder
            border.width: 1

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 14
                spacing: 8

                // Top Date Breadcrumb
                Text {
                    text: Qt.formatDate(localClock.date, "dddd, M/d/yyyy")
                    color: theme.textMuted
                    font.pixelSize: 10
                    font.family: theme.uiFont
                }

                // Month Navigation Header (< December 2026 >)
                RowLayout {
                    Layout.fillWidth: true

                    Item {
                        width: 24; height: 24
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: calendarTab.prevMonth() }
                        Text { anchors.centerIn: parent; text: "\uf053"; color: theme.textMuted; font.pixelSize: 11; font.family: theme.iconFont }
                    }

                    Text {
                        Layout.fillWidth: true
                        horizontalAlignment: Text.AlignHCenter
                        text: calendarTab.monthYearLabel
                        color: theme.text
                        font.pixelSize: 14
                        font.bold: true
                        font.family: theme.uiFont
                    }

                    Item {
                        width: 24; height: 24
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: calendarTab.nextMonth() }
                        Text { anchors.centerIn: parent; text: "\uf054"; color: theme.textMuted; font.pixelSize: 11; font.family: theme.iconFont }
                    }
                }

                // 7-Column Weekday Headers (Sun .. Sat)
                GridLayout {
                    Layout.fillWidth: true
                    columns: 7
                    columnSpacing: 4

                    Repeater {
                        model: ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
                        Text {
                            Layout.fillWidth: true
                            horizontalAlignment: Text.AlignHCenter
                            text: modelData
                            color: theme.textMuted
                            font.pixelSize: 10
                            font.bold: true
                            font.family: theme.uiFont
                        }
                    }
                }

                // 7-Column x 6-Row Date Cells Grid
                GridLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    columns: 7
                    rowSpacing: 3
                    columnSpacing: 4

                    Repeater {
                        model: calendarTab.calendarCells

                        Rectangle {
                            required property var modelData
                            Layout.fillWidth: true
                            Layout.fillHeight: true
                            radius: 8
                            readonly property bool isSel: calendarTab.selectedDateKey === modelData.dateKey
                            color: isSel ? theme.accent
                                 : (modelData.isToday ? theme.chipActiveBg : (dayHov.hovered ? "#1C1C24" : "transparent"))
                            border.color: modelData.isToday && !isSel ? theme.accent : "transparent"
                            border.width: 1
                            HoverHandler { id: dayHov; cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: calendarTab.selectedDateKey = modelData.dateKey }
                            Column {
                                anchors.centerIn: parent
                                spacing: 2
                                Text {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    text: modelData.dayNum
                                    color: isSel ? "#050505"
                                         : (modelData.inMonth ? theme.text : theme.textDim)
                                    font.pixelSize: 11
                                    font.bold: isSel || modelData.isToday
                                    font.family: theme.uiFont
                                }
                                // Up to 3 dots showing multiple reminders on that date
                                Row {
                                    visible: modelData.eventCount > 0
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    spacing: 2
                                    Repeater {
                                        model: Math.min(3, modelData.eventCount)
                                        Rectangle {
                                            width: 4; height: 4; radius: 2
                                            color: isSel ? "#050505" : theme.accent
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        // RIGHT COLUMN: Selected Day Reminders + Toggleable Local/Custom Time Picker
        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            radius: 18
            color: theme.cardBg
            border.color: theme.cardBorder
            border.width: 1
            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 16
                spacing: 12
                // Selected Day Title + Reminder Count Badge
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8
                    Text {
                        text: calendarTab.selectedHeaderLabel
                        color: theme.text
                        font.pixelSize: 16
                        font.bold: true
                        font.family: theme.uiFont
                    }
                    Rectangle {
                        visible: calendarTab.selectedReminders.length > 0
                        width: countLbl.implicitWidth + 12
                        height: 20
                        radius: 10
                        color: theme.chipActiveBg
                        Text {
                            id: countLbl
                            anchors.centerIn: parent
                            text: calendarTab.selectedReminders.length
                            color: theme.accent
                            font.pixelSize: 10
                            font.bold: true
                            font.family: theme.uiFont
                        }
                    }
                    Item { Layout.fillWidth: true }
                }
                // Add Reminder Input + Toggleable Time Pill + Add Button
                RowLayout {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 38
                    Layout.maximumHeight: 38
                    spacing: 8
                    Rectangle {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        radius: 10
                        color: "#151519"
                        border.color: remInput.activeFocus ? theme.accent : "#26262C"
                        border.width: 1
                        TextInput {
                            id: remInput
                            anchors.fill: parent
                            anchors.leftMargin: 12
                            anchors.rightMargin: 12
                            verticalAlignment: TextInput.AlignVCenter
                            color: theme.text
                            font.pixelSize: 12
                            font.family: theme.uiFont
                            clip: true
                            Keys.onReturnPressed: {
                                calendarTab.addReminder(remInput.text);
                                remInput.text = "";
                                timePopup.close();
                            }
                            Text {
                                visible: remInput.text === ""
                                text: "Add a reminder and press Enter..."
                                color: theme.textDim
                                font.pixelSize: 12
                                font.family: theme.uiFont
                                anchors.verticalCenter: parent.verticalCenter
                            }
                        }
                    }
                    // Toggleable Time Pill
                    Rectangle {
                        id: timePillBtn
                        Layout.preferredWidth: timePillRow.implicitWidth + 20
                        Layout.fillHeight: true
                        radius: 10
                        color: calendarTab.timeSelected ? theme.chipActiveBg : "#151519"
                        border.color: (calendarTab.timeSelected || timePopup.visible) ? theme.accent : "#26262C"
                        border.width: 1
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler {
                            onTapped: {
                                if (!calendarTab.timeSelected) {
                                    var now = new Date();
                                    calendarTab.pickedMinute = now.getMinutes();
                                    if (calendarTab.use24Hour) {
                                        calendarTab.pickedHour = now.getHours();
                                        hourDrum.currentIndex = calendarTab.pickedHour;
                                    } else {
                                        var h24 = now.getHours();
                                        calendarTab.pickedAmPm = h24 >= 12 ? "PM" : "AM";
                                        var h12 = h24 % 12;
                                        if (h12 === 0) h12 = 12;
                                        calendarTab.pickedHour = h12;
                                        hourDrum.currentIndex = h12 - 1;
                                    }
                                    minDrum.currentIndex = calendarTab.pickedMinute;
                                    calendarTab.timeSelected = true;
                                    timePopup.open();
                                } else if (timePopup.visible) {
                                    timePopup.close();
                                } else {
                                    calendarTab.timeSelected = false;
                                }
                            }
                        }
                        Row {
                            id: timePillRow
                            anchors.centerIn: parent
                            spacing: 5
                            Text {
                                text: "\uf017"
                                color: calendarTab.timeSelected ? theme.accent : theme.textMuted
                                font.pixelSize: 11
                                font.family: theme.iconFont
                                anchors.verticalCenter: parent.verticalCenter
                            }
                            Text {
                                text: calendarTab.effectiveTimeStr
                                color: calendarTab.timeSelected ? theme.accent : theme.textMuted
                                font.pixelSize: 11
                                font.bold: calendarTab.timeSelected
                                font.family: theme.uiFont
                                anchors.verticalCenter: parent.verticalCenter
                            }
                        }
                    }
                    // Stopwatch-Style Drag & Scroll Wheel Popup
                    Popup {
                        id: timePopup
                        y: parent.height + 6
                        x: -110
                        width: 226
                        height: 205
                        padding: 10
                        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent
                        background: Rectangle {
                            color: "#131318"
                            radius: 14
                            border.color: theme.accent
                            border.width: 1
                        }
                        contentItem: ColumnLayout {
                            spacing: 8
                            RowLayout {
                                Layout.fillWidth: true
                                spacing: 5
                                Repeater {
                                    model: ["24H", "AM/PM"]
                                    Rectangle {
                                        required property string modelData
                                        readonly property bool active: (modelData === "24H") === calendarTab.use24Hour
                                        width: 48; height: 22; radius: 6
                                        color: active ? theme.accent : "#1C1C24"
                                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                                        TapHandler {
                                            onTapped: {
                                                var next24 = (modelData === "24H");
                                                if (next24 === calendarTab.use24Hour) return;
                                                if (next24) {
                                                    var h24 = calendarTab.pickedHour % 12;
                                                    if (calendarTab.pickedAmPm === "PM") h24 += 12;
                                                    calendarTab.use24Hour = true;
                                                    calendarTab.pickedHour = h24;
                                                    hourDrum.currentIndex = h24;
                                                } else {
                                                    var cur24 = calendarTab.pickedHour;
                                                    calendarTab.pickedAmPm = cur24 >= 12 ? "PM" : "AM";
                                                    var h12 = cur24 % 12;
                                                    if (h12 === 0) h12 = 12;
                                                    calendarTab.use24Hour = false;
                                                    calendarTab.pickedHour = h12;
                                                    hourDrum.currentIndex = h12 - 1;
                                                }
                                            }
                                        }
                                        Text {
                                            anchors.centerIn: parent
                                            text: modelData
                                            color: active ? "#050505" : theme.textMuted
                                            font.pixelSize: 10
                                            font.bold: true
                                            font.family: theme.uiFont
                                        }
                                    }
                                }
                                Item { Layout.fillWidth: true }
                                Text {
                                    text: "Local"
                                    color: "#F87171"
                                    font.pixelSize: 10
                                    font.bold: true
                                    font.family: theme.uiFont
                                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                                    TapHandler {
                                        onTapped: {
                                            calendarTab.timeSelected = false;
                                            timePopup.close();
                                        }
                                    }
                                }
                            }
                            Item {
                                Layout.fillWidth: true
                                Layout.fillHeight: true
                                Rectangle {
                                    anchors.centerIn: parent
                                    width: parent.width
                                    height: 32
                                    radius: 8
                                    color: theme.chipActiveBg
                                    border.color: Qt.rgba(0.66, 0.50, 0.98, 0.45)
                                    border.width: 1
                                }
                                RowLayout {
                                    anchors.fill: parent
                                    spacing: 4
                                    Tumbler {
                                        id: hourDrum
                                        Layout.fillWidth: true
                                        Layout.fillHeight: true
                                        model: calendarTab.use24Hour ? 24 : 12
                                        visibleItemCount: 3
                                        onCurrentIndexChanged: {
                                            calendarTab.pickedHour = calendarTab.use24Hour ? currentIndex : (currentIndex + 1);
                                        }
                                        WheelHandler {
                                            onWheel: (ev) => {
                                                var step = ev.angleDelta.y > 0 ? -1 : 1;
                                                var max = hourDrum.count;
                                                hourDrum.currentIndex = (hourDrum.currentIndex + step + max) % max;
                                                ev.accepted = true;
                                            }
                                        }
                                        delegate: Item {
                                            required property int modelData
                                            readonly property int val: calendarTab.use24Hour ? modelData : (modelData + 1)
                                            readonly property real displacement: Tumbler.displacement
                                            Text {
                                                anchors.fill: parent
                                                anchors.horizontalCenter: parent.horizontalCenter
                                                anchors.verticalCenter: parent.verticalCenter
                                                text: calendarTab.use24Hour && val < 10 ? ("0" + val) : String(val)
                                                color: parent.displacement === 0 ? theme.text : theme.textDim
                                                font.pixelSize: parent.displacement === 0 ? 15 : 12
                                                font.bold: parent.displacement === 0
                                                font.family: theme.uiFont
                                                horizontalAlignment: Text.AlignHCenter
                                                verticalAlignment: Text.AlignVCenter
                                                opacity: 1.0 - Math.min(0.65, Math.abs(parent.displacement) * 0.45)
                                            }
                                        }
                                    }
                                    Text {
                                        text: ":"
                                        color: theme.accent
                                        font.pixelSize: 16
                                        font.bold: true
                                        Layout.alignment: Qt.AlignVCenter
                                    }
                                    Tumbler {
                                        id: minDrum
                                        Layout.fillWidth: true
                                        Layout.fillHeight: true
                                        model: 60
                                        visibleItemCount: 3
                                        onCurrentIndexChanged: calendarTab.pickedMinute = currentIndex
                                        WheelHandler {
                                            onWheel: (ev) => {
                                                var step = ev.angleDelta.y > 0 ? -1 : 1;
                                                minDrum.currentIndex = (minDrum.currentIndex + step + 60) % 60;
                                                ev.accepted = true;
                                            }
                                        }
                                        delegate: Item {
                                            required property int modelData
                                            readonly property real displacement: Tumbler.displacement
                                            Text {
                                                anchors.fill: parent
                                                anchors.horizontalCenter: parent.horizontalCenter
                                                anchors.verticalCenter: parent.verticalCenter
                                                text: (modelData < 10 ? "0" : "") + modelData
                                                color: parent.displacement === 0 ? theme.text : theme.textDim
                                                font.pixelSize: parent.displacement === 0 ? 15 : 12
                                                font.bold: parent.displacement === 0
                                                font.family: theme.uiFont
                                                horizontalAlignment: Text.AlignHCenter
                                                verticalAlignment: Text.AlignVCenter
                                                opacity: 1.0 - Math.min(0.65, Math.abs(parent.displacement) * 0.45)
                                            }
                                        }
                                    }
                                    Column {
                                        visible: !calendarTab.use24Hour
                                        Layout.preferredWidth: 42
                                        Layout.alignment: Qt.AlignVCenter
                                        spacing: 4
                                        Repeater {
                                            model: ["AM", "PM"]
                                            Rectangle {
                                                required property string modelData
                                                readonly property bool isSel: calendarTab.pickedAmPm === modelData
                                                width: 40; height: 24; radius: 6
                                                color: isSel ? theme.accent : "#1B1B22"
                                                HoverHandler { cursorShape: Qt.PointingHandCursor }
                                                TapHandler { onTapped: calendarTab.pickedAmPm = modelData }
                                                Text {
                                                    anchors.centerIn: parent
                                                    text: modelData
                                                    color: isSel ? "#050505" : theme.textMuted
                                                    font.pixelSize: 10
                                                    font.bold: true
                                                    font.family: theme.uiFont
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            Rectangle {
                                Layout.fillWidth: true
                                height: 26
                                radius: 8
                                color: theme.accent
                                HoverHandler { cursorShape: Qt.PointingHandCursor }
                                TapHandler { onTapped: timePopup.close() }
                                Text {
                                    anchors.centerIn: parent
                                    text: "Set Time"
                                    color: "#050505"
                                    font.pixelSize: 11
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                            }
                        }
                    }
                    // Add Reminder (+) Button
                    Rectangle {
                        Layout.preferredWidth: 38
                        Layout.fillHeight: true
                        radius: 10
                        color: theme.accent
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler {
                            onTapped: {
                                calendarTab.addReminder(remInput.text);
                                remInput.text = "";
                                timePopup.close();
                            }
                        }
                        Text {
                            anchors.centerIn: parent
                            text: "\uf067"
                            color: "#050505"
                            font.pixelSize: 13
                            font.family: theme.iconFont
                        }
                    }
                }
                // Empty State
                Item {
                    visible: calendarTab.selectedReminders.length === 0
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Text {
                        anchors.centerIn: parent
                        text: "No reminders for " + calendarTab.selectedHeaderLabel
                        color: theme.textDim
                        font.pixelSize: 12
                        font.family: theme.uiFont
                    }
                }
                // Reminder List for Selected Date (Scrollable Multiple Items)
                ListView {
                    visible: calendarTab.selectedReminders.length > 0
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 8
                    clip: true
                    boundsBehavior: Flickable.StopAtBounds
                    model: calendarTab.selectedReminders
                    ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
                    delegate: Rectangle {
                        required property var modelData
                        required property int index
                        width: ListView.view.width
                        height: 44
                        radius: 11
                        color: "#141419"
                        border.color: "#22222A"
                        border.width: 1
                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 12
                            anchors.rightMargin: 12
                            spacing: 10
                            Rectangle {
                                width: 6; height: 6; radius: 3
                                color: theme.accent
                            }
                            Text {
                                Layout.fillWidth: true
                                text: modelData.title || ""
                                color: theme.text
                                font.pixelSize: 12
                                font.bold: true
                                font.family: theme.uiFont
                                elide: Text.ElideRight
                            }
                            Rectangle {
                                visible: (modelData.time || "") !== ""
                                width: tBadge.implicitWidth + 14
                                height: 22
                                radius: 6
                                color: theme.chipActiveBg
                                Text {
                                    id: tBadge
                                    anchors.centerIn: parent
                                    text: modelData.time || ""
                                    color: theme.accent
                                    font.pixelSize: 10
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                            }
                            // Delete Reminder Button
                            Rectangle {
                                width: 24; height: 24; radius: 7
                                color: delHov.hovered ? "#2E151B" : "transparent"
                                HoverHandler { id: delHov; cursorShape: Qt.PointingHandCursor }
                                TapHandler { onTapped: calendarTab.removeReminder(modelData.id, index) }
                                Text {
                                    anchors.centerIn: parent
                                    text: "\uf00d"
                                    color: delHov.hovered ? "#F87171" : theme.textDim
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