use std::{f64::consts::PI, ops};

use derive_more::{Add, AddAssign, Neg, Sub, SubAssign};

#[derive(Default, Debug, Clone, Copy, PartialEq, Add, AddAssign, Sub, SubAssign, Neg)]
#[repr(C)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Add, AddAssign, Neg)]
#[repr(C)]
pub struct Point3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Neg)]
#[repr(C)]
pub struct Normal3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    pub const X: Self = Self {
        x: 1.0,
        ..Self::ZERO
    };
    pub const Y: Self = Self {
        y: 1.0,
        ..Self::ZERO
    };
    pub const Z: Self = Self {
        z: 1.0,
        ..Self::ZERO
    };

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn spherical_theta(self) -> f64 {
        self.z.clamp(-1.0, 1.0).acos()
    }

    pub fn spherical_phi(self) -> f64 {
        let p = self.y.atan2(self.x);
        match p {
            p if p < 0.0 => p + 2.0 * PI,
            p => p,
        }
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn dot_normal(self, other: Normal3) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn to_normal3(self) -> Normal3 {
        Normal3::new(self.x, self.y, self.z)
    }

    pub fn to_point3(self) -> Point3 {
        Point3::new(self.x, self.y, self.z)
    }

    pub const fn magnitude_squared(self) -> f64 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    pub fn magnitude(self) -> f64 {
        self.magnitude_squared().sqrt()
    }

    pub fn normalized_or_zero(self) -> Self {
        let mag = self.magnitude();
        if mag == 0.0 { Self::ZERO } else { self / mag }
    }

    pub fn normalize(&mut self) {
        *self = self.normalized_or_zero();
    }

    pub fn component_mul(self, other: Self) -> Self {
        Self::new(self.x * other.x, self.y * other.y, self.z * other.z)
    }

    pub const fn to_glm(self) -> nalgebra::Vector3<f64> {
        nalgebra::Vector3::new(self.x, self.y, self.z)
    }

    pub fn from_glm(v: nalgebra::Vector3<f64>) -> Self {
        Self::new(v.x, v.y, v.z)
    }
}

impl ops::Mul<f64> for Vec3 {
    type Output = Self;
    fn mul(self, rhs: f64) -> Self::Output {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}

impl ops::Div<f64> for Vec3 {
    type Output = Self;
    fn div(self, rhs: f64) -> Self::Output {
        Self::new(self.x / rhs, self.y / rhs, self.z / rhs)
    }
}

impl ops::MulAssign<f64> for Vec3 {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs
    }
}

impl ops::DivAssign<f64> for Vec3 {
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs
    }
}

impl ops::Mul<Vec3> for f64 {
    type Output = Vec3;
    fn mul(self, rhs: Vec3) -> Self::Output {
        Vec3::new(rhs.x * self, rhs.y * self, rhs.z * self)
    }
}

impl Normal3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    pub const X: Self = Self {
        x: 1.0,
        ..Self::ZERO
    };
    pub const Y: Self = Self {
        y: 1.0,
        ..Self::ZERO
    };
    pub const Z: Self = Self {
        z: 1.0,
        ..Self::ZERO
    };

    pub fn new(x: f64, y: f64, z: f64) -> Self {
        let vec = Vec3 { x, y, z }.normalized_or_zero();
        Self {
            x: vec.x,
            y: vec.y,
            z: vec.z,
        }
    }

    pub const fn to_vec3(self) -> Vec3 {
        Vec3::new(self.x, self.y, self.z)
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn dot_vec(self, other: Vec3) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn component_mul(self, other: Self) -> Self {
        Self::new(self.x * other.x, self.y * other.y, self.z * other.z)
    }

    pub const fn to_glm(self) -> nalgebra::Vector3<f64> {
        nalgebra::Vector3::new(self.x, self.y, self.z)
    }

    pub fn from_glm(v: nalgebra::Vector3<f64>) -> Self {
        Self::new(v.x, v.y, v.z)
    }
}

impl ops::Mul<f64> for Normal3 {
    type Output = Vec3;
    fn mul(self, rhs: f64) -> Self::Output {
        Vec3::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}

impl ops::Div<f64> for Normal3 {
    type Output = Vec3;
    fn div(self, rhs: f64) -> Self::Output {
        Vec3::new(self.x / rhs, self.y / rhs, self.z / rhs)
    }
}

impl Point3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    pub const X: Self = Self {
        x: 1.0,
        ..Self::ZERO
    };
    pub const Y: Self = Self {
        y: 1.0,
        ..Self::ZERO
    };
    pub const Z: Self = Self {
        z: 1.0,
        ..Self::ZERO
    };

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub const fn magnitude_squared(self) -> f64 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    pub fn magnitude(self) -> f64 {
        self.magnitude_squared().sqrt()
    }

