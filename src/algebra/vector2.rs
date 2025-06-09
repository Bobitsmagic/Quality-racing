use std::fmt::Debug;

use crate::constants::types::{FType, F_EPSILON};

#[derive(Clone, Copy, PartialEq)]
pub struct Vector2 {
    pub x: FType,
    pub y: FType,
}

pub const ZERO: Vector2 = Vector2 { x: 0.0, y: 0.0 };
pub const UNIT_X: Vector2 = Vector2 { x: 1.0, y: 0.0 };
pub const UNIT_Y: Vector2 = Vector2 { x: 0.0, y: 1.0 };

impl Vector2 {
    pub fn new(x: FType, y: FType) -> Vector2 {
        Vector2 { x, y }
    }

    pub fn dot(self, other: Vector2) -> FType {
        self.x * other.x + self.y * other.y
    }

    pub fn length(self) -> FType {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn length_squared(self) -> FType {
        self.x * self.x + self.y * self.y
    }

    pub fn normalized(self) -> Vector2 {
        let length = self.length();
        if length <= F_EPSILON {
            return ZERO;
        }
        self / length
    }

    pub fn normalize(&mut self) {
        let length = self.length();
        if length > F_EPSILON {
            *self = *self / length;
        }
    }

    pub fn distance(self, other: Vector2) -> FType {
        (self - other).length()
    }

    pub fn perp_left(self) -> Vector2 {
        Vector2 {
            x: -self.y,
            y: self.x,
        }
    }

    pub fn perp_right(self) -> Vector2 {
        Vector2 {
            x: self.y,
            y: -self.x,
        }
    }

    pub fn angle(self) -> FType {
        self.y.atan2(self.x)
    }

    pub fn abs_angle(self) -> FType {
        let angle = self.angle();
        if angle < 0.0 {
            angle + std::f64::consts::PI * 2.0
        } else {
            angle
        }
    }
    
    pub fn max(&self, other: Vector2) -> Vector2 {
        Vector2 {
            x: self.x.max(other.x),
            y: self.y.max(other.y),
        }
    }

    pub fn min(&self, other: Vector2) -> Vector2 {
        Vector2 {
            x: self.x.min(other.x),
            y: self.y.min(other.y),
        }
    }

    pub fn from_angle(angle: FType) -> Vector2 {
        Vector2 {
            x: angle.cos(),
            y: angle.sin(),
        }
    }
}

impl Debug for Vector2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({:.3}, {:.3})", self.x, self.y)
    }
}

// Operator overloading
impl std::ops::Add for Vector2 {
    type Output = Vector2;

    fn add(self, other: Vector2) -> Vector2 {
        Vector2 {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl std::ops::AddAssign for Vector2 {
    fn add_assign(&mut self, other: Vector2) {
        *self = *self + other;
    }
}

impl std::ops::Sub for Vector2 {
    type Output = Vector2;

    fn sub(self, other: Vector2) -> Vector2 {
        Vector2 {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl std::ops::SubAssign for Vector2 {
    fn sub_assign(&mut self, other: Vector2) {
        *self = *self - other;
    }
}

impl std::ops::Mul<FType> for Vector2 {
    type Output = Vector2;

    fn mul(self, scalar: FType) -> Vector2 {
        Vector2 {
            x: self.x * scalar,
            y: self.y * scalar,
        }
    }
}

impl std::ops::Mul<Vector2> for Vector2 {
    type Output = Vector2;

    fn mul(self, other: Vector2) -> Vector2 {
        Vector2 {
            x: self.x * other.x,
            y: self.y * other.y,
        }
    }
}

impl std::ops::Div<FType> for Vector2 {
    type Output = Vector2;

    fn div(self, scalar: FType) -> Vector2 {
        Vector2 {
            x: self.x / scalar,
            y: self.y / scalar,
        }
    }
}

impl std::ops::Div<Vector2> for Vector2 {
    type Output = Vector2;

    fn div(self, other: Vector2) -> Vector2 {
        Vector2 {
            x: self.x / other.x,
            y: self.y / other.y,
        }
    }
}

impl std::ops::Neg for Vector2 {
    type Output = Vector2;

    fn neg(self) -> Vector2 {
        Vector2 {
            x: -self.x,
            y: -self.y,
        }
    }
}