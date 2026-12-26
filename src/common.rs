use std::mem::swap;

pub type F = f64;
pub const PI: F = std::f64::consts::PI;
pub type I = i64;
pub type S = usize;

pub fn quadratic(a: F, b: F, c: F) -> Option<(F, F)> {
    let discrim = b * b - 4.0 * a * c;
    if discrim < 0.0 {
        return None;
    }
    let sqrt_d = discrim.sqrt();

    let q = if b < 0.0 {
        -0.5 * (b - sqrt_d)
    } else {
        -0.5 * (b + sqrt_d)
    };
    let mut t0 = q / a;
    let mut t1 = c / q;
    if t0 > t1 {
        swap(&mut t0, &mut t1);
    }
    Some((t0, t1))
}

pub fn deg2rad(deg: F) -> F {
    deg / 180.0 * PI
}
