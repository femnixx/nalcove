import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io

Item {
    id: weatherTab

    width: parent.width
    height: parent.height

    property string locationName: ""
    property real lat: 0
    property real lon: 0
    property bool hasLocation: false
    property bool loading: false
    property string forecastMode: "Daily"
    property double lastFetchMs: 0

    property string curTemp: "--"
    property string curCond: ""
    property string curIcon: "\uf0c2"
    property string feelsLike: "--"
    property string tempMin: "--"
    property string tempMax: "--"
    property string windText: "--"
    property string sunriseText: "--"
    property string sunsetText: "--"
    property string elevationText: "--"
    property string uvText: "--"
    property string timezoneText: "--"

    ListModel { id: dailyModel }
    ListModel { id: hourlyModel }

    readonly property string cfgPath: Quickshell.env("HOME") + "/.config/notch-niri/weather.json"

    function wmoDescription(code) {
        if (code === 0) return "Clear Sky";
        if (code <= 3) return "Partly Cloudy";
        if (code <= 48) return "Foggy";
        if (code <= 57) return "Drizzle";
        if (code <= 67) return "Rain";
        if (code <= 77) return "Snow";
        if (code <= 82) return "Rain Showers";
        if (code >= 95) return "Thunderstorm";
        return "Cloudy";
    }

    function wmoGlyph(code) {
        if (code === 0) return "\uf185";
        if (code <= 3) return "\uf0c2";
        if (code <= 48) return "\uf0c2";
        if (code <= 67 || (code >= 80 && code <= 82)) return "\uf043";
        if (code <= 77) return "\uf2dc";
        if (code >= 95) return "\uf0e7";
        return "\uf0c2";
    }

    FileView {
        id: weatherCfgFile
        path: weatherTab.cfgPath
        blockWrites: false
        onLoaded: {
            try {
                var obj = JSON.parse(text());
                if (obj && obj.name && !isNaN(obj.lat) && !isNaN(obj.lon)) {
                    weatherTab.locationName = obj.name;
                    weatherTab.lat = obj.lat;
                    weatherTab.lon = obj.lon;
                    weatherTab.hasLocation = true;
                    weatherTab.fetchWeather(false);
                }
            } catch (e) {}
        }
    }

    function saveLocation(name, latitude, longitude) {
        locationName = name;
        lat = latitude;
        lon = longitude;
        hasLocation = true;
        Quickshell.execDetached(["mkdir", "-p", Quickshell.env("HOME") + "/.config/notch-niri"]);
        weatherCfgFile.setText(JSON.stringify({ name: name, lat: latitude, lon: longitude }));
        fetchWeather(true);
    }

    function autoLocate() {
        loading = true;
        curCond = "Detecting location...";
        autoLocProc.running = false;
        autoLocProc.running = true;
    }

    function searchCity(query) {
        var q = query.trim();
        if (q === "") return;
        loading = true;
        curCond = "Searching " + q + "...";
        geocodeProc.command = [
            "curl", "-sG", "--max-time", "6",
            "https://geocoding-api.open-meteo.com/v1/search",
            "--data-urlencode", "name=" + q,
            "--data-urlencode", "count=1",
            "--data-urlencode", "format=json"
        ];
        geocodeProc.running = false;
        geocodeProc.running = true;
    }

    function fetchWeather(force) {
        if (!hasLocation) return;
        var now = Date.now();
        if (!force && lastFetchMs > 0 && (now - lastFetchMs) < 1800000) return;

        loading = true;
        var url = "https://api.open-meteo.com/v1/forecast?latitude=" + lat + "&longitude=" + lon +
                  "&current=temperature_2m,apparent_temperature,weather_code,wind_speed_10m" +
                  "&hourly=temperature_2m,weather_code" +
                  "&daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset,uv_index_max" +
                  "&timezone=auto&forecast_days=6&forecast_hours=24";

        weatherProc.command = ["curl", "-s", "--max-time", "8", url];
        weatherProc.running = false;
        weatherProc.running = true;
    }

    onVisibleChanged: {
        if (visible && hasLocation) fetchWeather(false);
    }

    Process {
        id: autoLocProc
        running: false
        command: ["curl", "-s", "--max-time", "6", "http://ip-api.com/json/?fields=status,city,regionName,lat,lon"]
        stdout: StdioCollector {
            onStreamFinished: {
                weatherTab.loading = false;
                try {
                    var res = JSON.parse(text);
                    if (res.status === "success") {
                        var label = res.city + (res.regionName ? (", " + res.regionName) : "");
                        weatherTab.saveLocation(label, res.lat, res.lon);
                    } else {
                        weatherTab.curCond = "Auto-locate failed";
                    }
                } catch (e) {
                    weatherTab.curCond = "Auto-locate failed";
                }
            }
        }
    }

    Process {
        id: geocodeProc
        running: false
        stdout: StdioCollector {
            onStreamFinished: {
                weatherTab.loading = false;
                try {
                    var res = JSON.parse(text);
                    if (res.results && res.results.length > 0) {
                        var r = res.results[0];
                        var label = r.name + (r.admin1 ? (", " + r.admin1) : "");
                        weatherTab.saveLocation(label, r.latitude, r.longitude);
                    } else {
                        weatherTab.curCond = "City not found";
                    }
                } catch (e) {
                    weatherTab.curCond = "Search failed";
                }
            }
        }
    }

    Process {
        id: weatherProc
        running: false
        stdout: StdioCollector {
            onStreamFinished: {
                weatherTab.loading = false;
                try {
                    var data = JSON.parse(text);
                    if (!data.current) return;

                    weatherTab.lastFetchMs = Date.now();
                    var c = data.current;
                    var d = data.daily;
                    var h = data.hourly;

                    weatherTab.curTemp = Math.round(c.temperature_2m) + "°C";
                    weatherTab.curCond = weatherTab.wmoDescription(c.weather_code);
                    weatherTab.curIcon = weatherTab.wmoGlyph(c.weather_code);
                    weatherTab.feelsLike = Math.round(c.apparent_temperature) + "°C";
                    weatherTab.windText = Math.round(c.wind_speed_10m) + " km/h";
                    weatherTab.elevationText = Math.round(data.elevation || 0) + " m";
                    weatherTab.timezoneText = data.timezone_abbreviation || data.timezone || "--";

                    if (d && d.time && d.time.length > 0) {
                        weatherTab.tempMin = Math.round(d.temperature_2m_min[0]) + "°C";
                        weatherTab.tempMax = Math.round(d.temperature_2m_max[0]) + "°C";
                        weatherTab.sunriseText = d.sunrise[0] ? d.sunrise[0].split("T")[1] : "--";
                        weatherTab.sunsetText = d.sunset[0] ? d.sunset[0].split("T")[1] : "--";
                        weatherTab.uvText = d.uv_index_max[0] !== undefined ? d.uv_index_max[0].toFixed(1) : "--";

                        dailyModel.clear();
                        var dayNames = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
                        for (var i = 0; i < d.time.length; i++) {
                            var parts = d.time[i].split("-");
                            var dt = new Date(parseInt(parts[0], 10), parseInt(parts[1], 10) - 1, parseInt(parts[2], 10));
                            var dLabel = (i === 0) ? "Today" : (dayNames[dt.getDay()] + " " + parts[2]);
                            dailyModel.append({
                                label: dLabel,
                                glyph: weatherTab.wmoGlyph(d.weather_code[i]),
                                cond: weatherTab.wmoDescription(d.weather_code[i]),
                                min: Math.round(d.temperature_2m_min[i]) + "°",
                                max: Math.round(d.temperature_2m_max[i]) + "°",
                                range: Math.round(d.temperature_2m_min[i]) + "° / " + Math.round(d.temperature_2m_max[i]) + "°"
                            });
                        }
                    }

                    if (h && h.time && h.time.length > 0) {
                        hourlyModel.clear();
                        for (var j = 0; j < Math.min(24, h.time.length); j++) {
                            var hr = h.time[j].split("T")[1] || h.time[j];
                            hourlyModel.append({
                                label: hr,
                                glyph: weatherTab.wmoGlyph(h.weather_code[j]),
                                cond: weatherTab.wmoDescription(h.weather_code[j]),
                                temp: Math.round(h.temperature_2m[j]) + "°C"
                            });
                        }
                    }
                } catch (e) {}
            }
        }
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 6
        anchors.bottomMargin: 10
        spacing: 12

        ColumnLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 8

            Rectangle {
                Layout.fillWidth: true
                Layout.preferredHeight: 102
                radius: 18
                color: theme.cardBg
                border.color: theme.cardBorder
                border.width: 1

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 10
                    spacing: 6

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10

                        Rectangle {
                            width: 40
                            height: 40
                            radius: 12
                            color: weatherTab.hasLocation
                                   ? Qt.rgba(0.65, 0.55, 0.98, 0.13)
                                   : theme.controlBg
                            border.color: weatherTab.hasLocation
                                          ? Qt.rgba(0.66, 0.50, 0.98, 0.28)
                                          : theme.rimLight
                            border.width: 1

                            Text {
                                anchors.centerIn: parent
                                text: weatherTab.hasLocation ? weatherTab.curIcon : "\uf041"
                                color: weatherTab.hasLocation ? theme.accent : theme.textMuted
                                font.pixelSize: 19
                                font.family: theme.iconFont
                            }
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 1

                            Row {
                                spacing: 8

                                Text {
                                    text: weatherTab.hasLocation ? weatherTab.curTemp : "No location set"
                                    color: theme.text
                                    font.pixelSize: 22
                                    font.bold: true
                                    font.family: theme.uiFont
                                    anchors.verticalCenter: parent.verticalCenter
                                }

                                Text {
                                    visible: weatherTab.hasLocation
                                    text: weatherTab.curCond
                                    color: theme.accent
                                    font.pixelSize: 12
                                    font.bold: true
                                    font.family: theme.uiFont
                                    anchors.verticalCenter: parent.verticalCenter
                                }
                            }

                            Text {
                                Layout.fillWidth: true
                                text: weatherTab.hasLocation
                                    ? weatherTab.locationName
                                    : "Add your address or enable auto-locate below."
                                color: theme.textMuted
                                font.pixelSize: 11
                                font.family: theme.uiFont
                                elide: Text.ElideRight
                            }
                        }

                        Rectangle {
                            visible: weatherTab.hasLocation
                            width: 28
                            height: 28
                            radius: 9
                            color: refreshHover.hovered ? theme.cardInner : theme.controlBg
                            border.color: refreshHover.hovered ? theme.accent : theme.rimLight
                            border.width: 1

                            HoverHandler { id: refreshHover; cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: weatherTab.fetchWeather(true) }

                            Text {
                                id: refreshIcon
                                anchors.centerIn: parent
                                text: "\uf021"
                                color: theme.accent
                                font.pixelSize: 12
                                font.family: theme.iconFont

                                RotationAnimation on rotation {
                                    from: 0
                                    to: 360
                                    duration: 900
                                    loops: Animation.Infinite
                                    running: weatherTab.loading
                                }
                            }
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 30
                        spacing: 6

                        Rectangle {
                            Layout.fillWidth: true
                            Layout.fillHeight: true
                            radius: 9
                            color: "#111116"
                            border.color: cityInput.activeFocus ? theme.accent : "#262630"
                            border.width: 1

                            TextInput {
                                id: cityInput
                                anchors.fill: parent
                                anchors.leftMargin: 10
                                anchors.rightMargin: 10
                                verticalAlignment: TextInput.AlignVCenter
                                color: theme.text
                                font.pixelSize: 11
                                font.family: theme.uiFont
                                clip: true
                                selectByMouse: true

                                Keys.onReturnPressed: {
                                    weatherTab.searchCity(cityInput.text);
                                    cityInput.text = "";
                                }

                                Text {
                                    visible: cityInput.text === ""
                                    text: "Enter city (e.g. Malang) + Enter..."
                                    color: theme.textDim
                                    font.pixelSize: 11
                                    font.family: theme.uiFont
                                    anchors.verticalCenter: parent.verticalCenter
                                }
                            }
                        }

                        Rectangle {
                            width: autoRow.implicitWidth + 18
                            Layout.fillHeight: true
                            radius: 9
                            color: autoHover.hovered ? "#322B42" : theme.chipActiveBg
                            border.color: Qt.rgba(0.66, 0.50, 0.98, 0.45)
                            border.width: 1

                            HoverHandler { id: autoHover; cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: weatherTab.autoLocate() }

                            Row {
                                id: autoRow
                                anchors.centerIn: parent
                                spacing: 5

                                Text {
                                    text: "\uf124"
                                    color: theme.accent
                                    font.pixelSize: 10
                                    font.family: theme.iconFont
                                    anchors.verticalCenter: parent.verticalCenter
                                }

                                Text {
                                    text: "Auto"
                                    color: theme.accent
                                    font.pixelSize: 10
                                    font.bold: true
                                    font.family: theme.uiFont
                                    anchors.verticalCenter: parent.verticalCenter
                                }
                            }
                        }
                    }
                }
            }

            Rectangle {
                Layout.fillWidth: true
                Layout.fillHeight: true
                radius: 18
                color: theme.cardBg
                border.color: theme.cardBorder
                border.width: 1

                GridLayout {
                    anchors.fill: parent
                    anchors.margins: 10
                    columns: 2
                    columnSpacing: 20
                    rowSpacing: 3

                    Repeater {
                        model: [
                            { icon: "\uf2c9", label: "Feels Like",      val: weatherTab.feelsLike },
                            { icon: "\uf2cb", label: "Temperature Min", val: weatherTab.tempMin },
                            { icon: "\uf2c7", label: "Temperature Max", val: weatherTab.tempMax },
                            { icon: "\uf0e4", label: "Wind",            val: weatherTab.windText },
                            { icon: "\uf185", label: "Sunrise",         val: weatherTab.sunriseText },
                            { icon: "\uf186", label: "Sunset",          val: weatherTab.sunsetText },
                            { icon: "\uf07d", label: "Elevation",       val: weatherTab.elevationText },
                            { icon: "\uf185", label: "UV Index",        val: weatherTab.uvText },
                            { icon: "\uf017", label: "Timezone",        val: weatherTab.timezoneText }
                        ]

                        RowLayout {
                            Layout.fillWidth: true
                            Layout.preferredHeight: 22
                            spacing: 7

                            Text {
                                text: modelData.icon
                                color: theme.accent
                                opacity: 0.75
                                font.pixelSize: 10
                                font.family: theme.iconFont
                                Layout.preferredWidth: 14
                            }

                            Text {
                                Layout.fillWidth: true
                                text: modelData.label
                                color: theme.textMuted
                                font.pixelSize: 11
                                font.family: theme.uiFont
                                elide: Text.ElideRight
                            }

                            Text {
                                text: modelData.val
                                color: theme.text
                                font.pixelSize: 11
                                font.bold: true
                                font.family: theme.uiFont
                            }
                        }
                    }
                }
            }
        }

        Rectangle {
            Layout.preferredWidth: 320
            Layout.fillHeight: true
            radius: 18
            color: theme.cardBg
            border.color: theme.cardBorder
            border.width: 1

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 10
                spacing: 7

                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 32
                    Layout.maximumHeight: 32
                    radius: 9
                    color: "#111116"
                    border.color: "#24242C"
                    border.width: 1

                    RowLayout {
                        anchors.fill: parent
                        anchors.margins: 3
                        spacing: 3

                        Repeater {
                            model: ["Daily", "Hourly"]

                            Rectangle {
                                readonly property bool active: weatherTab.forecastMode === modelData
                                Layout.fillWidth: true
                                Layout.fillHeight: true
                                radius: 8
                                color: active ? "#EAE8F2" : (tabHover.hovered ? "#1B1B22" : "transparent")

                                HoverHandler { id: tabHover; cursorShape: Qt.PointingHandCursor }
                                TapHandler { onTapped: weatherTab.forecastMode = modelData }

                                Text {
                                    anchors.centerIn: parent
                                    text: modelData
                                    color: active ? "#0B0A10" : theme.textMuted
                                    font.pixelSize: 11
                                    font.bold: active
                                    font.family: theme.uiFont
                                }
                            }
                        }
                    }
                }

                Item {
                    visible: !weatherTab.hasLocation
                    Layout.fillWidth: true
                    Layout.fillHeight: true

                    Column {
                        anchors.centerIn: parent
                        spacing: 6

                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: "\uf0c2"
                            color: theme.textDim
                            font.pixelSize: 22
                            font.family: theme.iconFont
                        }

                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: "No forecast yet"
                            color: theme.textMuted
                            font.pixelSize: 11
                            font.bold: true
                            font.family: theme.uiFont
                        }

                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: "Search a city or use Auto"
                            color: theme.textDim
                            font.pixelSize: 10
                            font.family: theme.uiFont
                        }
                    }
                }

                Item {
                    visible: weatherTab.hasLocation && weatherTab.loading && forecastList.count === 0
                    Layout.fillWidth: true
                    Layout.fillHeight: true

                    Text {
                        anchors.centerIn: parent
                        text: "Loading forecast..."
                        color: theme.textMuted
                        font.pixelSize: 11
                        font.family: theme.uiFont
                    }
                }

                ListView {
                    id: forecastList
                    visible: weatherTab.hasLocation
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 2
                    clip: true
                    boundsBehavior: Flickable.StopAtBounds
                    model: weatherTab.forecastMode === "Daily" ? dailyModel : hourlyModel

                    delegate: Rectangle {
                        width: ListView.view.width
                        height: weatherTab.forecastMode === "Daily" ? 30 : 28
                        radius: 9
                        color: "#131318"
                        border.color: "#1F1F27"
                        border.width: 1

                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 10
                            anchors.rightMargin: 10
                            spacing: 8

                            Text {
                                Layout.preferredWidth: 58
                                text: model.label
                                color: theme.text
                                font.pixelSize: 11
                                font.bold: true
                                font.family: theme.uiFont
                                elide: Text.ElideRight
                            }

                            Text {
                                Layout.preferredWidth: 16
                                horizontalAlignment: Text.AlignHCenter
                                text: model.glyph
                                color: theme.accent
                                font.pixelSize: 12
                                font.family: theme.iconFont
                            }

                            Text {
                                Layout.fillWidth: true
                                text: model.cond
                                color: theme.textMuted
                                font.pixelSize: 10
                                font.family: theme.uiFont
                                elide: Text.ElideRight
                            }

                            Text {
                                visible: weatherTab.forecastMode === "Daily"
                                text: model.min || ""
                                color: theme.textDim
                                font.pixelSize: 10
                                font.family: theme.uiFont
                            }

                            Text {
                                text: weatherTab.forecastMode === "Daily" ? (model.max || "") : model.temp
                                color: theme.text
                                font.pixelSize: 11
                                font.bold: true
                                font.family: theme.uiFont
                            }
                        }
                    }
                }
            }
        }
    }
}