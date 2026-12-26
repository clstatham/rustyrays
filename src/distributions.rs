use std::f64::consts::PI;

use crate::vector::{Point2, Vec3};

pub struct Distribution1D {
    pub func: Vec<f64>,
    pub cdf: Vec<f64>,
    pub func_int: f64,
}

impl Distribution1D {
    pub fn new(f: &[f64], n: usize) -> Self {
        let func = Vec::<f64>::from(f);
        let mut cdf = vec![0.0];
        for i in 1..n + 1 {
            cdf.push(cdf[cdf.len() - 1] + func[i - 1] / n as f64);
        }
        let func_int = cdf[n];
        if func_int == 0.0 {
            for i in 1..n + 1 {
                cdf[i] = i as f64 / n as f64;
            }
        } else {
            for i in 1..n + 1 {
                cdf[i] /= func_int;
            }
        }
        Self {
            func,
            cdf,
            func_int,
        }
    }
    pub fn count(&self) -> usize {
        self.func.len()
    }

    pub fn sample_continuous(&self, u: f64) -> Option<(f64, f64, usize)> {
        if let Some((offset, _)) = self.cdf.iter().enumerate().find(|(_, x)| **x <= u) {
            let mut du = u - self.cdf[offset];
            if self.cdf[offset + 1] - self.cdf[offset] > 0.0 {
                du /= self.cdf[offset + 1] - self.cdf[offset];
            }
            let pdf = self.func[offset] / self.func_int;
            Some(((offset as f64 + du) / self.count() as f64, pdf, offset))
        } else {
            None
        }
    }

    pub fn uniform_sample_hemisphere(u: Point2) -> Vec3 {
        let z = u.x;
        let r = f64::max(0.0, 1.0 - z * z).sqrt();
        let phi = 2.0 * PI * u.y;
        {
            let x = r * phi.cos();
            let y = r * phi.sin();
            Vec3::new(x, y, z)
        }
    }
    pub fn uniform_hemisphere_pdf() -> f64 {
        1.0 / (2.0 * PI)
    }

    pub fn uniform_sample_sphere(u: Point2) -> Vec3 {
        let z = 1.0 - 2.0 * u.x;
        let r = f64::max(0.0, 1.0 - z * z).sqrt();
        let phi = 2.0 * PI * u.y;
        {
            let x = r * phi.cos();
            let y = r * phi.sin();
            Vec3::new(x, y, z)
        }
    }
    pub fn uniform_sphere_pdf() -> f64 {
        1.0 / (4.0 * PI)
    }

    pub fn uniform_sample_disk(u: Point2) -> Point2 {
        let r = u.x.sqrt();
        let theta = 2.0 * PI * u.y;
        {
            let x = r * theta.cos();
            let y = r * theta.sin();
            Point2::new(x, y)
        }
    }

    pub fn uniform_sample_triangle(u: Point2) -> Point2 {
        let su0 = u.x.sqrt();
        {
            let x = 1.0 - su0;
            let y = u.y * su0;
            Point2::new(x, y)
        }
    }

    pub fn concentric_sample_disk(u: Point2) -> Point2 {
        let u_offset = 2.0 * u - Point2::new(1.0, 1.0);
        if u_offset.x == 0.0 && u_offset.y == 0.0 {
            return Point2::new(0.0, 0.0);
        }
        let (theta, r) = match u_offset.x.abs() > u_offset.y.abs() {
            true => ((PI / 4.0) * (u_offset.y / u_offset.x), u_offset.x),
            false => (
                PI / 2.0 - (PI / 4.0) * (u_offset.x / u_offset.y),
                u_offset.y,
            ),
        };
        r * {
            let x = theta.cos();
            let y = theta.sin();
            Point2::new(x, y)
        }
    }

    pub fn cosine_sample_hemisphere(u: Point2) -> Vec3 {
        let d = Distribution1D::concentric_sample_disk(u);
        let z = f64::max(0.0, 1.0 - d.x * d.x - d.y * d.y).sqrt();
        {
            let x = d.x;
            let y = d.y;
            Vec3::new(x, y, z)
        }
    }
    pub fn cosine_hemisphere_pdf(cos_theta: f64) -> f64 {
        cos_theta / PI
    }
}

pub struct Distribution2D {
    p_conditional_v: Vec<Distribution1D>,
    p_marginal: Distribution1D,
}

impl Distribution2D {
    pub fn new(func: &[&[f64]]) -> Self {
        let mut p_conditional_v = vec![];
        for v in 0..func[0].len() {
            p_conditional_v.push(Distribution1D::new(func[..][v], func.len()));
        }
        let mut marginal_func = vec![];
        for cond in p_conditional_v.iter() {
            marginal_func.push(cond.func_int);
        }
        let p_marginal = Distribution1D::new(marginal_func.as_slice(), marginal_func.len());
        Self {
            p_conditional_v,
            p_marginal,
        }
    }

    pub fn sample_continuous(&self, u: &Point2) -> Option<(Point2, f64)> {
        if let Some((d1, pdf_1, v)) = self.p_marginal.sample_continuous(u.y) {
            if let Some((d0, pdf_0, _)) = self.p_conditional_v[v].sample_continuous(u.x) {
                Some((Point2::new(d0, d1), pdf_0 * pdf_1))
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn pdf(&self, p: Point2) -> f64 {
        let iu = i64::clamp(
            (p.x * self.p_conditional_v[0].count() as f64) as i64,
            0,
            self.p_conditional_v[0].count() as i64 - 1,
        ) as usize;
        let iv = i64::clamp(
            (p.y * self.p_marginal.count() as f64) as i64,
            0,
            self.p_marginal.count() as i64 - 1,
        ) as usize;
        self.p_conditional_v[iv].func[iu] / self.p_marginal.func_int
    }
}
