use std::sync::Arc;

use rand::prelude::IteratorRandom;

use crate::{
    camera::SimpleCamera,
    color::Color3,
    interaction::Interaction,
    light::Light,
    material::{BXDF_ALL, BXDF_SPECULAR},
    ray::Ray,
    rng::RngGen,
    scene::Scene,
    vector::Point2,
};

pub trait Integrator {
    #[allow(unused_variables)]
    fn preprocess(&mut self, scene: &Scene, cam: &SimpleCamera) {}
    fn li(&self, ray: &mut Ray, scene: &Scene, depth: usize, rng: &RngGen) -> Color3;
}

pub fn power_heuristic(nf: usize, f_pdf: f64, ng: usize, g_pdf: f64) -> f64 {
    let f = nf as f64 * f_pdf;
    let g = ng as f64 * g_pdf;
    (f * f) / (f * f + g * g)
}

#[allow(clippy::borrowed_box)]
pub fn estimate_direct(
    inter: &Interaction,
    u_scattering: Point2,
    light: &Box<dyn Light + Send + Sync>,
    u_light: Point2,
    scene: &Scene,
) -> Color3 {
    let flags = BXDF_ALL & !BXDF_SPECULAR;
    let mut ld = Color3::BLACK;
    if let Some(mut li) = light.sample_li(Arc::new(inter.clone()), u_light)
        && li.pdf > 0.0
        && li.col != Color3::BLACK
    {
        let f = inter
            .bsdf
            .as_ref()
            .unwrap()
            .f(inter.wo.unwrap(), li.wi, flags)
            * li.wi.dot_normal(inter.shading.as_ref().unwrap().n).abs();
        if f != Color3::BLACK {
            if !li.vis.unoccluded(scene) {
                li.col = Color3::BLACK;
            } else {
                let weight = if light.pdf_li(inter, li.wi) == 0.0 {
                    1.0
                } else {
                    let scattering_pdf =
                        inter
                            .bsdf
                            .as_ref()
                            .unwrap()
                            .pdf(inter.wo.unwrap(), li.wi, flags);
                    power_heuristic(1, li.pdf, 1, scattering_pdf)
                };
                ld += f.component_mul(li.col) * weight / li.pdf;
            }
        }
    }
    if let Some((mut f, scattering_pdf, wi, sampled_type)) =
        inter
            .bsdf
            .as_ref()
            .unwrap()
            .sample_f(inter.wo.unwrap(), u_scattering, flags)
    {
        f *= wi.dot_normal(inter.shading.as_ref().unwrap().n).abs();
        let sampled_specular = sampled_type & BXDF_SPECULAR != 0;
        if f != Color3::BLACK && scattering_pdf > 0.0 {
            let mut weight = 1.0;
            if !sampled_specular {
                let li_pdf = light.pdf_li(inter, wi);
                if li_pdf == 0.0 {
                    return ld;
                }
                weight = power_heuristic(1, scattering_pdf, 1, li_pdf);
            }
            let ray = inter.spawn_ray(wi);
            let li = if scene.intersect_predicate(&ray) {
                Color3::BLACK
            } else {
                light.le(&ray)
            };
            if li != Color3::BLACK {
                ld += f.component_mul(li) * weight / scattering_pdf;
            }
        }
    }
    ld
}

pub fn uniform_sample_all_lights(
    inter: &Interaction,
    scene: &Scene,
    n_light_samples: Vec<usize>,
    rng: &RngGen,
) -> Color3 {
    let mut out_color = Color3::BLACK;
    for (j, light) in scene.lights.iter().enumerate() {
        let n_samples = n_light_samples[j];
        let u_light_array = rng.get_2d_array(n_samples);
        let u_scattering_array = rng.get_2d_array(n_samples);
        if u_light_array.is_empty() || u_scattering_array.is_empty() {
            let u_light = rng.uniform_sample_point2();
            let u_scattering = rng.uniform_sample_point2();
            out_color += estimate_direct(inter, u_scattering, light, u_light, scene);
        } else {
            let mut ld = Color3::BLACK;
            for k in 0..n_samples {
                ld += estimate_direct(inter, u_scattering_array[k], light, u_light_array[k], scene);
            }
            out_color += ld / n_samples as f64;
        }
    }
    out_color
}

