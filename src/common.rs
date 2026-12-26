use std::{f64::consts::PI, mem::swap};

pub fn quadratic(a: f64, b: f64, c: f64) -> Option<(f64, f64)> {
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

pub const fn deg2rad(deg: f64) -> f64 {
    deg / 180.0 * PI
}
