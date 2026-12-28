//! Central Material Symbols icon system.
//!
//! All glyphs come from the variable **"Material Symbols Rounded"** font
//! (`ttf-material-symbols-variable`, installed at
//! `/usr/share/fonts/TTF/MaterialSymbolsRounded[FILL,GRAD,opsz,wght].ttf`).
//! Material Symbols is a *ligature* font: each `Icon` maps to its ligature
//! name, and the filled/outlined (and weight/grad/optical-size) appearance is
//! selected with the font's `FILL`/`wght`/`GRAD`/`opsz` axes — never with
//! raw Unicode code points or mixed Nerd Font glyphs.
//!
//! Use [`Icon`] with [`crate::ui::m3_icon`] / [`crate::ui::m3_icon_fn`] so
//! every icon in the shell is one typed, theme-aware widget.

use crabshell_ui::{Font, FontAxis, TextHinting};
use std::collections::HashMap;
use std::sync::OnceLock;

/// The primary icon family. Material Symbols Rounded (variable).
pub const MATERIAL_ICONS: &str = "Material Symbols Rounded";

/// Filled axes: `FILL=1`, semi-bold weight, no gradient, 24dp optical size.
const FILLED_AXES: &[FontAxis] = &[
    FontAxis::new(*b"FILL", 1.0),
    FontAxis::new(*b"wght", 500.0),
    FontAxis::new(*b"GRAD", 0.0),
    FontAxis::new(*b"opsz", 24.0),
];

/// Outlined axes: `FILL=0`, regular weight, no gradient, 24dp optical size.
const OUTLINED_AXES: &[FontAxis] = &[
    FontAxis::new(*b"FILL", 0.0),
    FontAxis::new(*b"wght", 400.0),
    FontAxis::new(*b"GRAD", 0.0),
    FontAxis::new(*b"opsz", 24.0),
];

/// Every UI glyph as a typed [`Icon`]. Variants map to their exact Material
/// Symbols ligature name (see [`Icon::glyph`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(dead_code)]
pub enum Icon {
    // Primary + secondary navigation tabs.
    Home,
    Media,
    Shelf,
    Notes,
    Calendar,
    Audio,
    Timer,
    Apps,
    Wallpaper,
    System,
    Monitor,
    Clipboard,
    Bluetooth,
    Network,
    Power,
    Notifications,
    Weather,
    Settings,
    // Session / system.
    Lock,
    Unlock,
    Logout,
    Suspend,
    Reboot,
    Shutdown,
    Expand,
    Collapse,
    // Media transport.
    Play,
    Pause,
    SkipNext,
    SkipPrevious,
    Shuffle,
    Repeat,
    Album,
    Equalizer,
    Tune,
    Refresh,
    VolumeHigh,
    VolumeLow,
    VolumeMute,
    Mic,
    MicOff,
    Headphones,
    Gamepad,
    Brightness,
    WeatherSunny,
    WeatherCloudy,
    WeatherRain,
    WeatherSnow,
    Schedule,
    // Search / nav / actions.
    Search,
    Close,
    ChevronDown,
    ChevronUp,
    ChevronLeft,
    ChevronRight,
    More,
    Pin,
    Star,
    Circle,
    Error,
    Warning,
    Info,
    ArrowLeft,
    ArrowRight,
    Visibility,
    VisibilityOff,
    Clock,
    Send,
    // Objects / files.
    Folder,
    FolderOpen,
    Image,
    File,
    Archive,
    Delete,
    Copy,
    Add,
    Check,
    Upload,
    Download,
    Save,
    Screenshot,
    Record,
    Web,
    GraphicEq,
    PlayCircle,
    // Battery levels.
    BatteryFull,
    BatteryThreeQuarter,
    BatteryHalf,
    BatteryQuarter,
    BatteryEmpty,
    BatteryChargingFull,
}

