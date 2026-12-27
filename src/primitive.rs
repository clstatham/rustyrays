use std::sync::Arc;

use crate::aabb::AABB3;
use crate::interaction::{Interaction, SurfaceHit, SurfacePoint};
use crate::light::Light;
use crate::material::*;
use crate::ray::Ray;
use crate::rng::RngGen;
use crate::shape::*;
use crate::vector::Point2;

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

    pub fn finish_hit(&self, inter: Interaction) -> SurfaceHit<'_> {
        let mut inter = self
            .shape
            .shape_data()
            .object_to_world
            .forward_surface_interaction_transform(inter);
        let bsdf = self.material.calculate_bsdf(&mut inter);
        SurfaceHit {
            inter,
            bsdf,
            primitive: self,
        }
    }
}
impl Shape for Primitive {
    // Returns the hit in object space. Call finish_hit to move it to world space
    // and add the BSDF; Scene::intersect does this for the nearest hit.
    fn intersect(&self, ray: &mut Ray, test_alpha_texture: bool) -> Option<Interaction> {
        let mut transformed_ray = self.shape.shape_data().object_to_world.iray(ray);
        let inter = self
            .shape
            .intersect(&mut transformed_ray, test_alpha_texture)?;
        ray.t_max = transformed_ray.t_max;
        Some(inter)
    }

    fn intersect_predicate(&self, ray: &Ray, test_alpha_texture: bool) -> bool {
        let transformed_ray = self.shape.shape_data().object_to_world.iray(ray);
        self.shape
            .intersect_predicate(&transformed_ray, test_alpha_texture)
    }

    fn shape_data(&self) -> &ShapeData {
        self.shape.shape_data()
    }

    fn object_bound(&self) -> AABB3 {
        self.shape
            .shape_data()
            .object_to_world
            .faabb(&self.shape.object_bound())
    }

    fn area(&self) -> f64 {
        self.shape.area()
    }

    fn sample_u(&self, u: Point2) -> SurfacePoint {
        self.shape.sample_u(u)
    }

    fn sample_inter(&self, inter: &Interaction, u: Point2) -> SurfacePoint {
        self.shape.sample_inter(inter, u)
    }
}
