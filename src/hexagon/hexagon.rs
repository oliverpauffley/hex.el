use std::ops::Mul;

use super::point::Point;

/// Get the corner of a hexagon with center and size. Corners are valid from 0 -> 5
pub fn flat_hex_corner(center: Point, size: f64, corner: i32) -> Point {
    let angle_deg = (60.0).mul(corner as f64);
    let (sin, cos) = angle_deg.to_radians().sin_cos();
    Point::new(center.x + size * cos, center.y + size * sin)
}

#[cfg(test)]
mod tests {
    use crate::P;

    use super::*;

    #[test]
    fn test_flat_hex_corner() {
        // p1 should be directly right of center
        let p = [0, 1, 2, 3, 4, 5];

        let hexPoints = p.map(|p| flat_hex_corner(P!(0.0, 0.0), 1.0, p));
        assert_eq!(hexPoints[0], P!(1.0, 0.0));
        assert_eq!(hexPoints[1], P!(0.5, 0.8660));
        assert_eq!(hexPoints[2], P!(-0.5, 0.8660));
        assert_eq!(hexPoints[3], P!(-1.0, 0.0));
        assert_eq!(hexPoints[4], P!(-0.5, -0.8660));
        assert_eq!(hexPoints[5], P!(0.5, -0.8660));
    }
}
