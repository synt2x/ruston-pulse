use eframe::egui::Color32;

pub const BG_TOP: Color32 = Color32::from_rgb(0x1c, 0x1a, 0x29);
pub const BG_BOTTOM: Color32 = Color32::from_rgb(0x14, 0x13, 0x1e);
pub const SURFACE: Color32 = Color32::from_rgb(0x25, 0x23, 0x35);
pub const SURFACE_HOVER: Color32 = Color32::from_rgb(0x2f, 0x2c, 0x42);
pub const STROKE: Color32 = Color32::from_rgb(0x3a, 0x37, 0x52);

pub const TEXT: Color32 = Color32::from_rgb(0xf2, 0xec, 0xff);
pub const MUTED: Color32 = Color32::from_rgb(0xa9, 0xa3, 0xbc);
pub const DIM: Color32 = Color32::from_rgb(0x6f, 0x69, 0x84);

pub const CORAL: Color32 = Color32::from_rgb(0xff, 0xa4, 0x76);
pub const CORAL_SOFT: Color32 = Color32::from_rgb(0xff, 0x8a, 0x5b);
pub const CYAN: Color32 = Color32::from_rgb(0x72, 0xd9, 0xff);
pub const LILAC: Color32 = Color32::from_rgb(0xd7, 0xa1, 0xff);

pub const RING_TRACK: Color32 = Color32::from_rgb(0x35, 0x32, 0x48);
pub const GLOW: Color32 = Color32::from_rgb(0xff, 0xa4, 0x76);

pub fn with_alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp =
        |x: u8, y: u8| -> u8 { (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}
