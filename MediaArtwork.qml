import QtQuick

Item {
    id: mediaArtwork

    property var player: null

    readonly property string artworkSource: {
        if (!player) return "";

        var artUrl = player.trackArtUrl || "";
        if (artUrl && artUrl !== "") {
            return artUrl;
        }

        var ident = (player.identity || "").toLowerCase();
        var iconName = "";

        if (ident.indexOf("spotify") !== -1) {
            iconName = "spotify-client";
        } else if (ident.indexOf("firefox") !== -1) {
            iconName = "firefox";
        } else if (ident.indexOf("chromium") !== -1 || ident.indexOf("chrome") !== -1 || ident.indexOf("brave") !== -1 || ident.indexOf("vivaldi") !== -1 || ident.indexOf("opera") !== -1) {
            iconName = "web-browser";
        } else if (ident.indexOf("vlc") !== -1) {
            iconName = "vlc";
        } else if (ident.indexOf("mpv") !== -1) {
            iconName = "mpv";
        } else if (ident.indexOf("celluloid") !== -1) {
            iconName = "celluloid";
        } else if (ident.indexOf("rhythmbox") !== -1) {
            iconName = "rhythmbox";
        } else if (ident.indexOf("lollypop") !== -1) {
            iconName = "lollypop";
        } else if (ident.indexOf("amberol") !== -1) {
            iconName = "amberol";
        } else if (ident.indexOf("youtube-music") !== -1 || ident.indexOf("youtubemusic") !== -1) {
            iconName = "youtube-music";
        } else if (ident.indexOf("tidal") !== -1) {
            iconName = "tidal";
        } else if (ident.indexOf("deezer") !== -1) {
            iconName = "deezer";
        } else if (ident.indexOf("soundcloud") !== -1) {
            iconName = "soundcloud";
        } else if (ident.indexOf("audacious") !== -1) {
            iconName = "audacious";
        } else if (ident.indexOf("clementine") !== -1) {
            iconName = "clementine";
        } else if (ident.indexOf("strawberry") !== -1) {
            iconName = "strawberry";
        } else if (ident.indexOf("elisa") !== -1) {
            iconName = "elisa";
        } else if (ident.indexOf("sayonara") !== -1) {
            iconName = "sayonara";
        } else {
            iconName = "audio-x-generic";
        }

        return "image://theme/" + iconName;
    }

    readonly property bool hasArtwork: (player && player.trackArtUrl && player.trackArtUrl !== "") || true
    readonly property string fallbackGlyph: "\uf001"
}