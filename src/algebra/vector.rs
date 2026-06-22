use std::{fmt::Debug, usize};

use rkyv::{Archive, Deserialize, Serialize};

use crate::algebra::{constants, matrix::Matrix2};

#[derive(Archive, Deserialize, Serialize, PartialEq, Clone, Copy)]
pub struct Vector<const N: usize> {
    pub data: [f64; N],
}

pub type Vector2 = Vector<2>;
pub type Vector3 = Vector<3>;
pub type Vector4 = Vector<4>;

impl<const N: usize> Vector<N> {
    pub fn from_array(data: [f64; N]) -> Self {
        Vector { data }
    }

    pub fn get_hash(&self) -> u64 {
        let mut hash = 0;

        for v in self.data {
            hash ^= v.to_bits();
        }

        return hash;
    }

    pub fn clamp(mut self, min: f64, max: f64) -> Self {
        for i in 0..self.data.len() {
            self.data[i] = self.data[i].clamp(min, max);
        }

        self
    }

    pub fn into<const M: usize>(self) -> Vector<M> {
        // debug_assert!(N <= M, "Cannot cast vector of larger dimension to smaller dimension");
        let mut data = [0.0; M];
        let min = N.min(M);
        data[..min].copy_from_slice(&self.data[..min]);

        Vector { data }
    }

    pub fn zero() -> Self {
        Vector { data: [0.0; N] }
    }

    pub fn unit(index: usize) -> Self {
        debug_assert!(index < N, "Index out of bounds for unit vector");
        let mut data = [0.0; N];
        data[index] = 1.0;
        Vector { data }
    }

    pub fn dims() -> usize {
        N
    }

    pub fn dot(&self, other: Self) -> f64 {
        debug_assert!(
            self.data.len() == other.data.len(),
            "Vectors must have the same dimension for dot product"
        );
        self.data
            .iter()
            .zip(other.data.iter())
            .map(|(a, b)| a * b)
            .sum()
    }

    pub fn squared_length(&self) -> f64 {
        self.data.iter().map(|x| x * x).sum()
    }

    pub fn length(&self) -> f64 {
        self.squared_length().sqrt()
    }

    pub fn normalize(&mut self) {
        let len = self.length();
        if len > constants::EPSILON {
            for i in 0..N {
                self.data[i] /= len;
            }
        } else {
            *self = Self::zero();
        }
    }

    pub fn normalized(&self) -> Vector<N> {
        let len = self.length();
        if len <= constants::EPSILON {
            return Self::zero();
        }

        Vector {
            data: self.data.map(|x| x / len),
        }
    }

    pub fn angle_between(&self, other: Self) -> f64 {
        (self.dot(other) / (self.length() * other.length())).acos()
    }

    pub fn distance_to(&self, other: Self) -> f64 {
        (*self - other).length()
    }

    pub fn normal_from_triangle(v0: Vector3, v1: Vector3, v2: Vector3) -> Vector3 {
        (v1 - v0).cross(v2 - v0)
    }

    pub fn min(mut self, other: &Self) -> Self {
        debug_assert!(
            self.data.len() == other.data.len(),
            "Vectors must have the same dimension for min operation"
        );
        for i in 0..N {
            self.data[i] = self.data[i].min(other.data[i]);
        }
        self
    }

    pub fn max(mut self, other: &Self) -> Self {
        debug_assert!(
            self.data.len() == other.data.len(),
            "Vectors must have the same dimension for max operation"
        );
        for i in 0..N {
            self.data[i] = self.data[i].max(other.data[i]);
        }
        self
    }

    pub fn round(mut self, decimals: i32) -> Self {
        let factor = 10.0_f64.powi(decimals);
        
        for i in 0..N {
            self.data[i] = (self.data[i] * factor).round() / factor;
        }

        self
    }

    pub fn to_array_f32(&self) -> [f32; N] {
        let mut arr = [0.0; N];
        for i in 0..N {
            arr[i] = self.data[i] as f32;
        }
        arr
    }
}

