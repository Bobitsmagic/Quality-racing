use crate::algebra::{constants::EPSILON, vector::Vector};

#[derive(Clone)]
pub struct Matrix<const HEIGHT: usize, const WIDTH: usize> {
    pub rows: [Vector<WIDTH>; HEIGHT],
}

pub type Matrix2 = Matrix<2, 2>;
pub type Matrix3 = Matrix<3, 3>;
pub type Matrix4 = Matrix<4, 4>;

impl<const HEIGHT: usize, const WIDTH: usize> Matrix<HEIGHT, WIDTH> {
    pub fn new(data: [Vector<WIDTH>; HEIGHT]) -> Self {
        Matrix { rows: data }
    }
    pub fn from_slice(data: [[f64; WIDTH]; HEIGHT]) -> Self {
        Matrix {
            rows: data.map(|x| Vector { data: x }),
        }
    }

    pub fn from_slice_f32(data: [[f32; WIDTH]; HEIGHT]) -> Self {
        Matrix {
            rows: data.map(|x| Vector {
                data: x.map(|y| y as f64),
            }),
        }
    }

    pub fn zero() -> Self {
        Matrix {
            rows: [Vector::zero(); HEIGHT],
        }
    }

    pub fn outer_product(v1: Vector<HEIGHT>, v2: Vector<WIDTH>) -> Self {
        let mut data = [Vector::zero(); HEIGHT];
        for i in 0..HEIGHT {
            for j in 0..WIDTH {
                data[i].data[j] = v1.data[i] * v2.data[j];
            }
        }
        Matrix { rows: data }
    }

    pub fn transpose(&self) -> Matrix<WIDTH, HEIGHT> {
        let mut transposed_data = [Vector::zero(); WIDTH];
        for i in 0..HEIGHT {
            for j in 0..WIDTH {
                transposed_data[j].data[i] = self.rows[i].data[j];
            }
        }

        Matrix {
            rows: transposed_data,
        }
    }

    fn to_array_f32(&self) -> [[f32; WIDTH]; HEIGHT] {
        let mut result = [[0.0; WIDTH]; HEIGHT];
        for i in 0..HEIGHT {
            for j in 0..WIDTH {
                result[i][j] = self.rows[i].data[j] as f32;
            }
        }
        result
    }

    pub fn to_opengl_matrix(&self) -> [[f32; HEIGHT]; WIDTH] {
        self.transpose().to_array_f32()
    }

    pub fn print(&self) {
        for r in self.rows {
            println!("{:?}", r)
        }
    }
}

//Square matrix
impl<const SIDE_LENGTH: usize> Matrix<SIDE_LENGTH, SIDE_LENGTH> {
    pub fn identity() -> Self {
        let mut data = [Vector::zero(); SIDE_LENGTH];
        for i in 0..SIDE_LENGTH {
            data[i].data[i] = 1.0;
        }
        Matrix { rows: data }
    }

    pub fn scale(scale: f64) -> Self {
        let mut data = [Vector::zero(); SIDE_LENGTH];
        for i in 0..SIDE_LENGTH {
            data[i].data[i] = scale;
        }
        Matrix { rows: data }
    }

    pub fn permutation(permutation: &[usize; SIDE_LENGTH]) -> Self {
        let mut data = [Vector::zero(); SIDE_LENGTH];
        for i in 0..SIDE_LENGTH {
            data[i].data[permutation[i]] = 1.0;
        }
        Matrix { rows: data }
    }
}

impl Matrix2 {
    pub fn determinant(&self) -> f64 {
        self.rows[0].data[0] * self.rows[1].data[1] - self.rows[0].data[1] * self.rows[1].data[0]
    }

    pub fn rotation(angle: f64) -> Matrix<2, 2> {
        let (s, c) = angle.sin_cos();
        Matrix {
            rows: [Vector::from_array([c, -s]), Vector::from_array([s, c])],
        }
    }

    pub fn inverse(&self) -> Option<Matrix<2, 2>> {
        let det = self.determinant();
        if det.abs() < EPSILON {
            return None; // Matrix is singular
        }
        let inv_det = 1.0 / det;
        Some(Matrix {
            rows: [
                Vector::from_array([
                    self.rows[1].data[1] * inv_det,
                    -self.rows[0].data[1] * inv_det,
                ]),
                Vector::from_array([
                    -self.rows[1].data[0] * inv_det,
                    self.rows[0].data[0] * inv_det,
                ]),
            ],
        })
    }
}

