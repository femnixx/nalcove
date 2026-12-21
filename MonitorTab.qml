import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import Quickshell.Wayland

Item {
    id: monitorTab

    width: parent.width
    height: parent.height

    property var monitors: []
    property string selectedMonitorName: ""
    property bool refreshing: false
    property bool isSaving: false
    property var brightnessMap: ({})
    property var configMonitorMap: ({})
    property var liveOutputMap: ({})
    property int positionVersion: 0

    readonly property int selectedMonitorIdx: {
        for (var i = 0; i < monitors.length; i++) {
            if (monitors[i].name === selectedMonitorName) return i;
        }
        return selectedMonitorName === "" ? (monitors.length > 0 ? 0 : -1) : -1;
    }
    readonly property var selectedMon: (selectedMonitorIdx >= 0 && selectedMonitorIdx < monitors.length) ? monitors[selectedMonitorIdx] : null
    readonly property string configKdlPath: Quickshell.env("HOME") + "/.config/niri/config.kdl"
    property string configKdlText: ""
    property int lastSaveDoneMs: -100000
    property var lastSavedPositions: ({})

    // ---- DEBUG LOGGING: gated behind dbgEnabled (off by default) ----
    readonly property bool dbgEnabled: false
    property int dbgSeq: 0
    readonly property string dbgLogPath: "/tmp/mt_debug.log"
    function dbg(tag, msg) {
        if (!monitorTab.dbgEnabled) return;
        var seq = ++dbgSeq;
        var line = "[MT-DBG " + seq + "] " + tag + " :: " + (typeof msg === "string" ? msg : JSON.stringify(msg));
        console.log(line);
        var b64 = toBase64Utf8(line);
        Quickshell.execDetached(["sh", "-c", 'printf "%s" "$1" | base64 -d >> "$2"; printf "\\n" >> "$2"', "mt-dbg", b64, dbgLogPath]);
    }
    function fmtMon(m) {
        if (!m) return "null";
        return "{" + m.name + "@" + m.x + "," + m.y + " " + m.width + "x" + m.height + " scale" + m.scale + " t:" + m.transform + " off:" + !m.enabled + "}";
    }
    function fmtMonList() {
        var parts = [];
        for (var i = 0; i < monitors.length; i++) parts.push("[" + i + "]=" + fmtMon(monitors[i]));
        return parts.join(" ");
    }

    function toBase64Utf8(str) {
        var utf8 = unescape(encodeURIComponent(str));
        var bytes = new Uint8Array(utf8.length);
        for (var i = 0; i < utf8.length; i++) {
            bytes[i] = utf8.charCodeAt(i);
        }
        return Qt.btoa(bytes.buffer);
    }

    // ---- CONFIG.KDL AS HARD SOURCE OF TRUTH ----
    // Parse config.kdl output blocks into a name-keyed map. config.kdl wins for
    // position/scale/transform/mode/enabled; niri live output only supplements
    // (make/model/modes/brightness/actual state).
    function parseConfigKdl(text) {
        var map = {};
        if (!text) return map;
        var blockRe = /output\s+"([^"]+)"\s*\{([^}]*)\}/g;
        var match;
        while ((match = blockRe.exec(text)) !== null) {
            var name = match[1];
            var body = match[2];
            var entry = { name: name, enabled: true, x: 0, y: 0, scale: 1.0, transform: "Normal", width: 0, height: 0, currentModeArg: "", currentModeLabel: "" };
            var lines = body.split("\n");
            for (var l = 0; l < lines.length; l++) {
                var line = lines[l].trim();
                if (line === "off") { entry.enabled = false; continue; }
                var m;
                if ((m = /^mode\s+"([^"]+)"\s*$/.exec(line))) {
                    entry.currentModeArg = m[1];
                    entry.currentModeLabel = m[1];
                    var dims = /^(\d+)x(\d+)/.exec(m[1]);
                    if (dims) { entry.width = parseInt(dims[1], 10); entry.height = parseInt(dims[2], 10); }
                } else if ((m = /^scale\s+([0-9.]+)\s*$/.exec(line))) {
                    entry.scale = parseFloat(m[1]);
                } else if ((m = /^transform\s+"([^"]+)"\s*$/.exec(line))) {
                    entry.transform = m[1];
                } else if ((m = /^position\s+x=(-?\d+)\s+y=(-?\d+)\s*$/.exec(line))) {
                    entry.x = parseInt(m[1], 10);
                    entry.y = parseInt(m[2], 10);
                }
            }
            map[name] = entry;
        }
        return map;
    }

    function matchBrightness(o) {
        if (!o.name) return { dev: "", pct: -1 };
        var bKeys = Object.keys(monitorTab.brightnessMap);
        var key = (o.name || "").toLowerCase().replace(/[^a-z0-9]/gi, "");
        for (var b = 0; b < bKeys.length; b++) {
            var dev = bKeys[b];
            var dkey = dev.toLowerCase().replace(/[^a-z0-9]/gi, "");
            if (dkey.indexOf(key) !== -1 || key.indexOf(dkey) !== -1 || bKeys.length === 1) {
                return monitorTab.brightnessMap[dev];
            }
        }
        return { dev: "", pct: -1 };
    }

    // Merge config.kdl (source of truth) with niri live output. config fields
    // (x, y, scale, transform, mode, enabled) are never overwritten by live niri.
    function rebuildMonitors() {
        var cKeys = Object.keys(monitorTab.configMonitorMap);
        var lKeys = Object.keys(monitorTab.liveOutputMap);
        // Stable order: config monitors first (preserving config order), then live-only.
        var ordered = cKeys.slice();
        for (var i = 0; i < lKeys.length; i++) if (ordered.indexOf(lKeys[i]) < 0) ordered.push(lKeys[i]);
        var next = [];
        for (var i = 0; i < ordered.length; i++) {
            var nm = ordered[i];
            var cfg = monitorTab.configMonitorMap[nm] || {};
            var live = monitorTab.liveOutputMap[nm] || {};
            var bInfo = matchBrightness(live);
            var enabled = cfg.enabled !== undefined ? cfg.enabled : (live.enabled !== undefined ? live.enabled : true);
            // LOGICAL width/height for the canvas & snapping. niri reports logical
            // size in `logical` (already divided by scale), but config.kdl stores
            // the PHYSICAL mode resolution + scale. Compute logical = physical/scale,
            // swapping W/H for 90/270 rotations.
            var scale = cfg.scale !== undefined ? cfg.scale : (live.scale !== undefined ? live.scale : 1.0);
            var transform = cfg.transform !== undefined ? cfg.transform : (live.transform || "Normal");
            var logW, logH;
            if (live.width && live.height) {
                // Prefer niri's own authoritative logical size (already divided by
                // scale AND rotation-adjusted). Rounding these exactly matches what
                // niri lays out, so snapping lands on true edges (no 1px voids).
                logW = live.width;
                logH = live.height;
            } else if (cfg.width) {
                // No live data: derive logical from config.kdl PHYSICAL mode + scale.
                var rawW = cfg.width;
                var rawH = cfg.height;
                var lt = String(transform).toLowerCase();
                var isRot = (lt === "90" || lt === "270" || lt === "flipped90" || lt === "flipped270");
                if (isRot) { var t = rawW; rawW = rawH; rawH = t; }
                logW = Math.round(rawW / scale);
                logH = Math.round(rawH / scale);
            } else {
                logW = 1920;
                logH = 1080;
            }
            next.push({
                name: nm,
                make: live.make || "",
                modelName: live.modelName || "",
                serial: live.serial || "",
                enabled: enabled,
                x: cfg.x !== undefined ? cfg.x : (live.x !== undefined ? live.x : 0),
                y: cfg.y !== undefined ? cfg.y : (live.y !== undefined ? live.y : 0),
                width: logW,
                height: logH,
                scale: scale,
                transform: transform,
                currentModeArg: cfg.currentModeArg || live.currentModeArg || "",
                currentModeLabel: cfg.currentModeLabel || live.currentModeLabel || "",
                modes: live.modes || [],
                brightnessDev: bInfo.dev || "",
                brightness: bInfo.pct !== undefined ? bInfo.pct : -1
            });
        }
        monitorTab.monitors = next;
        monitorTab.positionVersion++;
        // Reselect if the previously selected monitor disappeared.
        if (monitorTab.selectedMonitorName !== "") {
            var still = false;
            for (var s = 0; s < next.length; s++) if (next[s].name === monitorTab.selectedMonitorName) { still = true; break; }
            if (!still && next.length > 0) monitorTab.selectedMonitorName = next[0].name;
        } else if (next.length > 0) {
            monitorTab.selectedMonitorName = next[0].name;
        }
        dbg("rebuild", "monitors rebuilt from config.kdl source of truth | " + monitorTab.fmtMonList());
    }

    // Keep draggable displays inside a sane bounding region around the current
    // layout (cluster extent plus one largest monitor of margin) so they cannot
    // be dragged off to infinity.
    function clampToLayoutBounds(x, y, w, h) {
        var minX = 999999, minY = 999999, maxX = -999999, maxY = -999999;
        var maxW = 0, maxH = 0;
        for (var i = 0; i < monitorTab.monitors.length; i++) {
            var m = monitorTab.monitors[i];
            minX = Math.min(minX, m.x); minY = Math.min(minY, m.y);
            maxX = Math.max(maxX, m.x + m.width); maxY = Math.max(maxY, m.y + m.height);
            maxW = Math.max(maxW, m.width); maxH = Math.max(maxH, m.height);
        }
        if (minX === 999999) return { x: x, y: y };
        var padW = maxW || 1920, padH = maxH || 1080;
        return {
            x: Math.min(Math.max(x, minX - padW), maxX),
            y: Math.min(Math.max(y, minY - padH), maxY)
        };
    }

    // Remove `include "monitor.kdl"` when the referenced generated file is absent,
    // so config.kdl stays a loadable, self-contained source of truth (nwg-displays
    // may leave a dangling include behind). Outputs are managed inline here, so a
    // dangling monitor.kdl include must go. Other includes are left untouched.
    function stripDanglingIncludes(text) {
        if (monitorTab.monitorKdlExists === false) {
            var re = /^[ \t]*include[ \t]+"monitor\.kdl"[ \t]*$/gm;
            if (re.test(text)) {
                text = text.replace(re, "");
                text = text.replace(/\n{3,}/g, "\n\n");
            }
        }
        return text;
    }

    // Probe whether the generated monitor.kdl exists so a dangling include can be
    // stripped. Cached for the session; re-probed on each refresh. Defaults to
    // false so a not-yet-probed or genuinely missing include is stripped (keeps
    // config.kdl self-contained/loadable).
    property bool monitorKdlExists: false
    Process {
        id: monitorKdlProbe
        running: false
        command: ["sh", "-c", "test -f \"" + Quickshell.env("HOME") + "/.config/niri/monitor.kdl\" && echo yes || echo no"]
        stdout: StdioCollector {
            onStreamFinished: {
                monitorTab.monitorKdlExists = (text.trim() === "yes");
                dbg("probe", "monitor.kdl exists = " + monitorTab.monitorKdlExists);
            }
        }
    }

    function refreshMonitors() {
        if (isSaving) { dbg("refresh", "SKIPPED isSaving=true"); return; }
        dbg("refresh", "START refreshing=true isSaving=false | current: " + fmtMonList());
        refreshing = true;
        monitorKdlProbe.running = false;
        monitorKdlProbe.running = true;
        configKdlWatcher.reload();
        niriProc.running = false;
        niriProc.running = true;
        brightnessProc.running = false;
        brightnessProc.running = true;
    }

    Component.onCompleted: {
        configKdlWatcher.reload();
        niriProc.running = false;
        niriProc.running = true;
        brightnessProc.running = false;
        brightnessProc.running = true;
    }

    // FileView watches config.kdl: reloads only when the file changes,
    // replacing the old 15s polling timer.
    FileView {
        id: configKdlWatcher
        path: monitorTab.configKdlPath
        onLoaded: {
            if (monitorTab.isSaving) return;
            monitorTab.configKdlText = configKdlWatcher.text();
            monitorTab.configMonitorMap = monitorTab.parseConfigKdl(configKdlWatcher.text());
            monitorTab.rebuildMonitors();
            // niri live output supplements config.kdl; refresh it on config change too.
            niriProc.running = false;
            niriProc.running = true;
            brightnessProc.running = false;
            brightnessProc.running = true;
        }
    }

    Process {
        id: niriProc
        running: false
        command: ["niri", "msg", "-j", "outputs"]
        stdout: StdioCollector {
            onStreamFinished: {
                if (monitorTab.isSaving) {
                    monitorTab.refreshing = false;
                    return;
                }
                try {
                    var obj = JSON.parse(text);
                    var live = {};
                    var keys = Object.keys(obj);
                    for (var i = 0; i < keys.length; i++) {
                        var key = keys[i];
                        var o = obj[key];
                        var logical = o.logical || null;
                        var modes = o.modes || [];
                        var curIdx = (typeof o.current_mode === "number") ? o.current_mode : 0;
                        var curMode = (modes.length > 0 && modes[curIdx]) ? modes[curIdx] : { width: 1920, height: 1080, refresh_rate: 60000 };
                        var curHz = curMode.refresh_rate ? (curMode.refresh_rate / 1000.0).toFixed(2) : "60.00";

                        var formattedModes = [];
                        for (var m = 0; m < modes.length; m++) {
                            var md = modes[m];
                            var hz = md.refresh_rate ? (md.refresh_rate / 1000.0).toFixed(2) : "60.00";
                            formattedModes.push({
                                width: md.width,
                                height: md.height,
                                hz: hz,
                                label: md.width + " × " + md.height + " @ " + hz + " Hz",
                                modeArg: md.width + "x" + md.height + "@" + hz,
                                isCurrent: m === curIdx
                            });
                        }

                        live[o.name || key] = {
                            name: o.name || key,
                            make: o.make || "",
                            modelName: o.model || "",
                            serial: o.serial || "",
                            enabled: logical !== null,
                            x: logical ? (logical.x || 0) : 0,
                            y: logical ? (logical.y || 0) : 0,
                            width: logical ? (logical.width || curMode.width) : curMode.width,
                            height: logical ? (logical.height || curMode.height) : curMode.height,
                            scale: logical ? (logical.scale || 1.0) : 1.0,
                            transform: logical ? (logical.transform || "Normal") : "Normal",
                            currentModeArg: curMode.width + "x" + curMode.height + "@" + curHz,
                            currentModeLabel: curMode.width + " × " + curMode.height + " @ " + curHz + " Hz",
                            modes: formattedModes
                        };
                    }
                    monitorTab.liveOutputMap = live;
                    // config.kdl is the hard source of truth; niri live output only supplements it.
                    monitorTab.rebuildMonitors();
                    // Detect a refresh that clobbered a freshly-saved position (the race).
                    if (monitorTab.lastSaveDoneMs > 0 && (Date.now() - monitorTab.lastSaveDoneMs) < 3000) {
                        var next = monitorTab.monitors;
                        for (var ci = 0; ci < next.length; ci++) {
                            var nm = next[ci].name;
                            var sp = monitorTab.lastSavedPositions[nm];
                            if (sp !== undefined && (sp.x !== next[ci].x || sp.y !== next[ci].y)) {
                                dbg("niriProc", "!! CLOBBER: " + nm + " saved=(" + sp.x + "," + sp.y + ") but niri reports=(" + next[ci].x + "," + next[ci].y + ") after reload (savedAgo=" + (Date.now() - monitorTab.lastSaveDoneMs) + "ms)");
                            }
                        }
                    }
                    dbg("niriProc", "live outputs merged onto config.kdl source of truth -> " + monitorTab.fmtMonList());
                } catch (e) {
                    console.warn("[MonitorTab] JSON parse error: " + e);
                }
                monitorTab.refreshing = false;
            }
        }
        stderr: StdioCollector {
            onStreamFinished: {
                if (text && text.trim()) console.warn("[MonitorTab] niriProc stderr: " + text);
                dbg("niriProc", "stderr finished (refreshing=false)");
                monitorTab.refreshing = false;
            }
        }
    }

    Process {
        id: brightnessProc
        running: false
        command: ["sh", "-c", "for d in /sys/class/backlight/*; do [ -f \"$d/brightness\" ] && [ -f \"$d/max_brightness\" ] && printf '%s|%s|%s\\n' \"$(basename \"$d\")\" \"$(cat \"$d/brightness\")\" \"$(cat \"$d/max_brightness\")\"; done"]
        stdout: StdioCollector {
            onStreamFinished: {
                var lines = text.trim().split("\n");
                var map = {};
                for (var i = 0; i < lines.length; i++) {
                    var parts = lines[i].split("|");
                    if (parts.length === 3) {
                        var cur = parseInt(parts[1], 10);
                        var max = parseInt(parts[2], 10);
                        if (max > 0) {
                            map[parts[0]] = { dev: parts[0], pct: Math.round(100 * cur / max) };
                        }
                    }
                }
                monitorTab.brightnessMap = map;
                // Brightness supplements the config.kdl-driven model; rebuild so it shows.
                monitorTab.rebuildMonitors();
            }
        }
    }

    // ---- BRIGHTNESS (supplemental, refreshed on config.kdl change) ----

    function countChar(s, ch) {
        var n = 0;
        for (var i = 0; i < s.length; i++) {
            if (s[i] === ch) n++;
        }
        return n;
    }

    // Sequential save process: writes config.kdl -> reloads niri config -> only THEN allows refresh
    Process {
        id: saveConfigProc
        running: false
        onExited: (exitCode) => {
            dbg("saveConfigProc", "onExited exitCode=" + exitCode + " (last cmd: write config.kdl + niri msg action load-config-file)");
            monitorTab.lastSaveDoneMs = Date.now();
            saveUnlockTimer.restart();
            if (exitCode === 0 && typeof shell.showToast === "function") {
                shell.showToast("Monitor layout applied & saved", "\uf108");
            }
        }
    }

    Timer {
        id: saveUnlockTimer
        interval: 400
        repeat: false
        onTriggered: {
            dbg("saveUnlockTimer", "UNLOCKING isSaving -> refreshMonitors");
            monitorTab.isSaving = false;
            monitorTab.refreshMonitors();
        }
    }

    function persistAndApplyLayout(monList, liveNiriArgs) {
        var list = monList || monitors;
        var cfgPath = monitorTab.configKdlPath;
        var text = monitorTab.configKdlText;

        dbg("persist", "BEGIN list=" + fmtMonList() + " | text loaded? " + (!!text) + " (len=" + (text ? text.length : 0) + ") | liveNiriArgs=" + JSON.stringify(liveNiriArgs));
        // Snapshot intended positions so a later refresh can detect clobbering.
        monitorTab.lastSavedPositions = {};
        for (var si = 0; si < list.length; si++) lastSavedPositions[list[si].name] = { x: Math.round(list[si].x), y: Math.round(list[si].y) };
        monitorTab.lastSaveDoneMs = Date.now();
        dbg("persist", "SNAPSHOT intended positions for clobber-check: " + JSON.stringify(monitorTab.lastSavedPositions));

        monitorTab.isSaving = true;
        monitorTab.refreshing = true;

        // 1. Apply immediate runtime IPC change if provided
        var liveCmd = "";
        if (liveNiriArgs && liveNiriArgs.length > 0) {
            var escapedArgs = liveNiriArgs.map(function(a) { return "'" + String(a).replace(/'/g, "'\\''") + "'"; });
            liveCmd = "niri msg output " + escapedArgs.join(" ") + " && ";
        }

        // config.kdl is the hard source of truth: always (re)write it from the
        // current layout before applying anything to niri.
        var desired = {};
        for (var i = 0; i < list.length; i++) {
            var m = list[i];
            var body = "";
            if (!m.enabled) {
                body = "    off\n";
            } else {
                body += "    mode \"" + m.currentModeArg + "\"\n";
                body += "    scale " + m.scale + "\n";
                body += "    transform \"" + m.transform.toLowerCase() + "\"\n";
                body += "    position x=" + Math.round(m.x) + " y=" + Math.round(m.y) + "\n";
            }
            desired[m.name] = "\n" + body;
        }
        var result = "";
        if (!text) {
            // No existing config.kdl loaded: generate one from the current layout
            // so config.kdl becomes the source of truth instead of being skipped.
            for (var n = 0; n < list.length; n++) {
                var nm = list[n].name;
                result += "output \"" + nm + "\" {" + desired[nm] + "}\n\n";
            }
        } else {
            var re = /(output\s+"([^"]+)"\s*{)/g;
            var last = 0;
            var match;
            while ((match = re.exec(text)) !== null) {
                var openIdx = match.index + match[0].length - 1;
                var depth = 1;
                var idx = openIdx + 1;
                for (; idx < text.length && depth > 0; idx++) {
                    if (text[idx] === '{') depth++;
                    else if (text[idx] === '}') depth--;
                }
                var blockEnd = idx - 1;
                var outName = match[2];
                var bodyStr = (outName in desired) ? desired[outName] : text.substring(openIdx + 1, blockEnd);
                result += text.substring(last, openIdx + 1) + bodyStr + "}";
                last = blockEnd + 1;
            }
            result += text.substring(last);
        }
        var present = {};
        var re2 = /(output\s+"([^"]+)"\s*{)/g;
        var mm;
        while ((mm = re2.exec(result)) !== null) present[mm[2]] = true;
        var additions = "";
        for (var n = 0; n < list.length; n++) {
            var nm = list[n].name;
            if (!(nm in present)) {
                additions += "output \"" + nm + "\" {" + desired[nm] + "}\n\n";
            }
        }
        if (additions !== "") {
            var incIdx = result.indexOf('include "noctalia.kdl"');
            if (incIdx >= 0) result = result.substring(0, incIdx) + additions + result.substring(incIdx);
            else result = result + "\n" + additions;
        }
        // config.kdl (our source of truth) holds the output blocks inline. If it
        // carries a dangling include for a missing monitor.kdl (nwg-displays
        // legacy), drop it so niri can actually load/validate the config.
        result = stripDanglingIncludes(result);
        if (countChar(result, '{') !== countChar(result, '}')) {
            dbg("persist", "ABORT brace mismatch result=" + result.substring(0, 400));
            monitorTab.isSaving = false;
            monitorTab.refreshing = false;
            if (typeof shell.showToast === "function") {
                shell.showToast("Config rewrite failed (brace mismatch)", "\uf071");
            }
            return;
        }
        // DEBUG: show the output block for the monitor that just changed
        var changedNames = list.map(function(mm) { return mm.name; });
        dbg("persist", "NEW KDL output blocks:");
        var dbgRe = /(output\s+"([^"]+)"\s*\{[^}]*\})/g;
        var dm, dbgBlocks = [];
        while ((dm = dbgRe.exec(result)) !== null) dbgBlocks.push(dm[1].trim());
        dbg("persist", JSON.stringify(dbgBlocks, null, 0));
        dbg("persist", "COMMAND=" + ('cp "' + cfgPath + '" "' + cfgPath + '.bak" 2>/dev/null || true && printf "%s" "<base64>" | base64 -d > "' + cfgPath + '" && ' + liveCmd + 'niri msg action load-config-file'));
        // Update cached KDL text AND parsed map in memory immediately so consecutive
        // drags/edits stay consistent and rebuildMonitors() can't revert positions
        // before the file finishes reloading.
        monitorTab.configKdlText = result;
        monitorTab.configMonitorMap = monitorTab.parseConfigKdl(result);
        var bakPath = cfgPath + ".bak";
        var b64 = toBase64Utf8(result);
        // config.kdl is written FIRST (hard source of truth), then an instant live
        // IPC apply, then an authoritative reload from config.kdl so niri can never
        // override the persisted layout. The backup is non-fatal: when config.kdl
        // does not exist yet (first save), there is nothing to back up, but the
        // write and niri commands must still run.
        var cmd = 'cp "' + cfgPath + '" "' + bakPath + '" 2>/dev/null || true && printf "%s" "' + b64 + '" | base64 -d > "' + cfgPath + '" && ' + liveCmd + 'niri msg action load-config-file';
        saveConfigProc.command = ["sh", "-c", cmd];
        saveConfigProc.running = false;
        saveConfigProc.running = true;
    }

    function applyMonitorMutation(idx, mutatorFn, niriArgs, targetName) {
        var targetIdx = idx;
        if (targetName !== undefined && targetName !== null && targetName !== "") {
            // Resolve by NAME so a monitors reorder between press/release can never mutate the wrong output.
            var found = -1;
            for (var q = 0; q < monitors.length; q++) if (monitors[q].name === targetName) { found = q; break; }
            if (found >= 0) targetIdx = found;
            else dbg("applyMut", "WARN name '" + targetName + "' not found, falling back to idx=" + idx);
        }
        if (targetIdx < 0 || targetIdx >= monitors.length) { dbg("applyMut", "RETURN idx out of range " + targetIdx + " len=" + monitors.length); return; }
        if (targetName !== undefined && targetName !== null && monitors[targetIdx].name !== targetName)
            dbg("applyMut", "WARN mismatch idx=" + idx + " name=" + monitors[idx].name + " targetName=" + targetName + " -> using idx " + targetIdx + "=" + monitors[targetIdx].name);
        dbg("applyMut", "BEGIN idx=" + targetIdx + " name=" + monitors[targetIdx].name + " niriArgs=" + JSON.stringify(niriArgs) + " | before: " + fmtMonList());
        var copy = monitors.slice();
        var updated = Object.assign({}, copy[targetIdx]);
        mutatorFn(updated);
        copy[targetIdx] = updated;
        monitors = copy;
        positionVersion++;
        dbg("applyMut", "AFTER local update name=" + updated.name + " -> " + fmtMon(updated) + " | now: " + fmtMonList());
        persistAndApplyLayout(copy, niriArgs);
    }

    function setBrightness(dev, pct) {
        if (!dev) return;
        var cmd = "brightnessctl -d '" + dev + "' set " + Math.round(pct) + "% 2>/dev/null || echo " + Math.round(pct / 100.0 * 255) + " > /sys/class/backlight/" + dev + "/brightness 2>/dev/null";
        Quickshell.execDetached(["sh", "-c", cmd]);
    }

    // Resolve a drag candidate into a non-overlapping position, mirroring nwg-displays:
    // snap to other monitors' edges within a small threshold (so dropped-adjacent
    // monitors end up exactly touching), and otherwise resolve any overlap with the
    // MINIMAL translation (no cascading pushes that fling a monitor far away).
    function resolveNonOverlappingPosition(idx, candX, candY) {
        var cur = monitors[idx];
        dbg("resolve", "idx=" + idx + " name=" + (cur?cur.name:"?") + " cand=(" + candX + "," + candY + ") curPos=(" + cur.x + "," + cur.y + ")");
        var w = cur.width;
        var h = cur.height;
        var x = Math.round(candX / 10) * 10;
        var y = Math.round(candY / 10) * 10;
        // nwg-displaces snaps to edges; we use a small threshold so a deliberate
        // placement isn't overridden. minGap = 0 so monitors TOUCH (niri only lets
        // the cursor cross where edges are exactly adjacent; any gap blocks it).
        var snapDist = 20;
        var minGap = 0;

        // Snap to nearest edge of each other monitor (nwg-displays snap logic).
        for (var j = 0; j < monitors.length; j++) {
            if (j === idx) continue;
            var o = monitors[j];
            if (Math.abs(x - (o.x + o.width)) < snapDist) x = o.x + o.width + minGap;
            if (Math.abs((x + w) - o.x) < snapDist) x = o.x - w - minGap;
            if (Math.abs(x - o.x) < snapDist) x = o.x;
            if (Math.abs(y - o.y) < snapDist) y = o.y;
            if (Math.abs(y - (o.y + o.height)) < snapDist) y = o.y + o.height + minGap;
            if (Math.abs((y + h) - o.y) < snapDist) y = o.y - h - minGap;
        }

        // Resolve any remaining overlap by the minimal translation toward each
        // conflicting monitor, applying the smallest non-overlapping shift only.
        for (var pass = 0; pass < 4; pass++) {
            var moved = false;
            for (var k = 0; k < monitors.length; k++) {
                if (k === idx) continue;
                var b = monitors[k];
                var overlapX = Math.min(x + w, b.x + b.width) - Math.max(x, b.x);
                var overlapY = Math.min(y + h, b.y + b.height) - Math.max(y, b.y);
                if (overlapX > 0 && overlapY > 0) {
                    // Choose the smallest push-out so we don't fling the monitor far.
                    var candidates = [
                        { dx: b.x - w - minGap - x, dy: 0 },
                        { dx: b.x + b.width + minGap - x, dy: 0 },
                        { dx: 0, dy: b.y - h - minGap - y },
                        { dx: 0, dy: b.y + b.height + minGap - y }
                    ];
                    var best = candidates[0];
                    for (var c = 1; c < candidates.length; c++) {
                        var cx = x + candidates[c].dx;
                        var cy = y + candidates[c].dy;
                        if (Math.abs(cx - x) + Math.abs(cy - y) < Math.abs(best.dx) + Math.abs(best.dy)) best = candidates[c];
                    }
                    x += best.dx;
                    y += best.dy;
                    moved = true;
                }
            }
            if (!moved) break;
        }
        dbg("resolve", "-> final=(" + Math.round(x) + "," + Math.round(y) + ") (orig cand was " + Math.round(candX/10)*10 + "," + Math.round(candY/10)*10 + ")");
        return { x: Math.round(x), y: Math.round(y) };
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.topMargin: 8
        anchors.bottomMargin: 14
        spacing: 12
        // ============================================================
        // LEFT PANEL: wdisplays Arrangement Canvas + Output Selector
        // ============================================================
        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            radius: 14
            color: "#131317"
            border.color: "#222228"
            border.width: 1
            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 12
                spacing: 8
                RowLayout {
                    Layout.fillWidth: true
                    Row {
                        spacing: 6
                        Text { text: "\uf108"; color: theme.accent; font.pixelSize: 11; font.family: theme.iconFont; anchors.verticalCenter: parent.verticalCenter }
                        Text { text: "DISPLAYS"; color: theme.textMuted; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont; anchors.verticalCenter: parent.verticalCenter }
                        Text { text: monitorTab.monitors.length; color: theme.textDim; font.pixelSize: 10; font.family: theme.uiFont; anchors.verticalCenter: parent.verticalCenter }
                    }
                    Item { Layout.fillWidth: true }
                    Text {
                        text: monitorTab.isSaving ? "Saving layout..." : "Drag screens to arrange"
                        color: monitorTab.isSaving ? theme.accent : theme.textDim
                        font.pixelSize: 9
                        font.family: theme.uiFont
                    }
                    Rectangle {
                        width: 24; height: 24; radius: 7
                        color: "#18181E"
                        border.color: monitorTab.refreshing ? theme.accent : "#26262C"
                        border.width: 1
                        HoverHandler { id: refHov; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: monitorTab.refreshMonitors() }
                        Text {
                            anchors.centerIn: parent
                            text: "\uf021"
                            color: refHov.hovered ? theme.accent : theme.textMuted
                            font.pixelSize: 10
                            font.family: theme.iconFont
                            NumberAnimation on rotation {
                                running: monitorTab.refreshing
                                loops: Animation.Infinite
                                from: 0; to: -360; duration: 900
                            }
                        }
                    }
                }

                // Interactive wdisplays Arrangement Canvas
                Rectangle {
                    id: canvasBox
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    radius: 10
                    color: "#0C0C10"
                    border.color: "#1E1E26"
                    border.width: 1
                    clip: true
                    readonly property var bounds: {
                        var _v = monitorTab.positionVersion;
                        if (monitorTab.monitors.length === 0) return { minX: 0, minY: 0, maxX: 1920, maxY: 1080 };
                        var minX = 999999, minY = 999999, maxX = -999999, maxY = -999999;
                        for (var i = 0; i < monitorTab.monitors.length; i++) {
                            var m = monitorTab.monitors[i];
                            minX = Math.min(minX, m.x);
                            minY = Math.min(minY, m.y);
                            maxX = Math.max(maxX, m.x + m.width);
                            maxY = Math.max(maxY, m.y + m.height);
                        }
                        return { minX: minX, minY: minY, maxX: maxX, maxY: maxY };
                    }
                    readonly property real fitScale: {
                        var totalW = Math.max(1, bounds.maxX - bounds.minX);
                        var totalH = Math.max(1, bounds.maxY - bounds.minY);
                        return Math.max(0.02, Math.min((width - 40) / totalW, (height - 40) / totalH, 0.14));
                    }
                    readonly property real offsetX: (width - (bounds.maxX - bounds.minX) * fitScale) / 2 - bounds.minX * fitScale
                    readonly property real offsetY: (height - (bounds.maxY - bounds.minY) * fitScale) / 2 - bounds.minY * fitScale
                    Repeater {
                        model: monitorTab.monitors
                        delegate: Rectangle {
                            id: screenCard
                            required property var modelData
                            required property int index
                            readonly property bool isSelected: index === monitorTab.selectedMonitorIdx
                            property bool dragging: false
                            x: dragging ? x : (canvasBox.offsetX + modelData.x * canvasBox.fitScale)
                            y: dragging ? y : (canvasBox.offsetY + modelData.y * canvasBox.fitScale)
                            width: Math.max(58, modelData.width * canvasBox.fitScale)
                            height: Math.max(38, modelData.height * canvasBox.fitScale)
                            radius: 7
                            color: isSelected ? "#1F1D30" : "#16161D"
                            border.color: isSelected ? theme.accent : "#32323E"
                            border.width: isSelected ? 2 : 1
                            opacity: modelData.enabled ? 1.0 : 0.45
                            z: isSelected ? 10 : 1
                            Column {
                                anchors.centerIn: parent
                                spacing: 2
                                Rectangle {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    width: tagLbl.implicitWidth + 10
                                    height: 16
                                    radius: 4
                                    color: isSelected ? theme.accent : "#252530"
                                    Text {
                                        id: tagLbl
                                        anchors.centerIn: parent
                                        text: (index + 1) + " · " + modelData.name
                                        color: isSelected ? "#050505" : theme.text
                                        font.pixelSize: 9
                                        font.bold: true
                                        font.family: theme.uiFont
                                    }
                                }
                                Text {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    text: modelData.width + "×" + modelData.height
                                    color: theme.textMuted
                                    font.pixelSize: 8
                                    font.family: theme.uiFont
                                }
                            }
                            MouseArea {
                                anchors.fill: parent
                                cursorShape: Qt.OpenHandCursor
                                drag.target: screenCard
                                drag.axis: Drag.XAndYAxis
                                onPressed: {
                                    monitorTab.selectedMonitorName = modelData.name;
                                    screenCard.dragging = true;
                                    cursorShape = Qt.ClosedHandCursor;
                                }
                                onReleased: {
                                    if (!screenCard.dragging) return;
                                    var visualX = screenCard.x - canvasBox.offsetX;
                                    var visualY = screenCard.y - canvasBox.offsetY;
                                    var rawX = visualX / canvasBox.fitScale;
                                    var rawY = visualY / canvasBox.fitScale;
                                    // Bound the dragged display to the layout region so it cannot be dragged off to infinity.
                                    var bounded = monitorTab.clampToLayoutBounds(rawX, rawY, modelData.width, modelData.height);
                                    rawX = bounded.x;
                                    rawY = bounded.y;
                                    screenCard.dragging = false;
                                    cursorShape = Qt.OpenHandCursor;
                                    dbg("drag", "RELEASED idx=" + index + " name=" + modelData.name + " | delegate idx now " + index + " | resolved=" + JSON.stringify({x: Math.round(rawX / 10) * 10, y: Math.round(rawY / 10) * 10}) + " | beforeResolve: " + fmtMonList());
                                    var resolved = monitorTab.resolveNonOverlappingPosition(index, rawX, rawY);
                                    dbg("drag", "applyMonitorMutation(idx=" + index + ", name=" + modelData.name + ", resolved=" + JSON.stringify(resolved) + ")");
                                    monitorTab.applyMonitorMutation(
                                        index,
                                        function(m) { m.x = resolved.x; m.y = resolved.y; },
                                        [modelData.name, "position", "set", resolved.x.toString(), resolved.y.toString()],
                                        modelData.name
                                    );
                                }
                            }
                        }
                    }
                }

                // Output Selector Tabs
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    Repeater {
                        model: monitorTab.monitors
                        delegate: Rectangle {
                            required property var modelData
                            required property int index
                            readonly property bool active: index === monitorTab.selectedMonitorIdx
                            Layout.fillWidth: true
                            height: 28
                            radius: 8
                            color: active ? theme.accent : "#18181E"
                            border.color: active ? theme.accent : "#262630"
                            border.width: 1
                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: monitorTab.selectedMonitorName = modelData.name }
                            Row {
                                anchors.centerIn: parent
                                spacing: 5
                                Rectangle {
                                    width: 6; height: 6; radius: 3
                                    anchors.verticalCenter: parent.verticalCenter
                                    color: active ? "#050505" : (modelData.enabled ? "#34D399" : "#6E6E76")
                                }
                                Text {
                                    text: (index + 1) + ". " + modelData.name
                                    color: active ? "#050505" : theme.text
                                    font.pixelSize: 10
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                            }
                        }
                    }
                }
            }
        }

        // ============================================================
        // RIGHT PANEL: Monitor Properties & Controls
        // ============================================================
        Rectangle {
            visible: monitorTab.selectedMon !== null
            Layout.preferredWidth: 345
            Layout.fillHeight: true
            radius: 14
            color: "#131317"
            border.color: "#222228"
            border.width: 1
            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 12
                spacing: 8
                // Monitor Header + Power Toggle
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8
                    Rectangle {
                        width: 28; height: 28; radius: 8
                        color: (monitorTab.selectedMon && monitorTab.selectedMon.enabled) ? "#1A3A2A" : "#3A1A1A"
                        border.color: (monitorTab.selectedMon && monitorTab.selectedMon.enabled) ? "#34D399" : "#F87171"
                        border.width: 1
                        Text {
                            anchors.centerIn: parent
                            text: "\uf108"
                            color: (monitorTab.selectedMon && monitorTab.selectedMon.enabled) ? "#34D399" : "#F87171"
                            font.pixelSize: 12
                            font.family: theme.iconFont
                        }
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0
                        Text {
                            Layout.fillWidth: true
                            text: monitorTab.selectedMon ? monitorTab.selectedMon.name : ""
                            color: theme.text
                            font.pixelSize: 12
                            font.bold: true
                            font.family: theme.uiFont
                            elide: Text.ElideRight
                        }
                        Text {
                            Layout.fillWidth: true
                            text: monitorTab.selectedMon ? ((monitorTab.selectedMon.make ? monitorTab.selectedMon.make + " " : "") + (monitorTab.selectedMon.modelName || monitorTab.selectedMon.name)) : ""
                            color: theme.textMuted
                            font.pixelSize: 9
                            font.family: theme.uiFont
                            elide: Text.ElideRight
                        }
                    }
                    Rectangle {
                        width: 56; height: 24; radius: 12
                        color: (monitorTab.selectedMon && monitorTab.selectedMon.enabled) ? "#162E24" : "#26181B"
                        border.color: (monitorTab.selectedMon && monitorTab.selectedMon.enabled) ? "#34D399" : "#F87171"
                        border.width: 1
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler {
                            onTapped: {
                                var m = monitorTab.selectedMon;
                                if (!m) return;
                                var nextState = !m.enabled;
                                monitorTab.applyMonitorMutation(
                                    monitorTab.selectedMonitorIdx,
                                    function(obj) { obj.enabled = nextState; },
                                    [m.name, nextState ? "on" : "off"]
                                );
                            }
                        }
                        Text {
                            anchors.centerIn: parent
                            text: (monitorTab.selectedMon && monitorTab.selectedMon.enabled) ? "Active" : "Off"
                            color: (monitorTab.selectedMon && monitorTab.selectedMon.enabled) ? "#34D399" : "#F87171"
                            font.pixelSize: 9
                            font.bold: true
                            font.family: theme.uiFont
                        }
                    }
                }

                // Compact Brightness Bar
                Rectangle {
                    visible: monitorTab.selectedMon !== null && monitorTab.selectedMon.brightness >= 0
                    Layout.fillWidth: true
                    Layout.preferredHeight: 30
                    radius: 8
                    color: "#18181E"
                    border.color: "#24242C"
                    border.width: 1
                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 10
                        anchors.rightMargin: 10
                        spacing: 8
                        Text { text: "\uf185"; color: theme.accent; font.pixelSize: 11; font.family: theme.iconFont }
                        Slider {
                            id: bSlider
                            Layout.fillWidth: true
                            implicitHeight: 18
                            from: 1; to: 100
                            value: monitorTab.selectedMon ? Math.max(1, monitorTab.selectedMon.brightness) : 50
                            onPressedChanged: {
                                if (!pressed && monitorTab.selectedMon) {
                                    monitorTab.setBrightness(monitorTab.selectedMon.brightnessDev, value);
                                }
                            }
                            background: Rectangle {
                                x: parent.leftPadding; y: parent.topPadding + parent.availableHeight / 2 - height / 2
                                width: parent.availableWidth; height: 4; radius: 2; color: "#26262E"
                                Rectangle { width: parent.visualPosition * parent.width; height: parent.height; radius: 2; color: theme.accent }
                            }
                            handle: Rectangle {
                                x: parent.leftPadding + parent.visualPosition * (parent.availableWidth - width)
                                y: parent.topPadding + parent.availableHeight / 2 - height / 2
                                width: 12; height: 12; radius: 6; color: "#FFFFFF"
                            }
                        }
                        Text { text: Math.round(bSlider.value) + "%"; color: theme.text; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont }
                    }
                }

                // Resolution & Refresh Dropdown
                Rectangle {
                    id: modeBox
                    Layout.fillWidth: true
                    Layout.preferredHeight: 32
                    radius: 8
                    color: "#18181E"
                    border.color: resPopup.visible ? theme.accent : "#26262C"
                    border.width: 1
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: resPopup.visible ? resPopup.close() : resPopup.open() }
                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 10
                        anchors.rightMargin: 10
                        spacing: 8
                        Text { text: "\uf108"; color: theme.textMuted; font.pixelSize: 10; font.family: theme.iconFont }
                        Text {
                            Layout.fillWidth: true
                            text: monitorTab.selectedMon ? monitorTab.selectedMon.currentModeLabel : "Select mode..."
                            color: theme.text
                            font.pixelSize: 10
                            font.bold: true
                            font.family: theme.uiFont
                            elide: Text.ElideRight
                        }
                        Text { text: "\uf078"; color: theme.textMuted; font.pixelSize: 9; font.family: theme.iconFont }
                    }
                    Popup {
                        id: resPopup
                        y: parent.height + 4
                        width: modeBox.width
                        height: Math.min(180, (monitorTab.selectedMon ? monitorTab.selectedMon.modes.length : 1) * 30 + 12)
                        padding: 6
                        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent
                        background: Rectangle { color: "#14141A"; radius: 10; border.color: theme.accent; border.width: 1 }
                        contentItem: ListView {
                            clip: true
                            spacing: 2
                            model: monitorTab.selectedMon ? monitorTab.selectedMon.modes : []
                            delegate: Rectangle {
                                required property var modelData
                                width: ListView.view.width
                                height: 26
                                radius: 6
                                color: modelData.isCurrent ? theme.chipActiveBg : (mHov.hovered ? "#1E1E26" : "transparent")
                                HoverHandler { id: mHov; cursorShape: Qt.PointingHandCursor }
                                TapHandler {
                                    onTapped: {
                                        var m = monitorTab.selectedMon;
                                        if (m) {
                                            monitorTab.applyMonitorMutation(
                                                monitorTab.selectedMonitorIdx,
                                                function(obj) {
                                                    obj.currentModeArg = modelData.modeArg;
                                                    obj.currentModeLabel = modelData.label;
                                                },
                                                [m.name, "mode", modelData.modeArg]
                                            );
                                        }
                                        resPopup.close();
                                    }
                                }
                                Text {
                                    anchors.fill: parent
                                    anchors.leftMargin: 8; anchors.rightMargin: 8
                                    verticalAlignment: Text.AlignVCenter
                                    text: modelData.label
                                    color: modelData.isCurrent ? theme.accent : theme.text
                                    font.pixelSize: 10
                                    font.family: theme.uiFont
                                }
                            }
                        }
                    }
                }

                // Orientation Row
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 5
                    Text { text: "ORIENTATION"; color: theme.textMuted; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont; Layout.preferredWidth: 74 }
                    Repeater {
                        model: [
                            { label: "Normal", val: "normal", match: "Normal" },
                            { label: "90°", val: "90", match: "90" },
                            { label: "180°", val: "180", match: "180" },
                            { label: "270°", val: "270", match: "270" }
                        ]
                        Rectangle {
                            required property var modelData
                            readonly property bool active: monitorTab.selectedMon !== null &&
                                (monitorTab.selectedMon.transform === modelData.match || monitorTab.selectedMon.transform.toLowerCase() === modelData.val)
                            Layout.fillWidth: true
                            height: 24
                            radius: 7
                            color: active ? theme.accent : "#18181E"
                            border.color: active ? theme.accent : "#262630"
                            border.width: 1
                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler {
                                onTapped: {
                                    var m = monitorTab.selectedMon;
                                    if (!m) return;
                                    monitorTab.applyMonitorMutation(
                                        monitorTab.selectedMonitorIdx,
                                        function(obj) { obj.transform = modelData.match; },
                                        [m.name, "transform", modelData.val]
                                    );
                                }
                            }
                            Text {
                                anchors.centerIn: parent
                                text: modelData.label
                                color: active ? "#050505" : theme.textMuted
                                font.pixelSize: 9
                                font.bold: active
                                font.family: theme.uiFont
                            }
                        }
                    }
                }

                // Scale Row
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 4
                    Text { text: "SCALE"; color: theme.textMuted; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont; Layout.preferredWidth: 74 }
                    Repeater {
                        model: [1.0, 1.25, 1.5, 1.75, 2.0]
                        Rectangle {
                            required property real modelData
                            readonly property bool active: monitorTab.selectedMon !== null && Math.abs(monitorTab.selectedMon.scale - modelData) < 0.01
                            Layout.fillWidth: true
                            height: 24
                            radius: 7
                            color: active ? theme.accent : "#18181E"
                            border.color: active ? theme.accent : "#262630"
                            border.width: 1
                            HoverHandler { cursorShape: Qt.PointingHandCursor }
                            TapHandler {
                                onTapped: {
                                    var m = monitorTab.selectedMon;
                                    if (!m) return;
                                    monitorTab.applyMonitorMutation(
                                        monitorTab.selectedMonitorIdx,
                                        function(obj) { obj.scale = modelData; },
                                        [m.name, "scale", modelData.toString()]
                                    );
                                }
                            }
                            Text {
                                anchors.centerIn: parent
                                text: modelData + "×"
                                color: active ? "#050505" : theme.textMuted
                                font.pixelSize: 9
                                font.bold: active
                                font.family: theme.uiFont
                            }
                        }
                    }
                }

                // Position (X / Y) + Apply Row
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    Text { text: "POSITION"; color: theme.textMuted; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont; Layout.preferredWidth: 74 }
                    Rectangle {
                        Layout.fillWidth: true
                        height: 26
                        radius: 7
                        color: "#18181E"
                        border.color: posXInput.activeFocus ? theme.accent : "#262630"
                        border.width: 1
                        RowLayout {
                            anchors.fill: parent; anchors.leftMargin: 7; anchors.rightMargin: 7; spacing: 4
                            Text { text: "X"; color: theme.textDim; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont }
                            TextInput {
                                id: posXInput
                                Layout.fillWidth: true
                                color: theme.text
                                font.pixelSize: 10
                                font.bold: true
                                font.family: theme.uiFont
                                text: monitorTab.selectedMon ? monitorTab.selectedMon.x.toString() : "0"
                                selectByMouse: true
                            }
                        }
                    }
                    Rectangle {
                        Layout.fillWidth: true
                        height: 26
                        radius: 7
                        color: "#18181E"
                        border.color: posYInput.activeFocus ? theme.accent : "#262630"
                        border.width: 1
                        RowLayout {
                            anchors.fill: parent; anchors.leftMargin: 7; anchors.rightMargin: 7; spacing: 4
                            Text { text: "Y"; color: theme.textDim; font.pixelSize: 9; font.bold: true; font.family: theme.uiFont }
                            TextInput {
                                id: posYInput
                                Layout.fillWidth: true
                                color: theme.text
                                font.pixelSize: 10
                                font.bold: true
                                font.family: theme.uiFont
                                text: monitorTab.selectedMon ? monitorTab.selectedMon.y.toString() : "0"
                                selectByMouse: true
                            }
                        }
                    }
                    Rectangle {
                        width: 56; height: 26; radius: 7
                        color: theme.accent
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler {
                            onTapped: {
                                var m = monitorTab.selectedMon;
                                if (!m) return;
                                var rx = parseInt(posXInput.text, 10) || 0;
                                var ry = parseInt(posYInput.text, 10) || 0;
                                var bounded = monitorTab.clampToLayoutBounds(rx, ry, m.width, m.height);
                                rx = bounded.x;
                                ry = bounded.y;
                                var resolved = monitorTab.resolveNonOverlappingPosition(monitorTab.selectedMonitorIdx, rx, ry);
                                monitorTab.applyMonitorMutation(
                                    monitorTab.selectedMonitorIdx,
                                    function(obj) { obj.x = resolved.x; obj.y = resolved.y; },
                                    [m.name, "position", "set", resolved.x.toString(), resolved.y.toString()]
                                );
                            }
                        }
                        Text { anchors.centerIn: parent; text: "Apply"; color: "#050505"; font.pixelSize: 10; font.bold: true; font.family: theme.uiFont }
                    }
                }
            }
        }
        // ============================================================
        // ON-SCREEN CORNER IDENTIFICATION OSD (created only while visible)
        // ============================================================
        Loader {
            active: monitorTab.visible
            sourceComponent: osdComponent
        }

        Component {
            id: osdComponent
            Variants {
                model: Quickshell.screens
                PanelWindow {
                    id: idOverlay
                    required property var modelData
                    screen: modelData
                    visible: monitorTab.visible
                    anchors.bottom: true
                    anchors.left: true
                    margins.bottom: 24
                    margins.left: 24
                    WlrLayershell.layer: WlrLayer.Overlay
                    WlrLayershell.namespace: "notch-monitor-id"
                    exclusionMode: ExclusionMode.Ignore
                    color: "transparent"
                    implicitWidth: idPill.width + 8
                    implicitHeight: idPill.height + 8
                    mask: Region {}
                    readonly property var matchedMon: {
                        var sName = modelData ? modelData.name : "";
                        for (var i = 0; i < monitorTab.monitors.length; i++) {
                            if (monitorTab.monitors[i].name === sName) {
                                return { data: monitorTab.monitors[i], index: i };
                            }
                        }
                        return null;
                    }
                    readonly property bool isSelected: matchedMon !== null && matchedMon.index === monitorTab.selectedMonitorIdx
                    Rectangle {
                        id: idPill
                        anchors.centerIn: parent
                        width: idRow.implicitWidth + 24
                        height: 44
                        radius: 13
                        color: "#E8131317"
                        border.color: idOverlay.isSelected ? theme.accent : "#2E2E3A"
                        border.width: idOverlay.isSelected ? 2 : 1
                        RowLayout {
                            id: idRow
                            anchors.centerIn: parent
                            spacing: 10
                            Rectangle {
                                width: 26
                                height: 26
                                radius: 8
                                color: idOverlay.isSelected ? theme.accent : "#24242E"
                                Text {
                                    anchors.centerIn: parent
                                    text: idOverlay.matchedMon ? String(idOverlay.matchedMon.index + 1) : "?"
                                    color: idOverlay.isSelected ? "#050505" : theme.text
                                    font.pixelSize: 13
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                            }
                            Column {
                                spacing: 1
                                Text {
                                    text: idOverlay.modelData ? idOverlay.modelData.name : "Unknown"
                                    color: idOverlay.isSelected ? theme.accent : theme.text
                                    font.pixelSize: 12
                                    font.bold: true
                                    font.family: theme.uiFont
                                }
                                Text {
                                    text: idOverlay.matchedMon
                                    ? (idOverlay.matchedMon.data.width + "×" + idOverlay.matchedMon.data.height + " · " + idOverlay.matchedMon.data.scale + "×")
                                    : ""
                                    color: theme.textMuted
                                    font.pixelSize: 9
                                    font.family: theme.uiFont
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
