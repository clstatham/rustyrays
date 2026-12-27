use std::ops;

use derive_more::{Add, AddAssign, Sub, SubAssign};

#[derive(Debug, Default, Clone, Copy, PartialEq, Add, AddAssign, Sub, SubAssign)]
#[repr(C)]
pub struct Color3 {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

impl Color3 {
    pub const BLACK: Self = Self::new(0.0, 0.0, 0.0);

    pub const fn new(r: f64, g: f64, b: f64) -> Self {
        Self { r, g, b }
    }

    pub fn to_pixel(self, gamma: f64) -> [u8; 4] {
        [
            (self.r.powf(gamma).clamp(0.0, 0.9999) * 255.0) as u8,
            (self.g.powf(gamma).clamp(0.0, 0.9999) * 255.0) as u8,
            (self.b.powf(gamma).clamp(0.0, 0.9999) * 255.0) as u8,
            255,
        ]
    }

    pub fn component_mul(self, rhs: Color3) -> Self {
        Self::new(self.r * rhs.r, self.g * rhs.g, self.b * rhs.b)
    }
}

impl ops::Mul<f64> for Color3 {
    type Output = Color3;

    fn mul(self, rhs: f64) -> Self::Output {
        Self::new(self.r * rhs, self.g * rhs, self.b * rhs)
    }
}

impl ops::Mul<Color3> for f64 {
    type Output = Color3;

    fn mul(self, rhs: Color3) -> Self::Output {
        Color3::new(self * rhs.r, self * rhs.g, self * rhs.b)
    }
}

impl ops::MulAssign<f64> for Color3 {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs;
    }
}

impl ops::Div<f64> for Color3 {
    type Output = Color3;

    fn div(self, rhs: f64) -> Self::Output {
        Self::new(self.r / rhs, self.g / rhs, self.b / rhs)
    }
}

impl ops::DivAssign<f64> for Color3 {
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs;
    }
}