impl Matrix3 {
    pub fn determinant(&self) -> f64 {
        self.rows[0].data[0]
            * (self.rows[1].data[1] * self.rows[2].data[2]
                - self.rows[1].data[2] * self.rows[2].data[1])
            - self.rows[0].data[1]
                * (self.rows[1].data[0] * self.rows[2].data[2]
                    - self.rows[1].data[2] * self.rows[2].data[0])
            + self.rows[0].data[2]
                * (self.rows[1].data[0] * self.rows[2].data[1]
                    - self.rows[1].data[1] * self.rows[2].data[0])
    }

    pub fn yaw_pitch_roll(yaw: f64, pitch: f64, roll: f64) -> Matrix3 {
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        let (sr, cr) = roll.sin_cos();

        Matrix {
            rows: [
                Vector::from_array([cy * cr - sy * sp * sr, -cy * sr - sy * sp * cr, sy * cp]),
                Vector::from_array([sy * cr + cy * sp * sr, -sy * sr + cy * sp * cr, -cy * cp]),
                Vector::from_array([cp * sr, cp * cr, sp]),
            ],
        }
    }

    pub fn rotate_axis(axis: Vector<3>, angle: f64) -> Matrix3 {
        let (s, c) = angle.sin_cos();
        let n = axis.normalized();

        let outer_prod = Matrix::outer_product(n, n) * (1.0 - c);
        let [x, y, z] = n.data;

        let rest = Matrix {
            rows: [
                Vector::from_array([c, -z * s, y * s]),
                Vector::from_array([z * s, c, -x * s]),
                Vector::from_array([-y * s, x * s, c]),
            ],
        };

        outer_prod + rest
    }

    pub fn inverse(&self) -> Option<Matrix<3, 3>> {
        let det = self.determinant();
        if det.abs() < EPSILON {
            return None; // Matrix is singular
        }
        let inv_det = 1.0 / det;
        Some(Matrix {
            rows: [
                Vector::from_array([
                    (self.rows[1].data[1] * self.rows[2].data[2]
                        - self.rows[1].data[2] * self.rows[2].data[1])
                        * inv_det,
                    (self.rows[0].data[2] * self.rows[2].data[1]
                        - self.rows[0].data[1] * self.rows[2].data[2])
                        * inv_det,
                    (self.rows[0].data[1] * self.rows[1].data[2]
                        - self.rows[0].data[2] * self.rows[1].data[1])
                        * inv_det,
                ]),
                Vector::from_array([
                    (self.rows[1].data[2] * self.rows[2].data[0]
                        - self.rows[1].data[0] * self.rows[2].data[2])
                        * inv_det,
                    (self.rows[0].data[0] * self.rows[2].data[2]
                        - self.rows[0].data[2] * self.rows[2].data[0])
                        * inv_det,
                    (self.rows[0].data[2] * self.rows[1].data[0]
                        - self.rows[0].data[0] * self.rows[1].data[2])
                        * inv_det,
                ]),
                Vector::from_array([
                    (self.rows[1].data[0] * self.rows[2].data[1]
                        - self.rows[1].data[1] * self.rows[2].data[0])
                        * inv_det,
                    (self.rows[0].data[1] * self.rows[2].data[0]
                        - self.rows[0].data[0] * self.rows[2].data[1])
                        * inv_det,
                    (self.rows[0].data[0] * self.rows[1].data[1]
                        - self.rows[0].data[1] * self.rows[1].data[0])
                        * inv_det,
                ]),
            ],
        })
    }
}

impl Matrix4 {
    pub fn from_m3(m: Matrix3) -> Matrix4 {
        Matrix {
            rows: [
                m.rows[0].into(),
                m.rows[1].into(),
                m.rows[2].into(),
                Vector::from_array([0.0, 0.0, 0.0, 1.0]),
            ],
        }
    }

    pub fn plane_to_world() -> Matrix4 {
        Matrix::permutation(&[0, 2, 1, 3]) * Matrix::scale_dims(-1.0, 1.0, 1.0)
    }