    pub fn normalized_or_zero(self) -> Self {
        let mag = self.magnitude();
        if mag == 0.0 { Self::ZERO } else { self / mag }
    }

    pub fn normalize(&mut self) {
        *self = self.normalized_or_zero();
    }

    pub fn component_mul(self, other: Self) -> Self {
        Self::new(self.x * other.x, self.y * other.y, self.z * other.z)
    }

    pub const fn to_glm(self) -> nalgebra::Vector3<f64> {
        nalgebra::Vector3::new(self.x, self.y, self.z)
    }

    pub fn from_glm(v: nalgebra::Vector3<f64>) -> Self {
        Self::new(v.x, v.y, v.z)
    }

    pub fn distance(self, other: Point3) -> f64 {
        (self - other).magnitude()
    }

    pub const fn direction(self, other: Point3) -> Vec3 {
        Vec3::new(other.x - self.x, other.y - self.y, other.z - self.z)
    }

    pub const fn to_vec3(self) -> Vec3 {
        Vec3::new(self.x, self.y, self.z)
    }
}

impl ops::Add<Vec3> for Point3 {
    type Output = Point3;

    fn add(self, rhs: Vec3) -> Self::Output {
        Point3::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl ops::Sub<Vec3> for Point3 {
    type Output = Point3;

    fn sub(self, rhs: Vec3) -> Self::Output {
        Point3::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl ops::Sub<Point3> for Point3 {
    type Output = Vec3;

    fn sub(self, rhs: Point3) -> Self::Output {
        Vec3::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl ops::Mul<f64> for Point3 {
    type Output = Self;
    fn mul(self, rhs: f64) -> Self::Output {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}
impl ops::Div<f64> for Point3 {
    type Output = Self;
    fn div(self, rhs: f64) -> Self::Output {
        Self::new(self.x / rhs, self.y / rhs, self.z / rhs)
    }
}
impl ops::MulAssign<f64> for Point3 {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs
    }
}
impl ops::DivAssign<f64> for Point3 {
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs
    }
}
impl ops::Mul<Point3> for f64 {
    type Output = Point3;
    fn mul(self, rhs: Point3) -> Self::Output {
        Point3::new(rhs.x * self, rhs.y * self, rhs.z * self)
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Add, AddAssign, Sub, SubAssign, Neg)]
#[repr(C)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Add, AddAssign, Sub, SubAssign, Neg)]
#[repr(C)]
pub struct Point2 {
    pub x: f64,
    pub y: f64,
}

macro_rules! impl_vec2_like {
    ($($id:ident),*) => {
        $(
            impl $id {
                pub const ZERO: Self = Self {
                    x: 0.0,
                    y: 0.0,
                };
                pub const X: Self = Self {
                    x: 1.0,
                    ..Self::ZERO
                };
                pub const Y: Self = Self {
                    y: 1.0,
                    ..Self::ZERO
                };

                pub const fn new(x: f64, y: f64) -> Self {
                    Self { x, y }
                }

                pub const fn magnitude_squared(self) -> f64 {
                    self.x * self.x + self.y * self.y
                }

                pub fn magnitude(self) -> f64 {
                    self.magnitude_squared().sqrt()
                }

                pub fn normalized_or_zero(self) -> Self {
                    let mag = self.magnitude();
                    if mag == 0.0 { Self::ZERO } else { self / mag }
                }

                pub fn normalize(&mut self) {
                    *self = self.normalized_or_zero();
                }
            }

            impl ops::Mul<f64> for $id {
                type Output = Self;

                fn mul(self, rhs: f64) -> Self::Output {
                    Self::new(self.x * rhs, self.y * rhs)
                }
            }

            impl ops::Div<f64> for $id {
                type Output = Self;

                fn div(self, rhs: f64) -> Self::Output {
                    Self::new(self.x / rhs, self.y / rhs)
                }
            }

            impl ops::Mul<$id> for f64 {
                type Output = $id;

                fn mul(self, rhs: $id) -> Self::Output {
                    $id::new(rhs.x * self, rhs.y * self)
                }
            }

            impl ops::Div<$id> for f64 {
                type Output = $id;

                fn div(self, rhs: $id) -> Self::Output {
                    $id::new(rhs.x / self, rhs.y / self)
                }
            }
        )*
    };
}

impl_vec2_like!(Vec2, Point2);
