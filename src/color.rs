use crate::vector::*;

pub type Color3 = Vec3;

pub const fn color3(r: f64, g: f64, b: f64) -> Color3 {
    Vec3::new(r, g, b)
}
pub fn black() -> Color3 {
    color3(0.0, 0.0, 0.0)
}

pub fn color_to_pixel(col: Color3, gamma: f64) -> [u8; 4] {
    [
        (col.x.powf(gamma).clamp(0.0, 0.9999) * 255.0) as u8,
        (col.y.powf(gamma).clamp(0.0, 0.9999) * 255.0) as u8,
        (col.z.powf(gamma).clamp(0.0, 0.9999) * 255.0) as u8,
        255,
    ]
}
