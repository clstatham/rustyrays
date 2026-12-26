use rand_distr::{Distribution, Uniform};

use crate::vector::*;

pub struct RngGen {
    uniform: Uniform<f64>,
}

impl RngGen {
    pub fn new() -> Self {
        Self {
            uniform: Uniform::new(0.0, 1.0).unwrap(),
        }
    }

    pub fn sample_0_1(&self) -> f64 {
        self.uniform.sample(&mut rand::rng())
    }
    pub fn sample_neg1_1(&self) -> f64 {
        self.uniform.sample(&mut rand::rng()) * 2.0 - 1.0
    }
    pub fn uniform_sample_point2(&self) -> Point2 {
        {
            let x = self.sample_0_1();
            let y = self.sample_0_1();
            Point2::new(x, y)
        }
    }

    pub fn get_2d_array(&self, n: usize) -> Vec<Point2> {
        let mut out = vec![];
        for _ in 0..n {
            out.push(self.uniform_sample_point2())
        }
        out
    }
}

impl Default for RngGen {
    fn default() -> Self {
        Self::new()
    }
}