impl Icon {
    /// The exact Material Symbols ligature for this icon.
    pub const fn glyph(self) -> &'static str {
        match self {
            Icon::Home => "home",
            Icon::Media => "music_note",
            Icon::Shelf => "inventory_2",
            Icon::Notes => "edit_note",
            Icon::Calendar => "calendar_today",
            Icon::Audio => "volume_up",
            Icon::Timer => "timer",
            Icon::Apps => "apps",
            Icon::Wallpaper => "wallpaper",
            Icon::System => "memory",
            Icon::Monitor => "monitor",
            Icon::Clipboard => "content_paste",
            Icon::Bluetooth => "bluetooth",
            Icon::Network => "wifi",
            Icon::Power => "power_settings_new",
            Icon::Notifications => "notifications",
            Icon::Weather => "partly_cloudy_day",
            Icon::Settings => "settings",
            Icon::Lock => "lock",
            Icon::Unlock => "lock_open",
            Icon::Logout => "logout",
            Icon::Suspend => "bedtime",
            Icon::Reboot => "restart_alt",
            Icon::Shutdown => "power_settings_new",
            Icon::Expand => "expand_more",
            Icon::Collapse => "expand_less",
            Icon::Play => "play_arrow",
            Icon::Pause => "pause",
            Icon::SkipNext => "skip_next",
            Icon::SkipPrevious => "skip_previous",
            Icon::Shuffle => "shuffle",
            Icon::Repeat => "repeat",
            Icon::Album => "album",
            Icon::Equalizer => "equalizer",
            Icon::Tune => "tune",
            Icon::Refresh => "refresh",
            Icon::VolumeHigh => "volume_up",
            Icon::VolumeLow => "volume_down",
            Icon::VolumeMute => "volume_off",
            Icon::Mic => "mic",
            Icon::MicOff => "mic_off",
            Icon::Headphones => "headphones",
            Icon::Gamepad => "gamepad",
            Icon::Brightness => "brightness_6",
            Icon::WeatherSunny => "wb_sunny",
            Icon::WeatherCloudy => "wb_cloudy",
            Icon::WeatherRain => "rainy",
            Icon::WeatherSnow => "snowy",
            Icon::Schedule => "schedule",
            Icon::Search => "search",
            Icon::Close => "close",
            Icon::ChevronDown => "expand_more",
            Icon::ChevronUp => "expand_less",
            Icon::ChevronLeft => "chevron_left",
            Icon::ChevronRight => "chevron_right",
            Icon::More => "more_horiz",
            Icon::Pin => "push_pin",
            Icon::Star => "star",
            Icon::Circle => "circle",
            Icon::Error => "error",
            Icon::Warning => "warning",
            Icon::Info => "info",
            Icon::ArrowLeft => "arrow_left",
            Icon::ArrowRight => "arrow_right",
            Icon::Visibility => "visibility",
            Icon::VisibilityOff => "visibility_off",
            Icon::Clock => "access_time",
            Icon::Send => "send",
            Icon::Folder => "folder",
            Icon::FolderOpen => "folder_open",
            Icon::Image => "image",
            Icon::File => "description",
            Icon::Archive => "archive",
            Icon::Delete => "delete",
            Icon::Copy => "content_copy",
            Icon::Add => "add",
            Icon::Check => "check",
            Icon::Upload => "upload",
            Icon::Download => "download",
            Icon::Save => "save",
            Icon::Screenshot => "screenshot",
            Icon::Record => "fiber_smart_record",
            Icon::Web => "web",
            Icon::GraphicEq => "graphic_eq",
            Icon::PlayCircle => "play_circle",
            Icon::BatteryFull => "battery_full",
            Icon::BatteryThreeQuarter => "battery_5_bar",
            Icon::BatteryHalf => "battery_3_bar",
            Icon::BatteryQuarter => "battery_1_bar",
            Icon::BatteryEmpty => "battery_0_bar",
            Icon::BatteryChargingFull => "battery_charging_full",
        }
    }

    /// Canonical lowercase Material Symbols ligature for this icon.
    pub const fn as_str(self) -> &'static str {
        self.glyph()
    }
    /// Build the variable-font [`Font`] for this icon at `size` logical px.
    /// Sizes snap to integer pixels (no fractional glyph boxes) and the text
    /// uses normal hinting so strokes stay crisp; `filled` selects the `FILL`
    /// axis (1 = filled, 0 = outlined).
    #[allow(dead_code)]
    pub fn font(self, size: f32, filled: bool) -> Font {
        icon_font(size, filled)
    }
}