impl Vector2 {
    pub fn new(x: f64, y: f64) -> Self {
        Vector { data: [x, y] }
    }

    pub fn x(&self) -> f64 {
        self.data[0]
    }
    pub fn y(&self) -> f64 {
        self.data[1]
    }

    pub fn perp_left(&self) -> Vector2 {
        Vector2 {
            data: [-self.data[1], self.data[0]],
        }
    }

    pub fn perp_right(&self) -> Vector2 {
        Vector2 {
            data: [self.data[1], -self.data[0]],
        }
    }

    pub fn vector3(&self, z: f64) -> Vector3 {
        return Vector3::new(self.x(), self.y(), z);
    }

    pub fn angle(&self) -> f64 {
        self.data[1].atan2(self.data[0])
    }

    pub fn abs_angle(self) -> f64 {
        let angle = self.angle();
        if angle < 0.0 {
            angle + std::f64::consts::PI * 2.0
        } else {
            angle
        }
    }

    pub fn from_angle(angle: f64) -> Self {
        Vector2 {
            data: [angle.cos(), angle.sin()],
        }
    }

    pub fn slope(&self) -> f64 {
        self.y() / self.x()
    }

    pub fn rotated(self, angle: f64) -> Self {
        let m = Matrix2::rotation(angle);

        return m * self;
    }

    pub fn determinant(&self, other: Vector2) -> f64 {
        self.data[0] * other.data[1] - self.data[1] * other.data[0]
    }
}

impl Vector3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Vector { data: [x, y, z] }
    }

    pub fn x(&self) -> f64 {
        self.data[0]
    }
    pub fn y(&self) -> f64 {
        self.data[1]
    }
    pub fn z(&self) -> f64 {
        self.data[2]
    }

    pub fn cross(&self, other: Self) -> Self {
        Vector3 {
            data: [
                self.data[1] * other.data[2] - self.data[2] * other.data[1],
                self.data[2] * other.data[0] - self.data[0] * other.data[2],
                self.data[0] * other.data[1] - self.data[1] * other.data[0],
            ],
        }
    }

    pub fn to_naglebra_glm_vec3(&self) -> nalgebra_glm::TVec3<f32> {
        nalgebra_glm::TVec3::new(
            self.data[0] as f32,
            self.data[1] as f32,
            self.data[2] as f32,
        )
    }

    pub fn rotated(self, angle: f64, axis: Vector3) -> Vector3 {
        let cos_angle = angle.cos();
        let sin_angle = angle.sin();
        let dot = self.dot(axis);
        let cross = self.cross(axis);

        return self * cos_angle + cross * sin_angle + axis * dot * (1.0 - cos_angle);
    }
}

impl Vector4 {
    pub fn new(x: f64, y: f64, z: f64, w: f64) -> Self {
        Vector { data: [x, y, z, w] }
    }

    pub fn x(&self) -> f64 {
        self.data[0]
    }
    pub fn y(&self) -> f64 {
        self.data[1]
    }
    pub fn z(&self) -> f64 {
        self.data[2]
    }
    pub fn w(&self) -> f64 {
        self.data[3]
    }
}



impl<const N: usize> Debug for Vector<N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "({})",
            self.data
                .iter()
                .map(|x| format!("{:.3}", x))
                .collect::<Vec<_>>()
                .join(", ")
        )?;

        Ok(())
    }
}

impl<const N: usize> std::ops::Index<usize> for Vector<N> {
    type Output = f64;

    fn index(&self, index: usize) -> &Self::Output {
        debug_assert!(index < N, "Index out of bounds for vector access");
        &self.data[index]
    }
}

impl<const N: usize> std::ops::IndexMut<usize> for Vector<N> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        debug_assert!(index < N, "Index out of bounds for vector access");
        &mut self.data[index]
    }
}

//Operators
impl<const N: usize> std::ops::Neg for Vector<N> {
    type Output = Self;

