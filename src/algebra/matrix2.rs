use crate::constants::types::{FType, F_EPSILON};

use super::vector2::Vector2;

#[derive(Debug, Clone, Copy)]
pub struct Matrix2 {
    pub a: FType,
    pub b: FType,
    pub c: FType,
    pub d: FType,
}

pub const IDENTITY: Matrix2 = Matrix2 {
    a: 1.0, b: 0.0,
    c: 0.0, d: 1.0,
};

pub const ZERO: Matrix2 = Matrix2 {
    a: 0.0, b: 0.0,
    c: 0.0, d: 0.0,
};

impl Matrix2 {
    pub fn new(a: FType, b: FType, c: FType, d: FType) -> Matrix2 {
        Matrix2 { a, b, c, d }
    }

    pub fn det(self) -> FType {
        self.a * self.d - self.b * self.c
    }

    pub fn inverse(self) -> Matrix2 {
        let det = self.det();
        if det.abs() <= F_EPSILON {
            return ZERO;
        }
        let inv_det = 1.0 / det;
        Matrix2 {
            a: self.d * inv_det,
            b: -self.b * inv_det,
            c: -self.c * inv_det,
            d: self.a * inv_det,
        }
    }

    pub fn transpose(self) -> Matrix2 {
        Matrix2 {
            a: self.a,
            b: self.c,
            c: self.b,
            d: self.d,
        }
    }

    pub fn rotation(angle: FType) -> Matrix2 {
        let (s, c) = angle.sin_cos();
        Matrix2 {
            a: c, b: -s,
            c: s, d: c,
        }
    }
}

impl std::ops::Mul<Matrix2> for Matrix2 {
    type Output = Matrix2;

    fn mul(self, rhs: Matrix2) -> Matrix2 {
        Matrix2 {
            a: self.a * rhs.a + self.b * rhs.c,
            b: self.a * rhs.b + self.b * rhs.d,
            c: self.c * rhs.a + self.d * rhs.c,
            d: self.c * rhs.b + self.d * rhs.d,
        }
    }
}

// Matrix * Vector
impl std::ops::Mul<Vector2> for Matrix2 {
    type Output = Vector2;

    fn mul(self, m: Vector2) -> Vector2 {
        Vector2 {
            x: self.a * m.x + self.b * m.y,
            y: self.c * m.x + self.d * m.y,
        }
    }
}

// Vector * Matrix
impl std::ops::Mul<Matrix2> for Vector2 {
    type Output = Vector2;

    fn mul(self, m: Matrix2) -> Vector2 {
        Vector2 {
            x: m.a * self.x + m.c * self.y,
            y: m.b * self.x + m.d * self.y,
        }
    }
}

impl std::ops::Mul<Matrix2> for FType {
    type Output = Matrix2;

    fn mul(self, matrix: Matrix2) -> Matrix2 {
        Matrix2 {
            a: matrix.a * self,
            b: matrix.b * self,
            c: matrix.c * self,
            d: matrix.d * self,
        }
    }
}

impl std::ops::Mul<FType> for Matrix2 {
    type Output = Matrix2;

    fn mul(self, scalar: FType) -> Matrix2 {
        Matrix2 {
            a: self.a * scalar,
            b: self.b * scalar,
            c: self.c * scalar,
            d: self.d * scalar,
        }
    }
}