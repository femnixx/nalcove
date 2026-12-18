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

    property bool hasPickedTime: false
    property bool use24Hour: true
    property int pickedHour: 12
    property int pickedMinute: 0
    property string pickedAmPm: "PM"

    readonly property string formattedPickedTime: {
        if (!hasPickedTime) return "";
        var hh = (pickedHour < 10 ? "0" : "") + pickedHour;
        var mm = (pickedMinute < 10 ? "0" : "") + pickedMinute;
        return use24Hour ? (hh + ":" + mm) : (pickedHour + ":" + mm + " " + pickedAmPm);
    }

    readonly property bool dropdownOpen: timePopup.visible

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
        var finalTime = (timeText || "").trim();
        if (finalTime === "") {
            var now = new Date();
            var hh = (now.getHours() < 10 ? "0" : "") + now.getHours();
            var mm = (now.getMinutes() < 10 ? "0" : "") + now.getMinutes();
            finalTime = hh + ":" + mm;
        }
        list.push({
            id: newId,
            title: cleanTitle,
            time: finalTime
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

                    Text {
                        anchors.fill: parent
                        visible: calendarTab.activeDayEvents.length === 0
                        text: "No events."
                        color: theme.textMuted
                        font.pixelSize: 14
                        font.family: theme.uiFont
                        horizontalAlignment: Text.AlignHCenter
                        verticalAlignment: Text.AlignVCenter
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
                                calendarTab.addReminder(remTitleInput.text, calendarTab.formattedPickedTime);
                                remTitleInput.text = "";
                                calendarTab.hasPickedTime = false;
                                timePopup.close();
                            }
                        }

                        Text {
                            visible: remTitleInput.text === ""
                            text: "Add a reminder and press Enter..."
                            color: theme.textDim
                            font.pixelSize: 11
                            font.family: theme.uiFont
                            anchors.left: parent.left
                            anchors.leftMargin: 10
                            anchors.right: parent.right
                            anchors.rightMargin: 10
                            anchors.verticalCenter: parent.verticalCenter
                        }
                    }

                    // Scroll-Wheel Stopwatch-Style Time Picker Pill
                    Rectangle {
                        id: timePickerBtn
                        Layout.preferredWidth: calendarTab.hasPickedTime ? 92 : 72
                        Layout.fillHeight: true
                        radius: 10
                        color: calendarTab.hasPickedTime ? theme.chipActiveBg : "#151519"
                        border.color: (timePopup.visible || calendarTab.hasPickedTime) ? theme.accent : "#26262C"
                        border.width: 1

                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler {
                            onTapped: {
                                if (!calendarTab.hasPickedTime) {
                                    calendarTab.hasPickedTime = true;
                                    hourTumbler.currentIndex = calendarTab.use24Hour ? calendarTab.pickedHour : (calendarTab.pickedHour - 1);
                                    minTumbler.currentIndex = calendarTab.pickedMinute;
                                }
                                timePopup.visible ? timePopup.close() : timePopup.open();
                            }
                        }

                        Row {
                            anchors.centerIn: parent
                            spacing: 5
                            Text {
                                text: "\uf017"
                                color: calendarTab.hasPickedTime ? theme.accent : theme.textDim
                                font.pixelSize: 10
                                font.family: theme.iconFont
                                anchors.verticalCenter: parent.verticalCenter
                            }
                            Text {
                                text: calendarTab.hasPickedTime ? calendarTab.formattedPickedTime : "Time"
                                color: calendarTab.hasPickedTime ? theme.accent : theme.textDim
                                font.pixelSize: 11
                                font.bold: calendarTab.hasPickedTime
                                font.family: theme.uiFont
                                anchors.verticalCenter: parent.verticalCenter
                            }
                        }

                        // Floating Stopwatch-Style Drag & Scroll Wheel Popup
                        Popup {
                            id: timePopup
                            y: parent.height + 6
                            x: -110
                            width: 220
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

                                // Top Header: 24H vs AM/PM Segmented Switch + Clear
                                RowLayout {
                                    Layout.fillWidth: true
                                    spacing: 6

                                    Repeater {
                                        model: ["24H", "AM/PM"]
                                        Rectangle {
                                            readonly property bool active: (modelData === "24H") === calendarTab.use24Hour
                                            width: 50; height: 22; radius: 6
                                            color: active ? theme.accent : "#1C1C24"
                                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                                            TapHandler {
                                                onTapped: {
                                                    var next24 = (modelData === "24H");
                                                    if (next24 === calendarTab.use24Hour) return;
                                                    if (next24) {
                                                        // Convert 12h -> 24h
                                                        var h24 = calendarTab.pickedHour % 12;
                                                        if (calendarTab.pickedAmPm === "PM") h24 += 12;
                                                        calendarTab.use24Hour = true;
                                                        calendarTab.pickedHour = h24;
                                                        hourTumbler.currentIndex = h24;
                                                    } else {
                                                        // Convert 24h -> 12h
                                                        var cur24 = calendarTab.pickedHour;
                                                        calendarTab.pickedAmPm = cur24 >= 12 ? "PM" : "AM";
                                                        var h12 = cur24 % 12;
                                                        if (h12 === 0) h12 = 12;
                                                        calendarTab.use24Hour = false;
                                                        calendarTab.pickedHour = h12;
                                                        hourTumbler.currentIndex = h12 - 1;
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
                                        text: "Clear"
                                        color: "#F87171"
                                        font.pixelSize: 10
                                        font.bold: true
                                        font.family: theme.uiFont
                                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                                        TapHandler {
                                            onTapped: {
                                                calendarTab.hasPickedTime = false;
                                                timePopup.close();
                                            }
                                        }
                                    }
                                }

                                // Center Drag & Mouse-Wheel Drum Area
                                Item {
                                    Layout.fillWidth: true
                                    Layout.fillHeight: true

                                    // Center Highlight Selection Band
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

                                        // Hour Scroll Drum
                                        Tumbler {
                                            id: hourTumbler
                                            Layout.fillWidth: true
                                            Layout.fillHeight: true
                                            model: calendarTab.use24Hour ? 24 : 12
                                            visibleItemCount: 3
                                            onCurrentIndexChanged: {
                                                calendarTab.hasPickedTime = true;
                                                calendarTab.pickedHour = calendarTab.use24Hour ? currentIndex : (currentIndex + 1);
                                            }

                                            WheelHandler {
                                                onWheel: (ev) => {
                                                    var step = ev.angleDelta.y > 0 ? -1 : 1;
                                                    var max = hourTumbler.count;
                                                    hourTumbler.currentIndex = (hourTumbler.currentIndex + step + max) % max;
                                                    ev.accepted = true;
                                                }
                                            }

                                            delegate: Text {
                                                readonly property int val: calendarTab.use24Hour ? modelData : (modelData + 1)
                                                text: calendarTab.use24Hour && val < 10 ? ("0" + val) : String(val)
                                                color: Tumbler.displacement === 0 ? theme.text : theme.textDim
                                                font.pixelSize: Tumbler.displacement === 0 ? 15 : 12
                                                font.bold: Tumbler.displacement === 0
                                                font.family: theme.uiFont
                                                horizontalAlignment: Text.AlignHCenter
                                                verticalAlignment: Text.AlignVCenter
                                                opacity: 1.0 - Math.min(0.65, Math.abs(Tumbler.displacement) * 0.45)
                                            }
                                        }
                                        Text {
                                            text: ":"
                                            color: theme.accent
                                            font.pixelSize: 16
                                            font.bold: true
                                            Layout.alignment: Qt.AlignVCenter
                                        }
                                        // Minute Scroll Drum (00 - 59)
                                        Tumbler {
                                            id: minTumbler
                                            Layout.fillWidth: true
                                            Layout.fillHeight: true
                                            model: 60
                                            visibleItemCount: 3
                                            onCurrentIndexChanged: {
                                                calendarTab.hasPickedTime = true;
                                                calendarTab.pickedMinute = currentIndex;
                                            }
                                            WheelHandler {
                                                onWheel: (ev) => {
                                                    var step = ev.angleDelta.y > 0 ? -1 : 1;
                                                    minTumbler.currentIndex = (minTumbler.currentIndex + step + 60) % 60;
                                                    ev.accepted = true;
                                                }
                                            }
                                            delegate: Text {
                                                text: (modelData < 10 ? "0" : "") + modelData
                                                color: Tumbler.displacement === 0 ? theme.text : theme.textDim
                                                font.pixelSize: Tumbler.displacement === 0 ? 15 : 12
                                                font.bold: Tumbler.displacement === 0
                                                font.family: theme.uiFont
                                                horizontalAlignment: Text.AlignHCenter
                                                verticalAlignment: Text.AlignVCenter
                                                opacity: 1.0 - Math.min(0.65, Math.abs(Tumbler.displacement) * 0.45)
                                            }
                                        }
                                        // AM / PM Column (Shown only in 12-hour mode)
                                        Column {
                                            visible: !calendarTab.use24Hour
                                            Layout.preferredWidth: 42
                                            Layout.alignment: Qt.AlignVCenter
                                            spacing: 4
                                            Repeater {
                                                model: ["AM", "PM"]
                                                Rectangle {
                                                    readonly property bool isSel: calendarTab.pickedAmPm === modelData
                                                    width: 40; height: 24; radius: 6
                                                    color: isSel ? theme.accent : "#1B1B22"
                                                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                                                    TapHandler {
                                                        onTapped: {
                                                            calendarTab.hasPickedTime = true;
                                                            calendarTab.pickedAmPm = modelData;
                                                        }
                                                    }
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
                                // Done Button
                                Rectangle {
                                    Layout.fillWidth: true
                                    height: 26
                                    radius: 8
                                    color: theme.accent
                                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                                    TapHandler { onTapped: timePopup.close() }
                                    Text {
                                        anchors.centerIn: parent
                                        text: "Done"
                                        color: "#050505"
                                        font.pixelSize: 11
                                        font.bold: true
                                        font.family: theme.uiFont
                                    }
                                }
                            }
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
                                calendarTab.addReminder(remTitleInput.text, calendarTab.formattedPickedTime);
                                remTitleInput.text = "";
                                calendarTab.hasPickedTime = false;
                                timePopup.close();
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
