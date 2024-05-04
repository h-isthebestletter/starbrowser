// chatgpt code lmaoooooooooooooooo (im too lazy to translate the wikipedia C example)
use crate::quaternion::*;

const INSIDE: u8 = 0b0000; // Inside the viewport
const LEFT: u8 = 0b0001; // Left boundary
const RIGHT: u8 = 0b0010; // Right boundary
const BOTTOM: u8 = 0b0100; // Bottom boundary
const TOP: u8 = 0b1000; // Top boundary

// Clip line to viewport boundaries
pub fn clip_line(
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    screen_width: u32,
    screen_height: u32,
) -> Option<(f64, f64, f64, f64)> {
    let mut x0 = x0;
    let mut y0 = y0;
    let mut x1 = x1;
    let mut y1 = y1;

    let mut outcode0 = compute_outcode(x0, y0, screen_width, screen_height);
    let mut outcode1 = compute_outcode(x1, y1, screen_width, screen_height);

    while outcode0 | outcode1 != 0 {
        if outcode0 & outcode1 != 0 {
            // Line lies completely outside the viewport
            return None;
        }

        let mut x = 0.0f64;
        let mut y = 0.0f64;
        let outcode_out = if outcode0 != 0 { outcode0 } else { outcode1 };

        // Calculate intersection point
        if outcode_out & TOP != 0 {
            x = x0 + (x1 - x0) * (screen_height as f64 - y0) / (y1 - y0);
            y = screen_height as f64;
        } else if outcode_out & BOTTOM != 0 {
            x = x0 + (x1 - x0) * (0.0 - y0) / (y1 - y0);
            y = 0.0;
        } else if outcode_out & RIGHT != 0 {
            y = y0 + (y1 - y0) * (screen_width as f64 - x0) / (x1 - x0);
            x = screen_width as f64;
        } else if outcode_out & LEFT != 0 {
            y = y0 + (y1 - y0) * (0.0 - x0) / (x1 - x0);
            x = 0.0;
        }

        if outcode_out == outcode0 {
            x0 = x;
            y0 = y;
            outcode0 = compute_outcode(x0, y0, screen_width, screen_height);
        } else {
            x1 = x;
            y1 = y;
            outcode1 = compute_outcode(x1, y1, screen_width, screen_height);
        }
    }

    Some((x0, y0, x1, y1))
}

// Compute outcode for a point (x, y)
fn compute_outcode(x: f64, y: f64, screen_width: u32, screen_height: u32) -> u8 {
    let mut outcode = INSIDE;

    if x < 0.0 {
        outcode |= LEFT;
    } else if x > screen_width as f64 {
        outcode |= RIGHT;
    }

    if y < 0.0 {
        outcode |= BOTTOM;
    } else if y > screen_height as f64 {
        outcode |= TOP;
    }

    outcode
}

pub fn clip_3d_line(
    p0: Quaternion,
    p1: Quaternion,
    screen_width: u32,
    screen_height: u32,
) -> Option<(f64, f64, f64, f64)> {
    let z_threshold = 0.;
    // check if any of the points lie behind the camera
    if p0.z > z_threshold && p1.z > z_threshold {
        // both points lie behind the camera, trivial reject
        return None;
    }

    if p0.z > z_threshold || p1.z > z_threshold {
        let x_slope = (p1.x - p0.x) / (p1.z - p0.z);
        let y_slope = (p1.y - p0.y) / (p1.z - p0.z);
        let x_intersect = p0.x - (x_slope * p0.z);
        let y_intersect = p0.y - (y_slope * p0.z);
        if p0.z > z_threshold {
            let clip_2d_result = clip_line(
                x_intersect,
                y_intersect,
                p1.x,
                p1.y,
                screen_width,
                screen_height,
            );
            return clip_2d_result;
        }
        if p1.z > z_threshold {
            let clip_2d_result = clip_line(
                p0.x,
                p0.y,
                x_intersect,
                y_intersect,
                screen_width,
                screen_height,
            );
            return clip_2d_result;
        }
    }

    let clip_2d_result = clip_line(p0.x, p0.y, p1.x, p1.y, screen_width, screen_height);
    return clip_2d_result;
}
