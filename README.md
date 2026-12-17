# notch-niri

A glossy, dynamic notch shell for Niri/Wayland built with Quickshell. Collapsed media/workspace pill that expands into a hover peek, then into a full bento hub with Home, Media, Shelf, and Notes tabs.

## States

- **Collapsed (pill):** workspace badge, clock, date, or now-playing media marquee with visualizer bars
- **Hover peek:** Nook mode (media info + week calendar) or Tray mode (drag-and-drop dropzone). Lock button keeps peek open until toggled off
- **Expanded hub:** bento layout with Home (audio/brightness/toggles), Media (Mpris player), Shelf (file staging), Notes tabs

## File Shelf

Drag files onto the collapsed pill, hover Tray view, or empty space in states 0/1 to stage them. Items persist as URI pointers in `~/.local/share/quickshell/<shell-id>/glossy-notch-shelf.json` — originals are never copied or moved. Shelf cards support drag-out (`text/uri-list`) back to file managers, browsers, and terminals.

## Controls

- Hover pill → peek
- Click pill or peek → expand
- Move off peek → auto-collapse after 220ms (unless locked)
- Click empty space / Escape / header collapse button → collapse
- Transport buttons in peek control Mpris playback

## Requirements

- Quickshell (Qt 6.12)
- Niri compositor (Wayland)
- `bluez`/`bluetoothctl`, `wpctl`, `brightnessctl`, `zenity` (optional file picker)

## Layout

`shell.qml` — root shell, state machine, IPC handler, shelf model
`LivePill.qml` — collapsed pill with Mpris media display
`PeekPill.qml` — hover peek (Nook/Tray modes)
`NotchXHeader.qml` — expanded hub header with tab strip
`HomeTab.qml` — audio/brightness/toggles
`MediaTab.qml` — expanded media player
`ShelfTab.qml` — file staging shelf
`NotesTab.qml` — quick notes
`NotchShape.qml`, `Theme.qml`, `GlossySlider.qml`, `Scrubber.qml` — shared components
