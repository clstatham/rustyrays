use std::sync::Arc;

use crate::aabb::AABB3;
use crate::interaction::{Interaction, Shading, ShapeHit, SurfaceHit};
use crate::light::Light;
use crate::material::*;
use crate::ray::Ray;
use crate::rng::RngGen;
use crate::shape::*;
use crate::transform::Transform;
use crate::vector::Vec3;

#[derive(Clone)]
pub struct Primitive {
    pub shape: Arc<dyn Shape + Send + Sync>,
    pub material: Arc<dyn Material + Send + Sync>,
    // TODO: add material, light properties
    pub light: Option<Arc<dyn Light + Send + Sync>>,
}

impl Primitive {
    pub fn new(
        shape: Arc<dyn Shape + Send + Sync>,
        material: Arc<dyn Material + Send + Sync>,
        light: Option<Arc<dyn Light + Send + Sync>>,
    ) -> Self {
        Self {
            shape,
            material,
            light,
        }
    }

    pub fn scatter(&self, _inter: &mut Interaction, _rng: &RngGen) {}

    fn object_to_world(&self) -> Transform {
        self.shape.shape_data().object_to_world
    }

    pub fn to_world(&self, hit: &ShapeHit, ray: &Ray) -> Interaction {
        let t = self.object_to_world();
        let n = t.fnorm(hit.n);
        let dpdu = t.fvec(hit.dpdu);
        let dpdv = t.fvec(hit.dpdv);
        Interaction {
            p: t.fpt(hit.p),
            time: ray.time,
            wo: -ray.direction,
            n,
            uv: hit.uv,
            dpdu,
            dpdv,
            shading: Shading { n, dpdu, dpdv },
        }
    }

    pub fn finish_hit(&self, hit: &ShapeHit, ray: &Ray) -> SurfaceHit<'_> {
        let mut inter = self.to_world(hit, ray);
        let bsdf = self.material.calculate_bsdf(&mut inter);
        SurfaceHit {
            inter,
            bsdf,
            primitive: self,
        }
    }

    // Returns the hit in object space. Call finish_hit to move it to world space
    // and add the BSDF; Scene::intersect does this for the nearest hit.
    pub fn intersect(&self, ray: &mut Ray, test_alpha_texture: bool) -> Option<ShapeHit> {
        let mut transformed_ray = self.shape.shape_data().object_to_world.iray(ray);
        let inter = self
            .shape
            .intersect(&mut transformed_ray, test_alpha_texture)?;
        ray.t_max = transformed_ray.t_max;
        Some(inter)
    }

    pub fn intersect_predicate(&self, ray: &Ray, test_alpha_texture: bool) -> bool {
        let transformed_ray = self.shape.shape_data().object_to_world.iray(ray);
        self.shape
            .intersect_predicate(&transformed_ray, test_alpha_texture)
    }

    pub fn world_bound(&self) -> AABB3 {
        self.object_to_world().faabb(&self.shape.object_bound())
    }

    pub fn pdf_wi(&self, inter: &Interaction, wi: Vec3) -> f64 {
        let mut ray = inter.spawn_ray(wi);
        if let Some(hit) = self.intersect(&mut ray, false) {
            let light = self.to_world(&hit, &ray);
            (inter.p - light.p).magnitude_squared()
                / (light.n.dot_vec(-wi).abs() * self.shape.area())
        } else {
            0.0
        }
    }
}
