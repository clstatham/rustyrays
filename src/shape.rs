use crate::aabb::AABB3;
use crate::interaction::{Interaction, SurfacePoint};
use crate::media::MediumInterface;
use crate::ray::Ray;
use crate::transform::Transform;
use crate::vector::*;

#[derive(Clone)]
pub struct ShapeData {
    pub reverse_orientation: bool,
    pub transform_swaps_handedness: bool,
    pub object_to_world: Transform,
    pub medium_interface: MediumInterface,
}

pub trait Shape {
    fn shape_data(&self) -> &ShapeData;
    fn object_bound(&self) -> AABB3;
    fn intersect(&self, _r: &mut Ray, _test_alpha_texture: bool) -> Option<Interaction>;
    fn intersect_predicate(&self, r: &Ray, test_alpha_texture: bool) -> bool;
    fn area(&self) -> f64;
    fn pdf(&self, _ref: Interaction) -> f64 {
        1.0 / self.area()
    }
    fn pdf_wi(&self, inter: &Interaction, wi: Vec3) -> f64 {
        // let mut ray = inter.spawn_ray_to_point(wi);
        let mut ray = inter.spawn_ray(wi);
        if let Some(isect_light) = self.intersect(&mut ray, false) {
            (inter.p - isect_light.p).magnitude_squared()
                / (isect_light.n.dot_vec(-wi).abs() * self.area())
        } else {
            0.0
        }
    }
    fn sample_u(&self, u: Point2) -> SurfacePoint;
    fn sample_inter(&self, _inter: &Interaction, u: Point2) -> SurfacePoint {
        self.sample_u(u)
    }
}
