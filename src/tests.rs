#[cfg(test)]
mod tests {
    use crate::cohensutherland::*;
    use crate::quaternion::*;
    #[test]
    fn quaternion_test() {
        let q1 = Quaternion::new(-1., 0., 0., 0.);
        let q2 = Quaternion::new(0., 0., 0., 1.);
        assert_eq!(q1 * q2, Quaternion::new(-1., 0., 0., 0.));

        let q3 = Quaternion::new(-1., 0., 0., 0.);
        let q4 = Quaternion::new(0., -1., 0., 0.);
        assert_eq!(q3 * q4, Quaternion::new(0., 0., 1., 0.));
    }

    #[test]
    fn cohen_sutherland() {
        // normal line cutting test
        assert_eq!(clip_line(-1., -1., 2., 2., 1, 1), Some((0., 0., 1., 1.,)));
        // line completely inside viewport
        assert_eq!(clip_line(1., 1., 3., 2., 5, 5,), Some((1., 1., 3., 2.,)));
        // line completely outside viewport
        assert_eq!(clip_line(0., 3., 3., 3., 1, 1), None);
        // only one point of the line is in viewport
        assert_eq!(clip_line(0., 2., 2., 0., 1, 1), Some((1., 1., 1., 1.,)));

        // the chatgpt code seems to work as intended
    }

    #[test]
    fn clip_line_3d() {
        assert_eq!(
            clip_3d_line(
                Quaternion::new(-1., -1., 1., 0.,),
                Quaternion::new(1., 1., -1., 0.,),
                1,
                1,
            ),
            Some((0., 0., 1., 1.,))
        );
    }

    #[test]
    fn line_plane_clip() {
        let p1 = Quaternion::new(3., 3., 0., 1.);
        let p2 = Quaternion::new(-5., 3., 0., 1.);
        let normal = Quaternion::new(1., 1., 0., 1.).unit_without_w();

        assert_eq!(
            line_trim(p1, p2, normal),
            Some((p1, Quaternion::new(-3., 3., 0., 1.,)))
        );
    }
}
