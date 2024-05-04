use crate::quaternion::Quaternion;
use sdl2::pixels::Color;

#[derive(Debug, Clone, Copy)]
pub struct Star {
    pub quat: Quaternion,
    pub mag: f64,
    pub ci: f64,
}

impl Star {
    pub fn radius_from_mag(&self) -> f64 {
        (50.0 * 2.512f64.powf(-0.3 * self.mag - 1.5)).max(1.0f64)
    }

    pub fn bv_to_rgb(&self) -> Color {
        let mut bv = self.ci;
        let mut t: f64;
        let (mut r, mut g, mut b) = (0.0f64, 0.0f64, 0.0f64);
        if bv < -0.4 {
            bv = -0.4;
        }
        if bv > 2.0 {
            bv = 2.0
        };
        if (bv >= -0.40) && (bv < 0.00) {
            t = (bv + 0.40) / (0.0 + 0.40);
            r = 0.61 + (0.11 * t) + (0.1 * t * t);
        } else if (bv >= 0.00) && (bv < 0.40) {
            t = (bv - 0.00) / (0.40 - 0.00);
            r = 0.83 + (0.17 * t);
        } else if (bv >= 0.40) && (bv < 2.10) {
            // t = (bv - 0.40) / (2.10 - 0.40);
            r = 1.00;
        }
        if (bv >= -0.40) && (bv < 0.00) {
            t = (bv + 0.40) / (0.00 + 0.40);
            g = 0.70 + (0.07 * t) + (0.1 * t * t);
        } else if (bv >= 0.00) && (bv < 0.40) {
            t = (bv - 0.00) / (0.40 - 0.00);
            g = 0.87 + (0.11 * t);
        } else if (bv >= 0.40) && (bv < 1.60) {
            t = (bv - 0.40) / (1.60 - 0.40);
            g = 0.98 - (0.16 * t);
        } else if (bv >= 1.60) && (bv < 2.00) {
            t = (bv - 1.60) / (2.00 - 1.60);
            g = 0.82 - (0.5 * t * t);
        }
        if (bv >= -0.40) && (bv < 0.40) {
            // t = (bv + 0.40) / (0.40 + 0.40);
            b = 1.00;
        } else if (bv >= 0.40) && (bv < 1.50) {
            t = (bv - 0.40) / (1.50 - 0.40);
            b = 1.00 - (0.47 * t) + (0.1 * t * t);
        } else if (bv >= 1.50) && (bv < 1.94) {
            t = (bv - 1.50) / (1.94 - 1.50);
            b = 0.63 - (0.6 * t * t);
        }
        Color::RGB((r * 255.) as u8, (g * 255.) as u8, (b * 255.) as u8)
    }
}
