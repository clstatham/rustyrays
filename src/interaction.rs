extern crate nalgebra_glm as glm;

use std::sync::Arc;

use crate::material::{Bsdf, Bxdf};
use crate::primitive::Primitive;
use crate::ray::Ray;
use crate::rng::RngGen;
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

    pub primitive: Option<Arc<Primitive>>,
    pub bsdf: Option<Bsdf>,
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
            primitive: None,
            bsdf: None,
        }
    }

    pub fn create_bsdf(&mut self) {
        self.bsdf = Some(Bsdf::new(self));
    }

    pub fn add_bxdf(&mut self, bxdf: Arc<dyn Bxdf + Send + Sync>) {
        if let Some(ref mut bsdf) = self.bsdf {
            bsdf.add(bxdf);
        }
    }

    pub fn scatter(&mut self, ray: &mut Ray, rng: &RngGen) {
        ray.origin = self.p;
        if let Some(primitive) = self.primitive.clone() {
            primitive.scatter(self, rng);
        }
    }

    pub fn spawn_ray_to_point(&self, p: Point3) -> Ray {
        Ray::new_non_differential(self.p, self.p.direction(p), 0.0001, 0.9999, 0.0)
    }

    pub fn spawn_ray_to(&self, other: &Interaction) -> Ray {
        self.spawn_ray_to_point(other.p)
    }

    pub fn spawn_ray(&self, direction: Vec3) -> Ray {
        Ray::new_non_differential(self.p, direction, 0.0001, f64::INFINITY, self.time)
    }
}
