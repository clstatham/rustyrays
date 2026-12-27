use crate::aabb::AABB3;
use crate::interaction::{Interaction, ShapeHit, SurfacePoint};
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
    fn intersect(&self, _r: &mut Ray, _test_alpha_texture: bool) -> Option<ShapeHit>;
    fn intersect_predicate(&self, r: &Ray, test_alpha_texture: bool) -> bool;
    fn area(&self) -> f64;
    fn pdf(&self, _ref: Interaction) -> f64 {
        1.0 / self.area()
    }
    fn sample_u(&self, u: Point2) -> SurfacePoint;
    fn sample_inter(&self, _inter: &Interaction, u: Point2) -> SurfacePoint {
        self.sample_u(u)
    }
}
