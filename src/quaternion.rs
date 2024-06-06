use std::ops::{Add, Mul, Sub};

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Quaternion {
    pub x: f64, // i-component
    pub y: f64, // j-component
    pub z: f64, // k-component
    pub w: f64, // real component
}

impl Mul<Quaternion> for Quaternion {
    type Output = Quaternion;
    fn mul(self, rhs: Self) -> Self {
        Self {
            w: self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
            x: self.w * rhs.x + self.x * rhs.w + self.y * rhs.z - self.z * rhs.y,
            y: self.w * rhs.y - self.x * rhs.z + self.y * rhs.w + self.z * rhs.x,
            z: self.w * rhs.z + self.x * rhs.y - self.y * rhs.x + self.z * rhs.w,
        }
    }
}

impl Mul<f64> for Quaternion {
    type Output = Quaternion;
    fn mul(self, rhs: f64) -> Self {
        Self {
            w: self.w * rhs,
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        }
    }
}

impl Add<Quaternion> for Quaternion {
    type Output = Quaternion;
    fn add(self, rhs: Quaternion) -> Quaternion {
        Self {
            w: self.w + rhs.w,
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl Sub<Quaternion> for Quaternion {
    type Output = Quaternion;
    fn sub(self, rhs: Quaternion) -> Quaternion {
        Self {
            w: self.w - rhs.w,
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

impl Quaternion {
    /// +x is towards the right.
    /// +y is towards the top.
    /// +z seems to be towards the camera????
    pub fn new(x: f64, y: f64, z: f64, w: f64) -> Self {
        Self { x, y, z, w }
    }

    pub fn from_axis_angle(x: f64, y: f64, z: f64, angle: f64) -> Self {
        let sin_angle = (0.5 * angle).sin();
        Quaternion {
            x: x * sin_angle,
            y: y * sin_angle,
            z: z * sin_angle,
            w: (0.5 * angle).cos(),
        }
    }

    pub fn conj(&self) -> Self {
        Self {
            w: self.w,
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }

    pub fn inv(&self) -> Self {
        let quotient = self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w;
        Self {
            w: self.w / quotient,
            x: -self.x / quotient,
            y: -self.y / quotient,
            z: -self.z / quotient,
        }
    }

    pub fn unit(mut self) -> Self {
        let length = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        self.x /= length;
        self.y /= length;
        self.z /= length;
        self.w /= length;
        return self;
    }

    pub fn unit_without_w(mut self) -> Self {
        let length = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        self.x /= length;
        self.y /= length;
        self.z /= length;
        self.w = 1.;
        return self;
    }

    pub fn rotate(self, axis: &Quaternion, angle: f64) -> Self {
        let sin_angle = (0.5 * angle).sin();
        let q = Quaternion::new(
            axis.x * sin_angle,
            axis.y * sin_angle,
            axis.z * sin_angle,
            (0.5 * angle).cos(),
        );
        let result = q.clone() * self * q.conj();
        result
    }

    pub fn encode_rotation(&self, angle: f64) -> Self {
        let sin_angle = (0.5 * angle).sin();
        let q = Quaternion::new(
            self.x * sin_angle,
            self.y * sin_angle,
            self.z * sin_angle,
            (0.5 * angle).cos(),
        );
        q
    }

    pub fn rotate_no_angle(self, rot_quat: Quaternion) -> Quaternion {
        rot_quat * self * rot_quat.conj()
    }

    pub fn perspective(mut self, distance: f64) -> Self {
        let fov = distance / self.z;
        self.x *= fov;
        self.y *= fov;
        // println!("{} {} {}", self.x, self.y, fov);
        self
    }

    pub fn zoom(mut self, zoom: f64) -> Self {
        let scale = zoom * zoom;
        self.x *= scale;
        self.y *= scale;
        self
    }

    pub fn within(&self, minx: f64, maxx: f64, miny: f64, maxy: f64) -> bool {
        minx < self.x && self.x < maxx && miny < self.y && self.y < maxy
    }

    pub fn xyz_dot(&self, other: &Quaternion) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn is_close_to_zero(&self) -> bool {
        self.x.abs() < f64::EPSILON && self.y.abs() < f64::EPSILON && self.z.abs() < f64::EPSILON
    }
}
