//! Surface router for optional satellite surfaces (OSD, control center,
//! launcher, wallpaper strip). Holds the enable flags shared by all outputs.
//! The notch window remains the anchor surface and is always created.

use crabshell::prelude::*;

#[derive(Clone, Copy)]
#[allow(dead_code)]
pub struct SurfaceFlags {
    pub osd: Signal<bool>,
    pub control_center: Signal<bool>,
    pub launcher: Signal<bool>,
    pub wallpaper_strip: Signal<bool>,
}
