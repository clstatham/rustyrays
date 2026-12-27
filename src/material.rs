use std::f64::consts::PI;
use std::sync::Arc;

use crate::color::Color3;
use crate::distributions::Distribution1D;
use crate::interaction::Interaction;
use crate::ray::Ray;
use crate::texture::{ColorTexture, ScalarTexture};
use crate::vector::*;

pub const BXDF_REFLECTION: u8 = 0b00000001;
pub const BXDF_TRANSMISSION: u8 = 0b00000010;
pub const BXDF_DIFFUSE: u8 = 0b00000100;
pub const BXDF_GLOSSY: u8 = 0b00001000;
pub const BXDF_SPECULAR: u8 = 0b00010000;
pub const BXDF_ALL: u8 =
    BXDF_DIFFUSE | BXDF_GLOSSY | BXDF_REFLECTION | BXDF_SPECULAR | BXDF_TRANSMISSION;
pub type BXDFType = u8;

fn same_hemisphere(w: Vec3, wp: Vec3) -> bool {
    w.z * wp.z > 0.0
}
fn abs_cos_theta(w: Vec3) -> f64 {
    w.z.abs()
}
pub trait Bxdf {
    fn bxdf_type(&self) -> BXDFType;
    fn scale(&self) -> f64 {
        1.0
    }
    fn f(&self, wo: Vec3, wi: Vec3) -> Option<Color3>;
    fn pdf(&self, wo: Vec3, wi: Vec3) -> f64 {
        if same_hemisphere(wo, wi) {
            abs_cos_theta(wi) / PI
        } else {
            0.0
        }
    }
    fn sample_f(&self, wo: Vec3, u: Point2) -> Option<(Color3, f64, Vec3, BXDFType)> {
        let mut wi = Distribution1D::cosine_sample_hemisphere(u);
        if wo.z < 0.0 {
            wi.z *= -1.0
        }
        let pdf = self.pdf(wo, wi);
        self.f(wo, wi).map(|col| (col, pdf, wi, self.bxdf_type()))
    }
    fn rho(&self, n_samples: usize, wo: Vec3, samples: &[Point2]) -> Option<Color3>;
    fn rho_2samples(
        &self,
        n_samples: usize,
        samples1: &[Point2],
        samples2: &[Point2],
    ) -> Option<Color3>;
}

pub struct LambertianReflection {
    r: Color3,
}

impl LambertianReflection {
    pub fn new(r: Color3) -> Self {
        Self { r }
    }
}

impl Bxdf for LambertianReflection {
    fn bxdf_type(&self) -> BXDFType {
        BXDF_DIFFUSE | BXDF_REFLECTION
    }
    fn rho_2samples(
        &self,
        _n_samples: usize,
        _samples1: &[Point2],
        _samples2: &[Point2],
    ) -> Option<Color3> {
        Some(self.r)
    }
    fn rho(&self, _n_samples: usize, _wo: Vec3, _samples: &[Point2]) -> Option<Color3> {
        Some(self.r)
    }
    fn f(&self, _wo: Vec3, _wi: Vec3) -> Option<Color3> {
        Some(self.r / PI)
    }
}
#[derive(Clone)]
pub struct Bsdf {
    pub bxdfs: Vec<Arc<dyn Bxdf + Send + Sync>>,
    ss: Normal3,
    ns: Normal3,
    ng: Normal3,
    ts: Vec3,
}

impl Bsdf {
    pub fn new(inter: &Interaction) -> Self {
        Self {
            // TODO: remove all these unwraps
            bxdfs: vec![],
            ns: inter.shading.as_ref().unwrap().n,
            ng: inter.n.unwrap(),
            ss: inter.shading.as_ref().unwrap().dpdu.to_normal3(),
            ts: inter
                .shading
                .as_ref()
                .unwrap()
                .n
                .to_vec3()
                .cross(inter.shading.as_ref().unwrap().dpdu.normalized_or_zero()),
        }
    }

    pub fn add(&mut self, bxdf: Arc<dyn Bxdf + Send + Sync>) {
        self.bxdfs.push(bxdf);
    }

