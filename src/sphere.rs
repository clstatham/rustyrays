use std::f64::consts::PI;

use crate::aabb::AABB3;
use crate::common::*;
use crate::distributions::Distribution1D;
use crate::interaction::Interaction;
use crate::media::MediumInterface;
use crate::ray::Ray;
use crate::shape::*;
use crate::transform::Transform;
use crate::vector::*;

#[derive(Clone)]
pub struct Sphere {
    shape_data: ShapeData,
    radius: f64,
}

impl Sphere {
    pub fn new(
        reverse_orientation: bool,
        radius: f64,
        object_to_world: Transform,
        medium_interface: MediumInterface,
    ) -> Self {
        Self {
            shape_data: ShapeData {
                reverse_orientation,
                transform_swaps_handedness: false,
                object_to_world,
                medium_interface,
            },
            radius,
        }
    }
}

impl Shape for Sphere {
    fn shape_data(&self) -> &ShapeData {
        &self.shape_data
    }

    fn object_bound(&self) -> AABB3 {
        AABB3::new(
            {
                let x = -self.radius;
                let y = -self.radius;
                let z = -self.radius;
                Point3::new(x, y, z)
            },
            {
                let x = self.radius;
                let y = self.radius;
                let z = self.radius;
                Point3::new(x, y, z)
            },
        )
    }

    fn intersect(&self, ray: &mut Ray, _test_alpha_texture: bool) -> Option<Interaction> {
        let time = ray.time;
        let a = ray.direction.magnitude_squared();
        let b = 2.0 * ray.direction.dot(ray.origin.to_vec3());
        let c = ray.origin.magnitude_squared() - self.radius * self.radius;
        let (t0, t1) = match quadratic(a, b, c) {
            None => return None,
            Some((t0_, t1_)) => (t0_, t1_),
        };
        let mut t_shape_hit = t0;
        if t_shape_hit < ray.t_min || t_shape_hit > ray.t_max {
            t_shape_hit = t1;
            if t_shape_hit < ray.t_min || t_shape_hit > ray.t_max {
                return None;
            }
        }
        ray.t_max = t_shape_hit;
        let mut p = ray.origin + ray.direction * t_shape_hit;
        if p.x == 0.0 && p.y == 0.0 {
            p.x = 1e-5 * self.radius;
        }
        let theta = (p.z / self.radius).clamp(-1.0, 1.0).acos();

        let inv_z = 1.0 / (p.x * p.x + p.y * p.y).sqrt();
        let cos_phi = p.x * inv_z;
        let sin_phi = p.y * inv_z;
        let u = match p.y.atan2(p.x) / (2.0 * PI) {
            x if x < 0.0 => x + 1.0,
            x => x,
        };
        let v = theta / PI;
        let dpdu = {
            let x = -2.0 * PI * p.y;
            let y = 2.0 * PI * p.x;
            Vec3::new(x, y, 0.0)
        };
        let dpdv = ({
            let x = p.z * cos_phi;
            let y = p.z * sin_phi;
            let z = -self.radius * theta.sin();
            Vec3::new(x, y, z)
        }) * PI;

        Some(Interaction::new(
            p,
            -ray.direction,
            Point2::new(u, v),
            dpdu,
            dpdv,
            time,
            None,
            None,
        ))
    }

    fn area(&self) -> f64 {
        4.0 * self.radius * self.radius * PI
    }

    fn intersect_predicate(&self, ray: &Ray, _test_alpha_texture: bool) -> bool {
        let a = ray.direction.magnitude_squared();
        let b = 2.0 * ray.direction.dot(ray.origin.to_vec3());
        let c = ray.origin.magnitude_squared() - self.radius * self.radius;
        let (t0, t1) = match quadratic(a, b, c) {
            None => return false,
            Some((t0_, t1_)) => (t0_, t1_),
        };
        let mut t_shape_hit = t0;
        if t_shape_hit < ray.t_min || t_shape_hit > ray.t_max {
            t_shape_hit = t1;
            if t_shape_hit < ray.t_min || t_shape_hit > ray.t_max {
                return false;
            }
        }
        true
    }

    fn sample_u(&self, u: Point2) -> Interaction {
        let mut p_obj = (self.radius * Distribution1D::uniform_sample_sphere(u)).to_point3();
        let mut n = self
            .shape_data
            .object_to_world
            .fnorm({
                let x = p_obj.x;
                let y = p_obj.y;
                let z = p_obj.z;
                Normal3::new(x, y, z)
            })
            .normalized_or_zero();
        if self.shape_data.reverse_orientation {
            n *= -1.0;
        }
        p_obj *= self.radius / p_obj.magnitude();
        p_obj = self.shape_data.object_to_world.fpt(p_obj);
        let mut out = Interaction::new_general(p_obj, 0.0);
        out.n = Some(n);
        out
    }
}
