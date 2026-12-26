use std::ops::Add;

extern crate nalgebra as na;
extern crate nalgebra_glm as glm;
use crate::common::*;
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
            p_min: point3(p1.x.min(p2.x), p1.y.min(p2.y), p1.z.min(p2.z)),
            p_max: point3(p1.x.max(p2.x), p1.y.max(p2.y), p1.z.max(p2.z)),
        }
    }

    /// Constructs a new AABB containing both the AABB and the given point.
    pub fn union(self, p: Point3) -> AABB3 {
        AABB3 {
            p_min: point3(
                self.p_min.x.min(p.x),
                self.p_min.y.min(p.y),
                self.p_min.z.min(p.z),
            ),
            p_max: point3(
                self.p_max.x.max(p.x),
                self.p_max.y.max(p.y),
                self.p_max.z.max(p.z),
            ),
        }
    }

    /// Constructs a new AABB containing both AABBs.
    pub fn combine(self, other: AABB3) -> AABB3 {
        AABB3 {
            p_min: point3(
                self.p_min.x.min(other.p_min.x),
                self.p_min.y.min(other.p_min.y),
                self.p_min.z.min(other.p_min.z),
            ),
            p_max: point3(
                self.p_max.x.max(other.p_max.x),
                self.p_max.y.max(other.p_max.y),
                self.p_max.z.max(other.p_max.z),
            ),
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
    pub fn bounding_sphere(self) -> (Point3, F) {
        let center = (self.p_min.add(self.p_max)) / 2.0;
        let radius = if self.inside(center) {
            distance3d(&center, &self.p_max)
        } else {
            0.0
        };
        (center, radius)
    }
}

impl Default for AABB3 {
    /// Constructs an infinitely large AABB. Be careful!
    fn default() -> Self {
        Self {
            p_min: point3(-F::INFINITY, -F::INFINITY, -F::INFINITY),
            p_max: point3(F::INFINITY, F::INFINITY, F::INFINITY),
        }
    }
}

impl From<Point3> for AABB3 {
    fn from(p: Point3) -> Self {
        Self { p_min: p, p_max: p }
    }
}