    pub fn scale_dims(x: f64, y: f64, z: f64) -> Matrix4 {
        Matrix {
            rows: [
                Vector::from_array([x, 0.0, 0.0, 0.0]),
                Vector::from_array([0.0, y, 0.0, 0.0]),
                Vector::from_array([0.0, 0.0, z, 0.0]),
                Vector::from_array([0.0, 0.0, 0.0, 1.0]),
            ],
        }
    }

    pub fn pixel_to_screen_space(width: f64, height: f64) -> Matrix4 {
        Matrix4::translation(-1.0, -1.0, 0.0) * Matrix4::scale_dims(2.0 / width, 2.0 / height, 1.0)
    }

    pub fn screen_to_pixel_space(width: f64, height: f64) -> Matrix4 {
        Matrix4::scale_dims(width / 2.0, height / 2.0, 1.0) * Matrix4::translation(1.0, 1.0, 0.0)
    }

    pub fn translation(x: f64, y: f64, z: f64) -> Matrix4 {
        Matrix {
            rows: [
                Vector::from_array([1.0, 0.0, 0.0, x]),
                Vector::from_array([0.0, 1.0, 0.0, y]),
                Vector::from_array([0.0, 0.0, 1.0, z]),
                Vector::from_array([0.0, 0.0, 0.0, 1.0]),
            ],
        }
    }

    pub fn yaw_pitch_roll(yaw: f64, pitch: f64, roll: f64) -> Matrix4 {
        let m3 = Matrix3::yaw_pitch_roll(yaw, pitch, roll);

        return Matrix4::from_m3(m3);
    }
}

//Matrix * Scalar
impl<const HEIGHT: usize, const WIDTH: usize> std::ops::Mul<f64> for Matrix<HEIGHT, WIDTH> {
    type Output = Matrix<HEIGHT, WIDTH>;

    fn mul(mut self, scalar: f64) -> Matrix<HEIGHT, WIDTH> {
        for i in 0..HEIGHT {
            self.rows[i] *= scalar;
        }
        self
    }
}

//Scalar * Matrix
impl<const HEIGHT: usize, const WIDTH: usize> std::ops::Mul<Matrix<HEIGHT, WIDTH>> for f64 {
    type Output = Matrix<HEIGHT, WIDTH>;

    fn mul(self, mut matrix: Matrix<HEIGHT, WIDTH>) -> Matrix<HEIGHT, WIDTH> {
        for i in 0..HEIGHT {
            matrix.rows[i] *= self;
        }
        matrix
    }
}

//Matrix / Scalar
impl<const HEIGHT: usize, const WIDTH: usize> std::ops::Div<f64> for Matrix<HEIGHT, WIDTH> {
    type Output = Matrix<HEIGHT, WIDTH>;

    fn div(mut self, scalar: f64) -> Matrix<HEIGHT, WIDTH> {
        debug_assert!(
            scalar.abs() > EPSILON,
            "Division by zero in matrix division"
        );
        for i in 0..HEIGHT {
            self.rows[i] /= scalar;
        }
        self
    }
}

//Matrix * Vector
impl<const HEIGHT: usize, const WIDTH: usize> std::ops::Mul<Vector<WIDTH>>
    for Matrix<HEIGHT, WIDTH>
{
    type Output = Vector<HEIGHT>;

    fn mul(self, rhs: Vector<WIDTH>) -> Vector<HEIGHT> {
        let mut result_data = [0.0; HEIGHT];
        for i in 0..HEIGHT {
            result_data[i] = self.rows[i]
                .data
                .iter()
                .zip(rhs.data.iter())
                .map(|(a, b)| a * b)
                .sum();
        }
        Vector::from_array(result_data)
    }
}

//Vector * Matrix
impl<const HEIGHT: usize, const WIDTH: usize> std::ops::Mul<Matrix<HEIGHT, WIDTH>>
    for Vector<HEIGHT>
{
    type Output = Vector<WIDTH>;

    fn mul(self, rhs: Matrix<HEIGHT, WIDTH>) -> Vector<WIDTH> {
        let mut result_data = [0.0; WIDTH];
        for j in 0..WIDTH {
            result_data[j] = self
                .data
                .iter()
                .zip(rhs.rows.iter().map(|v| v.data[j]))
                .map(|(a, b)| a * b)
                .sum();
        }
        Vector::from_array(result_data)
    }
}

