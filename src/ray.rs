use crate::vector::*;

/// A simulated ray of light.
#[derive(Clone)]
pub struct Ray {
    pub origin: Point3,
    pub direction: Vec3,

    pub t_min: f64,
    pub t_max: f64,
    pub time: f64,

    pub differentials: Option<RayDifferentials>,
}

#[derive(Debug, Clone, Copy)]
pub struct RayDifferentials {
    pub rx_origin: Point3,
    pub ry_origin: Point3,
    pub rx_direction: Vec3,
    pub ry_direction: Vec3,
}

impl Default for Ray {
    fn default() -> Self {
        Self {
            origin: Point3::new(0.0, 0.0, 0.0),
            direction: Vec3::ZERO,
            t_min: 0.0,
            t_max: f64::INFINITY,
            time: 0.0,

            differentials: None,
        }
    }
}

impl Ray {
    pub fn new_non_differential(
        origin: Point3,
        direction: Vec3,
        t_min: f64,
        t_max: f64,
        time: f64,
    ) -> Self {
        Self {
            origin,
            direction,
            t_min,
            t_max,
            time,
            ..Default::default()
        }
    }

    pub fn between(p0: Point3, p1: Point3) -> Self {
        Self::new_non_differential(p0, p0.direction(p1), 0.0001, 0.9999, 0.0)
    }

    /// Computes the location given a distance along the ray.
    pub fn at(self, t: f64) -> Point3 {
        self.origin + self.direction * t
    }

    pub fn scale_differentials(self, s: f64) -> Option<Ray> {
        let d = self.differentials?;
        Some(Ray {
            differentials: Some(RayDifferentials {
                rx_origin: self.origin + (d.rx_origin - self.origin) * s,
                ry_origin: self.origin + (d.ry_origin - self.origin) * s,
                rx_direction: self.direction + (d.rx_direction - self.direction) * s,
                ry_direction: self.direction + (d.ry_direction - self.direction) * s,
            }),
            ..self
        })
    }
}
