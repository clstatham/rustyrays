use crate::common::{F, PI};

extern crate nalgebra as na;
extern crate nalgebra_glm as glm;
pub type Vec3 = na::Vector3<F>;
pub type Point3 = na::Vector3<F>;
pub type Normal3 = na::Vector3<F>;
pub type Vec2 = na::Vector2<F>;
pub type Point2 = na::Vector2<F>;
pub type NAPoint3 = na::Point3<F>;
pub type NAPoint2 = na::Point2<F>;

pub const fn vec3(x: F, y: F, z: F) -> Vec3 {
    Vec3::new(x, y, z)
}
pub const fn point3(x: F, y: F, z: F) -> Point3 {
    Point3::new(x, y, z)
}
pub const fn normal3(x: F, y: F, z: F) -> Normal3 {
    Normal3::new(x, y, z)
}
pub const fn point2(x: F, y: F) -> Point2 {
    Point2::new(x, y)
}
pub const fn vec2(x: F, y: F) -> Vec2 {
    Vec2::new(x, y)
}

pub fn distance3d(a: &Point3, b: &Point3) -> F {
    (a - b).magnitude()
}

pub fn distance_squared3d(a: &Point3, b: &Point3) -> F {
    (a - b).magnitude_squared()
}

pub fn spherical_theta(v: &Vec3) -> F {
    F::acos(F::clamp(v.z, -1.0, 1.0))
}

pub fn spherical_phi(v: &Vec3) -> F {
    let p_ = F::atan2(v.y, v.x);
    match p_ {
        p if p < 0.0 => p + 2.0 * PI,
        p => p,
    }
}