    pub fn pdf(&self, wo_world: Vec3, wi_world: Vec3, flags: BXDFType) -> f64 {
        let wo = self.world_to_local(wo_world);
        let wi = self.world_to_local(wi_world);
        let mut sum = 0.0;
        let mut n = 0;
        for bxdf in self.bxdfs.iter() {
            if bxdf.bxdf_type() & flags == bxdf.bxdf_type() {
                sum += bxdf.pdf(wo, wi);
                n += 1;
            }
        }
        if n == 0 { 0.0 } else { sum / n as f64 }
    }

    pub fn f(&self, wo_world: Vec3, wi_world: Vec3, flags: BXDFType) -> Color3 {
        let wo = self.world_to_local(wo_world);
        let wi = self.world_to_local(wi_world);
        let reflect = wi_world.dot_normal(self.ng) * wo_world.dot_normal(self.ng) > 0.0;
        let mut f = Color3::BLACK;
        for bxdf in self.bxdfs.iter() {
            if bxdf.bxdf_type() & flags == bxdf.bxdf_type()
                && ((reflect && (bxdf.bxdf_type() & BXDF_REFLECTION != 0))
                    || (!reflect && (bxdf.bxdf_type() & BXDF_TRANSMISSION != 0)))
                && let Some(f_col) = bxdf.f(wo, wi)
            {
                f += f_col;
            }
        }
        f
    }
    pub fn sample_f(
        &self,
        wo_world: Vec3,
        u: Point2,
        flags: BXDFType,
    ) -> Option<(Color3, f64, Vec3, BXDFType)> {
        let wo = self.world_to_local(wo_world);
        let matches = |b: &&Arc<dyn Bxdf + Send + Sync>| b.bxdf_type() & flags == b.bxdf_type();
        let n = self.bxdfs.iter().filter(matches).count();
        if n == 0 {
            return None;
        }
        let comp = ((u.x * n as f64) as usize).min(n - 1);
        let bxdf = self.bxdfs.iter().filter(matches).nth(comp)?;
        // reuse the rest of u.x, since part of it chose the Bxdf
        let u = Point2::new(u.x * n as f64 - comp as f64, u.y);
        let (mut f, mut pdf, wi, typ) = bxdf.sample_f(wo, u)?;
        if pdf == 0.0 || wi.z == 0.0 {
            return None;
        }
        let wi = self.local_to_world(&wi);
        if typ & BXDF_SPECULAR != 0 {
            pdf /= n as f64;
        } else {
            f = self.f(wo_world, wi, flags);
            pdf = self.pdf(wo_world, wi, flags);
        }
        Some((f, pdf, wi, typ))
    }

    pub fn world_to_local(&self, v: Vec3) -> Vec3 {
        {
            let x = self.ss.dot_vec(v);
            let y = self.ts.dot(v);
            let z = self.ns.dot_vec(v);
            Vec3::new(x, y, z)
        }
    }
    pub fn local_to_world(&self, v: &Vec3) -> Vec3 {
        {
            let x = self.ss.x * v.x + self.ts.x * v.y + self.ns.x * v.z;
            let y = self.ss.y * v.x + self.ts.y * v.y + self.ns.y * v.z;
            let z = self.ss.z * v.x + self.ts.z * v.y + self.ns.z * v.z;
            Vec3::new(x, y, z)
        }
    }
}

pub trait Material {
    fn calculate_bsdf(&self, inter: &mut Interaction);
    fn scattering_pdf(&self, _ray: &Ray, _inter: &Interaction) -> f64;
}

#[derive(Clone)]
pub struct Matte {
    pub kd: Arc<dyn ColorTexture + Send + Sync>,
    pub sigma: Option<Arc<dyn ScalarTexture + Send + Sync>>,
    pub bump_map: Option<Arc<dyn ScalarTexture + Send + Sync>>,
}

impl Material for Matte {
    fn calculate_bsdf(&self, inter: &mut Interaction) {
        let r = self.kd.eval(inter);
        if r != Color3::BLACK
            && let Some(sigma) = &self.sigma
        {
            let sig = sigma.eval(inter).clamp(0.0, 90.0);
            if sig == 0.0 {
                inter.add_bxdf(Arc::new(LambertianReflection::new(r)));
            }
        }
    }

    fn scattering_pdf(&self, ray: &Ray, inter: &Interaction) -> f64 {
        if let Some(n) = inter.n {
            match n.dot_vec(ray.direction) {
                cos_theta if cos_theta > 0.0 => Distribution1D::cosine_hemisphere_pdf(cos_theta),
                _ => 0.0,
            }
        } else {
            0.0
        }
    }
}
