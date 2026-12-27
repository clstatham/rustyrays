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
    pub fn new(p: Point3, wo: Vec3, uv: Point2, dpdu: Vec3, dpdv: Vec3, time: f64) -> Self {
        let n = dpdu.cross(dpdv).to_normal3();
        Self {
            p,
            time,
            wo,
            n,
            uv,
            dpdu,
            dpdv,
            shading: Shading { n, dpdu, dpdv },
        }
    }

    pub fn spawn_ray(&self, direction: Vec3) -> Ray {
        Ray::new_non_differential(self.p, direction, 0.0001, f64::INFINITY, self.time)
    }
}

pub struct SurfaceHit<'a> {
    pub inter: Interaction,
    pub bsdf: Bsdf,
    pub primitive: &'a Primitive,
}
