use std::ops::Mul;

extern crate nalgebra as na;
extern crate nalgebra_glm as glm;

use glm::rotation;

use crate::{
    aabb::AABB3,
    common::*,
    interaction::{Interaction, Shading},
    matrix::*,
    ray::Ray,
    vector::*,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    m_forward: Matrix4,
    m_inverse: Matrix4,
}

impl Transform {
    pub fn forward_matrix(&self) -> &Matrix4 {
        &self.m_forward
    }

    pub fn inverse_matrix(&self) -> &Matrix4 {
        &self.m_inverse
    }

    pub fn as_inverse_transform(&self) -> Transform {
        Transform {
            m_forward: self.m_inverse,
            m_inverse: self.m_forward,
        }
    }

    pub fn new(m_forward: Matrix4, m_inverse: Matrix4) -> Self {
        Self {
            m_forward,
            m_inverse,
        }
    }
    pub fn new_from_forward(m_forward: Matrix4) -> Option<Self> {
        let m_inverse = m_forward.try_inverse();
        m_inverse.map(|m_inv| Self {
            m_forward,
            m_inverse: m_inv,
        })
    }

    pub fn from_transpose(t: Transform) -> Self {
        Self {
            m_forward: t.forward_matrix().transpose(),
            m_inverse: t.inverse_matrix().transpose(),
        }
    }

    pub fn new_identity() -> Self {
        Self {
            m_forward: Matrix4::identity(),
            m_inverse: Matrix4::identity(),
        }
    }

    pub fn new_translate(delta: Vec3) -> Self {
        Self {
            m_forward: glm::translation(&delta.to_glm()),
            m_inverse: glm::translation(&delta.to_glm())
                .try_inverse()
                .expect("Couldn't invert translation matrix!"),
        }
    }

    pub fn new_scale(s: Vec3) -> Self {
        Self {
            m_forward: glm::scaling(&s.to_glm()),
            m_inverse: glm::scaling(&s.to_glm())
                .try_inverse()
                .expect("Couldn't build inverse scaling matrix"),
        }
    }

    pub fn has_scale(&self) -> bool {
        let la2 = self.fvec(Vec3::new(1.0, 0.0, 0.0)).magnitude_squared();
        let lb2 = self.fvec(Vec3::new(0.0, 1.0, 0.0)).magnitude_squared();
        let lc2 = self.fvec(Vec3::new(0.0, 0.0, 1.0)).magnitude_squared();
        let not_one = |x: f64| x < 0.999 || x > 1.001;
        not_one(la2) || not_one(lb2) || not_one(lc2)
    }

    pub fn new_rotate_x(theta: f64) -> Self {
        Self {
            m_forward: rotation(theta, &nalgebra::Vector3::x_axis()),
            m_inverse: rotation(-theta, &nalgebra::Vector3::x_axis()),
        }
    }

    pub fn new_rotate_y(theta: f64) -> Self {
        Self {
            m_forward: rotation(theta, &nalgebra::Vector3::y_axis()),
            m_inverse: rotation(-theta, &nalgebra::Vector3::y_axis()),
        }
    }

    pub fn new_rotate_z(theta: f64) -> Self {
        Self {
            m_forward: rotation(theta, &nalgebra::Vector3::z_axis()),
            m_inverse: rotation(-theta, &nalgebra::Vector3::z_axis()),
        }
    }

    pub fn new_lookat(pos: Point3, look: Point3, up: Vec3) -> Self {
        let m_forward = glm::look_at(
            &{
                let x = pos.x;
                let y = pos.y;
                let z = pos.z;
                Vec3::new(x, y, z).to_glm()
            },
            &{
                let x = look.x;
                let y = look.y;
                let z = look.z;
                Vec3::new(x, y, z).to_glm()
            },
            &up.to_glm(),
        );
        Self {
            m_forward,
            m_inverse: m_forward
                .try_inverse()
                .expect("Couldn't invert lookat matrix!"),
        }
    }

    pub fn new_orthographic(z_near: f64, z_far: f64) -> Self {
        Transform::new_scale({
            let z = 1.0 / (z_far - z_near);
            Vec3::new(1.0, 1.0, z)
        }) * Transform::new_translate({
            let z = -z_near;
            Vec3::new(0.0, 0.0, z)
        })
    }

