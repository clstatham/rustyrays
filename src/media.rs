use std::{f64::consts::PI, sync::Arc};

use crate::{color::Color3, ray::Ray, rng::RngGen, vector::*};

pub trait PhaseFunction {
    fn p(&self, wo: Vec3, wi: Vec3) -> f64;
    fn sample_p(&self, wo: Vec3, u: Point2) -> (Vec3, f64);
}

pub fn phase_hg(cos_theta: f64, g: f64) -> f64 {
    let denom = 1.0 + g * g + 2.0 * g * cos_theta;
    (1.0 / (4.0 * PI)) * (1.0 - g * g) / (denom * denom.sqrt())
}

pub struct HenyeyGreenstein {
    pub g: f64,
}

impl PhaseFunction for HenyeyGreenstein {
    fn p(&self, wo: Vec3, wi: Vec3) -> f64 {
        phase_hg(wo.dot(wi), self.g)
    }

    fn sample_p(&self, _wo: Vec3, _u: Point2) -> (Vec3, f64) {
        todo!()
    }
}

#[derive(Clone)]
pub struct MediumInterface {
    pub inside: Option<Arc<dyn Medium + Send + Sync>>,
    pub outside: Option<Arc<dyn Medium + Send + Sync>>,
}

impl MediumInterface {
    pub fn new_non_transition(medium: Option<Arc<dyn Medium + Send + Sync>>) -> Self {
        if let Some(med) = medium {
            Self {
                inside: Some(med.clone()),
                outside: Some(med.clone()),
            }
        } else {
            Self::new_empty()
        }
    }

    pub fn new_empty() -> Self {
        Self {
            inside: None,
            outside: None,
        }
    }
}

pub trait Medium {
    fn transmittance(&self, ray: &Ray, rng: &RngGen) -> Color3;
}
