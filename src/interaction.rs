extern crate nalgebra_glm as glm;

use crate::material::Bsdf;
use crate::primitive::Primitive;
use crate::ray::Ray;
use crate::vector::*;

#[derive(Debug, Default, Clone)]
pub struct Shading {
    pub n: Normal3,
    pub dpdu: Vec3,
    pub dpdv: Vec3,
}

#[derive(Debug, Clone)]
pub struct SurfacePoint {
    pub p: Point3,
    pub n: Normal3,
}

#[derive(Debug, Clone)]
pub struct ShapeHit {
    pub p: Point3,
    pub n: Normal3,
    pub uv: Point2,
    pub dpdu: Vec3,
    pub dpdv: Vec3,
}

impl ShapeHit {
    pub fn new(p: Point3, uv: Point2, dpdu: Vec3, dpdv: Vec3) -> Self {
        Self {
            p,
            n: dpdu.cross(dpdv).to_normal3(),
            uv,
            dpdu,
            dpdv,
        }
    }
}

#[derive(Clone)]
pub struct Interaction {
    pub p: Point3,
    pub time: f64,
    pub wo: Vec3,
    pub n: Normal3,
    pub uv: Point2,
    pub dpdu: Vec3,
    pub dpdv: Vec3,
    pub shading: Shading,
}

impl Interaction {
    pub fn spawn_ray(&self, direction: Vec3) -> Ray {
        Ray::new_non_differential(self.p, direction, 0.0001, f64::INFINITY, self.time)
    }
}

pub struct SurfaceHit<'a> {
    pub inter: Interaction,
    pub bsdf: Bsdf,
    pub primitive: &'a Primitive,
}