    pub fn new_perspective(fov_deg: f64, n: f64, f: f64) -> Self {
        let persp = matrix4([
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, f / (f - n), -f * n / (f - n)],
            [0.0, 0.0, 1.0, 0.0],
        ]);
        let inv_tan = 1.0 / (deg2rad(fov_deg) / 2.0).tan();
        Transform::new_scale(Vec3::new(inv_tan, inv_tan, 1.0))
            * Transform::new_from_forward(persp).expect("Couldn't invert perspective matrix!")
    }

    pub fn transpose(self) -> Transform {
        Transform::new(self.m_forward.transpose(), self.m_inverse.transpose())
    }

    /// IMPORTANT: Only use for Points!
    pub fn forward_point_transform(self, a: Point3) -> Point3 {
        let pt = self
            .m_forward
            .transform_point(&nalgebra::Point3::new(a.x, a.y, a.z));
        Point3::new(pt.x, pt.y, pt.z)
    }
    /// IMPORTANT: Only use for Points!
    pub fn fpt(self, a: Point3) -> Point3 {
        self.forward_point_transform(a)
    }
    /// IMPORTANT: Only use for Points!
    pub fn inverse_point_transform(self, a: Point3) -> Point3 {
        let pt = self
            .m_inverse
            .transform_point(&nalgebra::Point3::new(a.x, a.y, a.z));
        Point3::new(pt.x, pt.y, pt.z)
    }
    /// IMPORTANT: Only use for Points!
    pub fn ipt(self, a: Point3) -> Point3 {
        self.inverse_point_transform(a)
    }

    /// IMPORTANT: Only use for Vectors!
    pub fn forward_vector_transform(self, a: Vec3) -> Vec3 {
        Vec3::from_glm(self.m_forward.transform_vector(&a.to_glm()))
        // else { point3(x, y, z) / w }
    }
    /// IMPORTANT: Only use for Vectors!
    pub fn fvec(self, a: Vec3) -> Vec3 {
        self.forward_vector_transform(a)
    }
    /// IMPORTANT: Only use for Vectors!
    pub fn inverse_vector_transform(self, a: Vec3) -> Vec3 {
        Vec3::from_glm(self.m_inverse.transform_vector(&a.to_glm()))
    }
    /// IMPORTANT: Only use for Vectors!
    pub fn ivec(self, a: Vec3) -> Vec3 {
        self.inverse_vector_transform(a)
    }

    // /// IMPORTANT: Only use for Normals!
    pub fn fnorm(self, a: Normal3) -> Normal3 {
        self.forward_vector_transform(a.to_vec3()).to_normal3()
    }

    // /// IMPORTANT: Only use for Normals!
    pub fn inorm(self, a: Normal3) -> Normal3 {
        self.inverse_vector_transform(a.to_vec3()).to_normal3()
    }

    pub fn forward_ray_transform(self, a: &Ray) -> Ray {
        let o = self.fpt(a.origin);
        let d = self.fvec(a.direction);
        Ray {
            origin: o,
            direction: d,
            ..*a
        }
    }
    pub fn fray(self, a: &Ray) -> Ray {
        self.forward_ray_transform(a)
    }

    pub fn inverse_ray_transform(self, a: &Ray) -> Ray {
        let o = self.ipt(a.origin);
        let d = self.ivec(a.direction);
        Ray {
            origin: o,
            direction: d,
            ..*a
        }
    }
    pub fn iray(self, a: &Ray) -> Ray {
        self.inverse_ray_transform(a)
    }

    // TODO: Optimize these?
    pub fn forward_aabb_transform(self, a: &AABB3) -> AABB3 {
        let mut ret = AABB3::from({
            let x = a.p_min.x;
            let y = a.p_min.y;
            let z = a.p_min.z;
            Point3::new(x, y, z)
        });

        ret = ret.union(self.fpt({
            let x = a.p_max.x;
            let y = a.p_min.y;
            let z = a.p_min.z;
            Point3::new(x, y, z)
        }));
        ret = ret.union(self.fpt({
            let x = a.p_min.x;
            let y = a.p_max.y;
            let z = a.p_min.z;
            Point3::new(x, y, z)
        }));
        ret = ret.union(self.fpt({
            let x = a.p_min.x;
            let y = a.p_min.y;
            let z = a.p_max.z;
            Point3::new(x, y, z)
        }));

        ret = ret.union(self.fpt({
            let x = a.p_min.x;
            let y = a.p_max.y;
            let z = a.p_max.z;
            Point3::new(x, y, z)
        }));
        ret = ret.union(self.fpt({
            let x = a.p_max.x;
            let y = a.p_max.y;
            let z = a.p_min.z;
            Point3::new(x, y, z)
        }));
        ret = ret.union(self.fpt({
            let x = a.p_min.x;
            let y = a.p_max.y;
            let z = a.p_min.z;
            Point3::new(x, y, z)
        }));

        ret = ret.union(self.fpt({
            let x = a.p_max.x;
            let y = a.p_min.y;
            let z = a.p_max.z;
            Point3::new(x, y, z)
        }));
        ret = ret.union(self.fpt({
            let x = a.p_max.x;
            let y = a.p_max.y;
            let z = a.p_max.z;
            Point3::new(x, y, z)
        }));
        ret
    }
    pub fn faabb(self, a: &AABB3) -> AABB3 {
        self.forward_aabb_transform(a)
    }

    pub fn inverse_aabb_transform(self, a: &AABB3) -> AABB3 {
        let mut ret = AABB3::from({
            let x = a.p_min.x;
            let y = a.p_min.y;
            let z = a.p_min.z;
            Point3::new(x, y, z)
        });

        ret = ret.union(self.ipt({
            let x = a.p_max.x;
            let y = a.p_min.y;
            let z = a.p_min.z;
            Point3::new(x, y, z)
        }));
        ret = ret.union(self.ipt({
            let x = a.p_min.x;
            let y = a.p_max.y;
            let z = a.p_min.z;
            Point3::new(x, y, z)
        }));
        ret = ret.union(self.ipt({
            let x = a.p_min.x;
            let y = a.p_min.y;
            let z = a.p_max.z;
            Point3::new(x, y, z)
        }));

        ret = ret.union(self.ipt({
            let x = a.p_min.x;
            let y = a.p_max.y;
            let z = a.p_max.z;
            Point3::new(x, y, z)
        }));
        ret = ret.union(self.ipt({
            let x = a.p_max.x;
            let y = a.p_max.y;
            let z = a.p_min.z;
            Point3::new(x, y, z)
        }));
        ret = ret.union(self.ipt({
            let x = a.p_min.x;
            let y = a.p_max.y;
            let z = a.p_min.z;
            Point3::new(x, y, z)
        }));

        ret = ret.union(self.ipt({
            let x = a.p_max.x;
            let y = a.p_min.y;
            let z = a.p_max.z;
            Point3::new(x, y, z)
        }));
        ret = ret.union(self.ipt({
            let x = a.p_max.x;
            let y = a.p_max.y;
            let z = a.p_max.z;
            Point3::new(x, y, z)
        }));
        ret
    }
    pub fn iaabb(self, a: &AABB3) -> AABB3 {
        self.inverse_aabb_transform(a)
    }

    pub fn forward_surface_interaction_transform(self, a: Interaction) -> Interaction {
        let dpdu;
        let dpdv;
        let n;
        let shading;
        let wo;
        if let Some(a_dpdu) = a.dpdu {
            dpdu = Some(self.fvec(a_dpdu));
        } else {
            dpdu = None;
        }
        if let Some(a_dpdv) = a.dpdv {
            dpdv = Some(self.fvec(a_dpdv));
        } else {
            dpdv = None;
        }
        if let Some(a_n) = a.n {
            n = Some(self.fnorm(a_n).normalized_or_zero());
        } else {
            n = None;
        }
        if let Some(a_wo) = a.wo {
            wo = Some(self.fvec(a_wo));
        } else {
            wo = None;
        }
        if let Some(a_shading) = a.shading {
            shading = Some(Shading {
                n: self.fnorm(a_shading.n),
                dpdu: self.fvec(a_shading.dpdu),
                dpdv: self.fvec(a_shading.dpdv),
            });
        } else {
            shading = None;
        }
        Interaction {
            p: self.fpt(a.p),
            n,
            wo,
            time: a.time,
            uv: a.uv,
            dpdu,
            dpdv,
            shading,
            primitive: a.primitive,
            bsdf: a.bsdf,
        }
    }
}

impl Mul<Transform> for Transform {
    type Output = Transform;
    fn mul(self, rhs: Transform) -> Transform {
        Transform::new(
            self.m_forward * rhs.m_forward,
            rhs.m_inverse * self.m_inverse,
        )
    }
}
