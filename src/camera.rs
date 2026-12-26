use crate::ray::Ray;
use crate::transform::Transform;
use crate::vector::*;
use crate::{ASPECT_RATIO, HEIGHT, WIDTH, common::*};

pub struct SimpleCamera {
    pub fov: f64,
    lookat: Transform,
}

impl SimpleCamera {
    pub fn new(origin: Point3, lookat: Point3, fov: f64) -> Self {
        Self {
            fov,
            lookat: Transform::new_lookat(origin, lookat, Vec3::new(0.0, 1.0, 0.0)),
        }
    }

    pub fn get_ray(&self, xy: Point2) -> Ray {
        let angle = deg2rad(self.fov / 2.0).tan();
        let xx = (2.0 * ((xy.x + 0.5) * (1.0 / WIDTH as f64)) - 1.0) * angle * ASPECT_RATIO;
        let yy = (1.0 - 2.0 * ((xy.y + 0.5) * (1.0 / HEIGHT as f64))) * angle;
        let direction = {
            let z = -1.0;
            Vec3::new(xx, yy, z)
        }
        .normalized_or_zero();
        let ray = Ray::new_non_differential(
            Point3::new(0.0, 0.0, 0.0),
            direction,
            0.0001,
            f64::INFINITY,
            0.0,
        );
        self.lookat.iray(&ray)
    }
}
