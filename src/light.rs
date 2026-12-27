use std::{f64::consts::PI, sync::Arc};

use crate::{
    aabb::AABB3,
    color::Color3,
    distributions::Distribution2D,
    interaction::Interaction,
    ray::Ray,
    scene::Scene,
    transform::Transform,
    vector::{Point2, Point3, Vec3},
};

pub struct VisibilityTester {
    pub p0: Arc<Interaction>,
    pub p1: Arc<Interaction>,
}

impl VisibilityTester {
    pub fn unoccluded(&self, scene: &Scene) -> bool {
        !scene.intersect_predicate(&self.p0.spawn_ray_to(&self.p1))
    }

    /// TODO: implement for translucent materials
    pub fn transmittance(&self, _scene: &Scene) -> Color3 {
        Color3::BLACK
    }
}

pub struct LiResult {
    pub col: Color3,
    pub vis: VisibilityTester,
    pub wi: Vec3,
    pub pdf: f64,
}

pub trait Light {
    fn num_samples(&self) -> usize {
        1
    }
    fn light_to_world(&self) -> Transform;
    #[allow(unused_variables)]
    fn maybe_set_bounds(&mut self, world_bounds: &AABB3) {}
    fn sample_li(&self, inter: Arc<Interaction>, u: Point2) -> Option<LiResult>;
    #[allow(unused_variables)]
    fn pdf_li(&self, inter: &Interaction, w: Vec3) -> f64 {
        0.0
    }
    fn power(&self) -> Color3;
    fn brightness(&self) -> f64;
    #[allow(unused_variables)]
    fn le(&self, ray: &Ray) -> Color3 {
        Color3::BLACK
    }
}

pub struct PointLight {
    light_to_world: Transform,
    position: Point3,
    intensity: Color3,
    brightness: f64,
}

impl PointLight {
    pub fn new(light_to_world: Transform, intensity: Color3, brightness: f64) -> Self {
        Self {
            light_to_world,
            intensity,
            position: light_to_world.fpt(Point3::new(0.0, 0.0, 0.0)),
            brightness,
        }
    }
}

impl Light for PointLight {
    fn light_to_world(&self) -> Transform {
        self.light_to_world
    }

    fn sample_li(&self, inter: Arc<Interaction>, _u: Point2) -> Option<LiResult> {
        // let wi = (self.position - inter.p).normalized_or_zero();
        let wi = inter.p.direction(self.position).normalized_or_zero();
        let pdf = 1.0;
        let vis = VisibilityTester {
            p0: inter.clone(),
            p1: Arc::new(Interaction::new_general(self.position, inter.time)),
        };
        let col = self.intensity * self.brightness / (inter.p - self.position).magnitude_squared();
        Some(LiResult { col, vis, wi, pdf })
    }

    fn power(&self) -> Color3 {
        4.0 * PI * self.intensity
    }

    fn brightness(&self) -> f64 {
        self.brightness
    }
}

pub struct ConstantInfiniteLight {
    light_to_world: Transform,
    intensity: Color3,
    world_center: Option<Point3>,
    world_radius: Option<f64>,
    distr: Distribution2D,
    brightness: f64,
}

impl ConstantInfiniteLight {
    pub fn new(light_to_world: Transform, intensity: Color3, brightness: f64) -> Self {
        Self {
            light_to_world,
            intensity,
            world_center: None,
            world_radius: None,
            distr: Distribution2D::new(&[&[1.0]]),
            brightness,
        }
    }
}

impl Light for ConstantInfiniteLight {
    fn light_to_world(&self) -> Transform {
        self.light_to_world
    }

    fn le(&self, _ray: &Ray) -> Color3 {
        self.intensity * self.brightness
    }

    fn maybe_set_bounds(&mut self, world_bounds: &AABB3) {
        let sphere = world_bounds.bounding_sphere();
        self.world_center = Some(sphere.0);
        self.world_radius = Some(sphere.1);
    }

    fn power(&self) -> Color3 {
        if let Some(radius) = self.world_radius {
            let pir2 = PI * radius * radius;
            {
                let r = self.intensity.r * pir2 * self.brightness;
                let g = self.intensity.g * pir2 * self.brightness;
                let b = self.intensity.b * pir2 * self.brightness;
                Color3::new(r, g, b)
            }
        } else {
            panic!(
                "Uninitialized ConstantInfiniteLight is trying to be used! Did you call light.preprocess()?"
            )
        }
    }

    fn sample_li(&self, inter: Arc<Interaction>, uv: Point2) -> Option<LiResult> {
        if let Some(radius) = self.world_radius {
            if let Some((uv, map_pdf)) = self.distr.sample_continuous(&uv) {
                if map_pdf == 0.0 {
                    return None;
                }
                let theta = uv.y * PI;
                let phi = uv.x * 2.0 * PI;
                let cos_theta = theta.cos();
                let sin_theta = theta.sin();
                let cos_phi = phi.cos();
                let sin_phi = phi.sin();
                let wi = self.light_to_world.fvec({
                    let x = sin_theta * cos_phi;
                    let y = sin_theta * sin_phi;
                    Vec3::new(x, y, cos_theta)
                });

                let pdf = if sin_theta == 0.0 {
                    0.0
                } else {
                    map_pdf / (2.0 * PI * PI * sin_theta)
                };
                let vis = VisibilityTester {
                    p0: inter.clone(),
                    p1: Arc::new(Interaction::new_general(
                        inter.p + wi * (2.0 * radius),
                        inter.time,
                    )),
                };
                Some(LiResult {
                    col: self.intensity * self.brightness,
                    wi,
                    pdf,
                    vis,
                })
            } else {
                None
            }
        } else {
            panic!(
                "Uninitialized ConstantInfiniteLight is trying to be used! Did you call light.preprocess()?"
            )
        }
    }

    fn pdf_li(&self, _inter: &Interaction, w: Vec3) -> f64 {
        let wi = self.light_to_world.ivec(w);
        let theta = wi.spherical_theta();
        let phi = wi.spherical_phi();
        let sin_theta = theta.sin();
        if sin_theta == 0.0 {
            0.0
        } else {
            self.distr.pdf({
                let x = phi / (2.0 * PI);
                let y = theta / PI;
                Point2::new(x, y)
            }) / (2.0 * PI * PI * sin_theta)
        }
    }

    fn brightness(&self) -> f64 {
        self.brightness
    }
}