pub fn uniform_sample_one_light(inter: &Interaction, scene: &Scene, rng: &RngGen) -> Color3 {
    if scene.lights.is_empty() {
        return Color3::BLACK;
    }
    let light = scene.lights.iter().choose(&mut rand::rng()).unwrap();
    let u_light = rng.uniform_sample_point2();
    let u_scattering = rng.uniform_sample_point2();
    scene.lights.len() as f64 * estimate_direct(inter, u_scattering, light, u_light, scene)
}

#[derive(PartialEq)]
pub enum LightStrategy {
    UniformSampleAll,
    UniformSampleOne,
}

pub struct DirectLightingIntegrator {
    strategy: LightStrategy,
    n_light_samples: Vec<usize>,
}

impl DirectLightingIntegrator {
    pub fn new(strategy: LightStrategy) -> Self {
        Self {
            strategy,
            n_light_samples: vec![],
        }
    }
}

impl Integrator for DirectLightingIntegrator {
    fn preprocess(&mut self, scene: &Scene, _cam: &SimpleCamera) {
        if self.strategy == LightStrategy::UniformSampleAll {
            for light in scene.lights.iter() {
                self.n_light_samples.push(light.num_samples());
            }
        }
    }

    fn li(&self, ray: &mut Ray, scene: &Scene, _depth: usize, rng: &RngGen) -> Color3 {
        let mut out_color = Color3::BLACK;
        if let Some(inter) = scene.intersect(ray) {
            if self.strategy == LightStrategy::UniformSampleAll {
                out_color +=
                    uniform_sample_all_lights(&inter, scene, self.n_light_samples.clone(), rng);
            } else {
                out_color += uniform_sample_one_light(&inter, scene, rng);
            }
        } else {
            return Color3::BLACK;
        }
        out_color
    }
}

pub struct PathIntegrator {
    max_depth: usize,
}

impl PathIntegrator {
    pub fn new(max_depth: usize) -> Self {
        Self { max_depth }
    }
}

impl Integrator for PathIntegrator {
    fn li(&self, original_ray: &mut Ray, scene: &Scene, _depth: usize, rng: &RngGen) -> Color3 {
        let mut out_color = Color3::BLACK;
        let mut ray = original_ray.to_owned();
        let mut beta = Color3::new(1.0, 1.0, 1.0);
        let mut specular_bounce = false;
        let mut bounces = 0;
        loop {
            let inter_opt = scene.intersect(&mut ray);
            if (bounces == 0 || specular_bounce) && inter_opt.is_none() {
                for light in scene.lights.iter() {
                    out_color += beta.component_mul(light.le(&ray));
                }
            }
            if inter_opt.is_none() || bounces >= self.max_depth {
                break;
            }

            let mut inter = inter_opt.unwrap().clone();

            inter.scatter(&mut ray, rng);
            if inter.bsdf.is_none() {
                ray = inter.spawn_ray(ray.direction);
                bounces -= 1;
                continue;
            }

            let bsdf = inter.bsdf.as_ref().unwrap();
            out_color += beta.component_mul(uniform_sample_one_light(&inter, scene, rng));
            let wo = -ray.direction;
            if let Some((f, pdf, wi, flags)) =
                bsdf.sample_f(wo, rng.uniform_sample_point2(), BXDF_ALL)
            {
                if f == Color3::BLACK || pdf == 0.0 {
                    break;
                }
                beta = beta.component_mul(
                    f * wi.dot_normal(inter.shading.as_ref().unwrap().n).abs() / pdf,
                );
                specular_bounce = flags & BXDF_SPECULAR != 0;
                ray = inter.spawn_ray(wi);
            } else {
                break;
            }

            // TODO: Subsurface scattering here!

            if bounces > 3 {
                let q = f64::max(0.05, 1.0 - beta.g); // todo: change to brightness
                if rng.sample_0_1() < q {
                    break;
                }
                beta /= 1.0 - q;
            }

            bounces += 1;
        }
        out_color
    }
}