    fn neg(mut self) -> Self {
        for i in 0..N {
            self.data[i] = -self.data[i];
        }
        self
    }
}

impl<const N: usize> std::ops::Add for Vector<N> {
    type Output = Self;

    fn add(mut self, other: Self) -> Self {
        debug_assert!(
            self.data.len() == other.data.len(),
            "Vectors must have the same dimension for addition"
        );

        for i in 0..N {
            self.data[i] += other.data[i];
        }

        self
    }
}

impl<const N: usize> std::ops::Sub for Vector<N> {
    type Output = Self;

    fn sub(mut self, other: Self) -> Self {
        debug_assert!(
            self.data.len() == other.data.len(),
            "Vectors must have the same dimension for subtraction"
        );

        for i in 0..N {
            self.data[i] -= other.data[i];
        }
        self
    }
}

impl<const N: usize> std::ops::Mul for Vector<N> {
    type Output = Self;

    fn mul(mut self, other: Self) -> Self {
        debug_assert!(
            self.data.len() == other.data.len(),
            "Vectors must have the same dimension for multiplication"
        );

        for i in 0..N {
            self.data[i] *= other.data[i];
        }

        self
    }
}

impl<const N: usize> std::ops::Div for Vector<N> {
    type Output = Self;

    fn div(mut self, other: Self) -> Self {
        debug_assert!(
            self.data.len() == other.data.len(),
            "Vectors must have the same dimension for division"
        );

        for i in 0..N {
            self.data[i] /= other.data[i];
        }

        self
    }
}

impl<const N: usize> std::ops::Mul<f64> for Vector<N> {
    type Output = Self;

    fn mul(mut self, scalar: f64) -> Self {
        for i in 0..N {
            self.data[i] *= scalar;
        }

        self
    }
}

impl<const N: usize> std::ops::Mul<Vector<N>> for f64 {
    type Output = Vector<N>;

    fn mul(self, mut vector: Vector<N>) -> Vector<N> {
        for i in 0..N {
            vector.data[i] *= self;
        }

        vector
    }
}

impl<const N: usize> std::ops::Div<f64> for Vector<N> {
    type Output = Self;

    fn div(mut self, scalar: f64) -> Self {
        for i in 0..N {
            self.data[i] /= scalar;
        }

        self
    }
}

//Assign operators
impl<const N: usize> std::ops::AddAssign for Vector<N> {
    fn add_assign(&mut self, other: Self) {
        debug_assert!(
            self.data.len() == other.data.len(),
            "Vectors must have the same dimension for addition"
        );
        for i in 0..N {
            self.data[i] += other.data[i];
        }
    }
}

impl<const N: usize> std::ops::SubAssign for Vector<N> {
    fn sub_assign(&mut self, other: Self) {
        debug_assert!(
            self.data.len() == other.data.len(),
            "Vectors must have the same dimension for subtraction"
        );
        for i in 0..N {
            self.data[i] -= other.data[i];
        }
    }
}

impl<const N: usize> std::ops::MulAssign for Vector<N> {
    fn mul_assign(&mut self, other: Self) {
        debug_assert!(
            self.data.len() == other.data.len(),
            "Vectors must have the same dimension for multiplication"
        );
        for i in 0..N {
            self.data[i] *= other.data[i];
        }
    }
}

impl<const N: usize> std::ops::DivAssign for Vector<N> {
    fn div_assign(&mut self, other: Self) {
        debug_assert!(
            self.data.len() == other.data.len(),
            "Vectors must have the same dimension for division"
        );
        for i in 0..N {
            self.data[i] /= other.data[i];
        }
    }
}

impl<const N: usize> std::ops::MulAssign<f64> for Vector<N> {
    fn mul_assign(&mut self, scalar: f64) {
        for i in 0..N {
            self.data[i] *= scalar;
        }
    }
}

impl<const N: usize> std::ops::DivAssign<f64> for Vector<N> {
    fn div_assign(&mut self, scalar: f64) {
        for i in 0..N {
            self.data[i] /= scalar;
        }
    }
}
