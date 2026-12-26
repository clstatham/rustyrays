use std::ops::Add;

extern crate nalgebra as na;
extern crate nalgebra_glm as glm;

use crate::vector::*;

/// An axis aligned bounding box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AABB3 {
    pub p_min: Point3,
    pub p_max: Point3,
}

impl AABB3 {
    pub fn new(p1: Point3, p2: Point3) -> Self {
        Self {
            p_min: {
                let x = p1.x.min(p2.x);
                let y = p1.y.min(p2.y);
                let z = p1.z.min(p2.z);
                Point3::new(x, y, z)
            },
            p_max: {
                let x = p1.x.max(p2.x);
                let y = p1.y.max(p2.y);
                let z = p1.z.max(p2.z);
                Point3::new(x, y, z)
            },
        }
    }

    /// Constructs a new AABB containing both the AABB and the given point.
    pub fn union(self, p: Point3) -> AABB3 {
        AABB3 {
            p_min: {
                let x = self.p_min.x.min(p.x);
                let y = self.p_min.y.min(p.y);
                let z = self.p_min.z.min(p.z);
                Point3::new(x, y, z)
            },
            p_max: {
                let x = self.p_max.x.max(p.x);
                let y = self.p_max.y.max(p.y);
                let z = self.p_max.z.max(p.z);
                Point3::new(x, y, z)
            },
        }
    }

    /// Constructs a new AABB containing both AABBs.
    pub fn combine(self, other: AABB3) -> AABB3 {
        AABB3 {
            p_min: {
                let x = self.p_min.x.min(other.p_min.x);
                let y = self.p_min.y.min(other.p_min.y);
                let z = self.p_min.z.min(other.p_min.z);
                Point3::new(x, y, z)
            },
            p_max: {
                let x = self.p_max.x.max(other.p_max.x);
                let y = self.p_max.y.max(other.p_max.y);
                let z = self.p_max.z.max(other.p_max.z);
                Point3::new(x, y, z)
            },
        }
    }

    /// Returns whether the given point is inside the AABB.
    pub fn inside(self, p: Point3) -> bool {
        p.x >= self.p_min.x
            && p.x <= self.p_max.x
            && p.y >= self.p_min.y
            && p.y <= self.p_max.y
            && p.z >= self.p_min.z
            && p.z <= self.p_max.z
    }

    /// Returns the centerpoint and radius of a sphere that would fully contain this AABB.
    pub fn bounding_sphere(self) -> (Point3, f64) {
        let center = (self.p_min.add(self.p_max)) / 2.0;
        let radius = if self.inside(center) {
            center.distance(self.p_max)
        } else {
            0.0
        };
        (center, radius)
    }
}

impl Default for AABB3 {
    /// Constructs an empty AABB3.
    fn default() -> Self {
        Self {
            p_min: {
                let x = f64::INFINITY;
                let y = f64::INFINITY;
                let z = f64::INFINITY;
                Point3::new(x, y, z)
            },
            p_max: {
                let x = -f64::INFINITY;
                let y = -f64::INFINITY;
                let z = -f64::INFINITY;
                Point3::new(x, y, z)
            },
        }
    }
}

impl From<Point3> for AABB3 {
    fn from(p: Point3) -> Self {
        Self { p_min: p, p_max: p }
    }
}
