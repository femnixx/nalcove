//! Tab views for the expanded hub (state 2), ported from the QML tabs in
//! `NotchXHeader.qml` / `shell.qml` tab order. Tabs 1–5 are real; 6–14 are
//! placeholders rendered by the header.

pub mod calendar;
pub mod home;
pub mod media;
pub mod notes;
pub mod shelf;

pub use calendar::calendar_tab;
pub use home::home_tab;
pub use media::media_tab;
pub use notes::notes_tab;
pub use shelf::shelf_tab;
