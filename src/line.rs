use crate::quaternion::Quaternion;
use std::ops::{Add, Sub};

#[derive(Debug, Clone)]
pub struct Line {
    pub quat1: Quaternion,
    pub quat2: Quaternion,
    pub transformed_quat1: Quaternion,
    pub transformed_quat2: Quaternion,
    pub x1: Option<i16>,
    pub y1: Option<i16>,
    pub x2: Option<i16>,
    pub y2: Option<i16>,
}
pub fn line_intersect_plane(
    l1: Quaternion,
    l2: Quaternion,
    plane_normal: Quaternion,
) -> Option<Quaternion> {
    let (dx, dy, dz) = (l2.x - l1.x, l2.y - l1.y, l2.z - l1.z);
    let denominator = plane_normal.x * dx + plane_normal.y * dy + plane_normal.z * dz;
    if denominator == 0.0 {
        return None;
    }
    let numerator = plane_normal.x * l1.x + plane_normal.y * l1.y + plane_normal.z * l1.z;
    let t = -(numerator / denominator);

    if 0.0 <= t && t <= 1.0 {
        return Some(Quaternion::new(
            l1.x + t * dx,
            l1.y + t * dy,
            l1.z + t * dz,
            1.0,
        ));
    }
    None
}

/// true = in front/on, false = behind
pub fn which_side_of_plane(p: &Quaternion, plane_normal: &Quaternion) -> bool {
    plane_normal.xyz_dot(p) >= 0.
}

impl Line {
    pub fn new(quat1: Quaternion, quat2: Quaternion) -> Self {
        Line {
            quat1,
            quat2,
            transformed_quat1: quat1 * 10000.0,
            transformed_quat2: quat2 * 10000.0,
            x1: Some(0),
            y1: Some(0),
            x2: Some(0),
            y2: Some(0),
        }
    }

    pub fn line_trim(self, plane_normal: Quaternion) -> Option<Line> {
        let (l1, l2) = (self.quat1, self.quat2);
        let l1_near_origin = -f64::EPSILON <= l1.x
            && l1.x <= f64::EPSILON
            && -f64::EPSILON <= l1.y
            && l1.y <= f64::EPSILON
            && -f64::EPSILON <= l1.z
            && l1.z <= f64::EPSILON;

        let l2_near_origin = -f64::EPSILON <= l2.x
            && l2.x <= f64::EPSILON
            && -f64::EPSILON <= l2.y
            && l2.y <= f64::EPSILON
            && -f64::EPSILON <= l2.z
            && l2.z <= f64::EPSILON;

        let l1_test = which_side_of_plane(&l1, &plane_normal) || l1_near_origin;
        let l2_test = which_side_of_plane(&l2, &plane_normal) || l2_near_origin;

        if !l1_test && !l2_test {
            // both points lie behind plane
            return None;
        }

        if !l1_test && l2_test {
            // l1 lies behind plane
            return Some(Line::new(
                line_intersect_plane(l1, l2, plane_normal).unwrap(),
                l2,
            ));
            // return None;
        }

        if l1_test && !l2_test {
            // l2 lies behind plane
            return Some(Line::new(
                l1,
                line_intersect_plane(l1, l2, plane_normal).unwrap(),
            ));
            // return None;
        }

        // both points are in front of the plane
        return Some(Line::new(l1, l2));
    }
}

impl Add<Quaternion> for Line {
    type Output = Line;
    fn add(self, rhs: Quaternion) -> Self {
        Line::new(self.quat1 + rhs, self.quat2 + rhs)
    }
}
impl Sub<Quaternion> for Line {
    type Output = Line;
    fn sub(self, rhs: Quaternion) -> Self {
        Line::new(self.quat1 - rhs, self.quat2 - rhs)
    }
}
