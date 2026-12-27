use crate::{
    aabb::AABB3, interaction::SurfaceHit, light::Light, primitive::Primitive, ray::Ray,
    shape::Shape,
};

pub struct Scene {
    pub objs: Vec<Primitive>,
    pub lights: Vec<Box<dyn Light + Send + Sync>>,
}

impl Scene {
    pub fn add(&mut self, obj: Primitive) {
        self.objs.push(obj);
    }

    pub fn preprocess(&mut self) {
        let bounds = self.world_bounds();
        for light in self.lights.iter_mut() {
            // light.preprocess(Box::new(&mut self));
            light.maybe_set_bounds(&bounds);
        }
    }

    pub fn intersect(&self, ray: &mut Ray) -> Option<SurfaceHit<'_>> {
        let mut result = None;
        for node in self.objs.iter() {
            if let Some(hit) = node.intersect(ray, false) {
                result = Some((node, hit));
            }
        }
        result.map(|(node, hit)| node.finish_hit(hit))
    }

    pub fn intersect_predicate(&self, ray: &Ray) -> bool {
        for node in self.objs.iter() {
            if node.intersect_predicate(ray, false) {
                return true;
            }
        }
        false
    }

    pub fn world_bounds(&self) -> AABB3 {
        let mut bounds = AABB3::default();
        for node in self.objs.iter() {
            bounds = bounds.combine(node.object_bound());
        }
        bounds
    }
}