/// Variable-font **Material Symbols Rounded** [`Font`] for `size`, with the
/// `FILL` axis selecting filled/outlined. The family is pinned to
/// `MATERIAL_ICONS` so an icon can never fall back to the UI sans-serif.
///
/// Results are cached in a process-global `OnceLock`/`HashMap` keyed by
/// `(size_rounded, filled)` so repeated renders of the same icon at the same
/// size never re-resolve the font file or rebuild the axis set.
pub fn icon_font(size: f32, filled: bool) -> Font {
    let key = (size.round().max(1.0) as u32, filled);
    static CACHE: OnceLock<std::sync::Mutex<HashMap<(u32, bool), Font>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| std::sync::Mutex::new(HashMap::new()));
    {
        let read = cache.lock().unwrap();
        if let Some(font) = read.get(&key) {
            return *font;
        }
    }
    let axes = if filled { FILLED_AXES } else { OUTLINED_AXES };
    let font = Font::named(MATERIAL_ICONS, size.round().max(1.0))
        .axes(axes)
        .hinting(TextHinting::Normal);
    {
        let mut write = cache.lock().unwrap();
        write.insert(key, font);
    }
    font
}

/// Map a legacy Font Awesome / Nerd Font codepoint (or a bare ligature name)
/// to the closest [`Icon`]. Used as a bridge by shared helpers so existing
/// call sites keep working while migration continues; new code should use
/// [`Icon`] variants directly.
#[allow(dead_code)]
pub fn from_glyph(glyph: &str) -> Icon {
    match glyph {
        "star" => Icon::Star,
        "search" => Icon::Search,
        "grid_view" => Icon::Apps,
        "settings" => Icon::Settings,
        "home" => Icon::Home,
        "description" => Icon::File,
        "add" => Icon::Add,
        "refresh" => Icon::Refresh,
        "lock" => Icon::Lock,
        "logout" => Icon::Logout,
        "bedtime" => Icon::Suspend,
        "restart_alt" => Icon::Reboot,
        "shutdown" => Icon::Shutdown,
        "volume_off" => Icon::VolumeMute,
        "volume_up" => Icon::VolumeHigh,
        "image" => Icon::Image,
        "play_arrow" => Icon::Play,
        "pause" => Icon::Pause,
        "skip_previous" => Icon::SkipPrevious,
        "skip_next" => Icon::SkipNext,
        "chevron_right" => Icon::ChevronRight,
        "arrow_left" => Icon::ArrowLeft,
        "expand_all" => Icon::Expand,
        "expand_more" => Icon::ChevronDown,
        "expand_less" => Icon::ChevronUp,
        "folder_open" => Icon::FolderOpen,
        "folder" => Icon::Folder,
        "computer" => Icon::System,
        "volume_down" => Icon::VolumeLow,
        "notifications" => Icon::Notifications,
        "flash_on" => Icon::Power,
        "mic" => Icon::Mic,
        "headphones" => Icon::Headphones,
        "gamepad" => Icon::Gamepad,
        "mic_off" => Icon::MicOff,
        "brightness_6" => Icon::Brightness,
        "upload" => Icon::Upload,
        "archive" => Icon::Archive,
        "wifi" => Icon::Network,
        "delete" => Icon::Delete,
        "battery_full" => Icon::BatteryFull,
        "battery_5_bar" => Icon::BatteryThreeQuarter,
        "battery_3_bar" => Icon::BatteryHalf,
        "battery_1_bar" => Icon::BatteryQuarter,
        "battery_0_bar" => Icon::BatteryEmpty,
        "bluetooth" => Icon::Bluetooth,
        "partly_cloudy_day" => Icon::Weather,
        "wb_sunny" => Icon::WeatherSunny,
        "wb_cloudy" => Icon::WeatherCloudy,
        "rainy" => Icon::WeatherRain,
        "snowy" => Icon::WeatherSnow,
        "schedule" => Icon::Schedule,
        "content_paste" => Icon::Clipboard,
        "content_copy" => Icon::Copy,
        "close" => Icon::Close,
        "timer" => Icon::Timer,
        "memory" => Icon::System,
        "edit_note" => Icon::Notes,
        "calendar_today" => Icon::Calendar,
        "wallpaper" => Icon::Wallpaper,
        "power_settings_new" => Icon::Power,
        _ => Icon::Settings,
    }
}