//Matrix * Matrix
impl<const HEIGHT: usize, const WIDTH: usize, const INNER: usize>
    std::ops::Mul<Matrix<INNER, WIDTH>> for Matrix<HEIGHT, INNER>
{
    type Output = Matrix<HEIGHT, WIDTH>;

    fn mul(self, rhs: Matrix<INNER, WIDTH>) -> Matrix<HEIGHT, WIDTH> {
        let mut result_data = [Vector::zero(); HEIGHT];
        for i in 0..HEIGHT {
            for j in 0..WIDTH {
                result_data[i].data[j] = self.rows[i]
                    .data
                    .iter()
                    .zip(rhs.rows.iter().map(|v| v.data[j]))
                    .map(|(a, b)| a * b)
                    .sum();
            }
        }
        Matrix { rows: result_data }
    }
}

//Matrix + Matrix
impl<const HEIGHT: usize, const WIDTH: usize> std::ops::Add<Matrix<HEIGHT, WIDTH>>
    for Matrix<HEIGHT, WIDTH>
{
    type Output = Matrix<HEIGHT, WIDTH>;

    fn add(mut self, rhs: Matrix<HEIGHT, WIDTH>) -> Matrix<HEIGHT, WIDTH> {
        for i in 0..HEIGHT {
            self.rows[i] += rhs.rows[i];
        }
        self
    }
}

//Matrix - Matrix
impl<const HEIGHT: usize, const WIDTH: usize> std::ops::Sub<Matrix<HEIGHT, WIDTH>>
    for Matrix<HEIGHT, WIDTH>
{
    type Output = Matrix<HEIGHT, WIDTH>;

    fn sub(mut self, rhs: Matrix<HEIGHT, WIDTH>) -> Matrix<HEIGHT, WIDTH> {
        for i in 0..HEIGHT {
            self.rows[i] -= rhs.rows[i];
        }
        self
    }
}

//Assign operators
//Matirx *= Scalar
impl<const HEIGHT: usize, const WIDTH: usize> std::ops::MulAssign<f64> for Matrix<HEIGHT, WIDTH> {
    fn mul_assign(&mut self, scalar: f64) {
        for i in 0..HEIGHT {
            self.rows[i] *= scalar;
        }
    }
}

//Matrix /= Scalar
impl<const HEIGHT: usize, const WIDTH: usize> std::ops::DivAssign<f64> for Matrix<HEIGHT, WIDTH> {
    fn div_assign(&mut self, scalar: f64) {
        for i in 0..HEIGHT {
            self.rows[i] /= scalar;
        }
    }
}

//Matrix += Matrix
impl<const HEIGHT: usize, const WIDTH: usize> std::ops::AddAssign<Matrix<HEIGHT, WIDTH>>
    for Matrix<HEIGHT, WIDTH>
{
    fn add_assign(&mut self, rhs: Matrix<HEIGHT, WIDTH>) {
        for i in 0..HEIGHT {
            self.rows[i] += rhs.rows[i];
        }
    }
}

//Matrix -= Matrix
impl<const HEIGHT: usize, const WIDTH: usize> std::ops::SubAssign<Matrix<HEIGHT, WIDTH>>
    for Matrix<HEIGHT, WIDTH>
{
    fn sub_assign(&mut self, rhs: Matrix<HEIGHT, WIDTH>) {
        for i in 0..HEIGHT {
            self.rows[i] -= rhs.rows[i];
        }
    }
}

//Matrix *= Matrix
impl<const SIDE_LENGTH: usize> std::ops::MulAssign<Matrix<SIDE_LENGTH, SIDE_LENGTH>>
    for Matrix<SIDE_LENGTH, SIDE_LENGTH>
{
    fn mul_assign(&mut self, rhs: Matrix<SIDE_LENGTH, SIDE_LENGTH>) {
        let mut result_data = [Vector::zero(); SIDE_LENGTH];
        for i in 0..SIDE_LENGTH {
            for j in 0..SIDE_LENGTH {
                result_data[i].data[j] = self.rows[i]
                    .data
                    .iter()
                    .zip(rhs.rows.iter().map(|v| v.data[j]))
                    .map(|(a, b)| a * b)
                    .sum();
            }
        }
        self.rows = result_data;
    }
}
