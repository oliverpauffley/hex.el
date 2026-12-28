use std::ops::{Add, Mul, Sub};

use super::point::Point;

/// Axial coordinates for a hexagon
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HexCoordinate {
    q: i32,
    r: i32,
}

impl HexCoordinate {
    pub fn new(q: i32, r: i32) -> Self {
        Self { q, r }
    }
    pub fn q(self) -> i32 {
        self.q
    }
    pub fn r(self) -> i32 {
        self.r
    }
    pub fn s(self) -> i32 {
        -self.q - self.r
    }
    /// Get the cube coordinates for the hexagon.
    /// see https://www.redblobgames.com/grids/hexagons/#coordinates-cube
    pub fn cube(self) -> (i32, i32, i32) {
        (self.q, self.r, self.s())
    }

    /// The neighbour coordinate from the starting hex in the direction given.
    pub fn neighbour(self, dir: AxialDirection) -> Self {
        self + dir.vector()
    }

    /// The neighbour coordinates of a hexagon coord.
    /// note that this does not check the grid for the actual coordinate being valid.
    pub fn neighbours(self) -> [Self; 6] {
        AxialDirection::all().map(|dir| self.neighbour(dir))
    }

    /// The distance between two hexagons.
    pub fn distance(self, other: Self) -> i32 {
        let dq = self.q() - other.q();
        let dr = self.r() - other.r();
        (dq.pow(2) + dr.pow(2) + dq * dr).isqrt()
    }
}

#[derive(Debug, Clone, Copy)]
pub enum AxialDirection {
    North,
    NorthEast,
    SouthEast,
    South,
    SouthWest,
    NorthWest,
}

impl AxialDirection {
    pub fn vector(&self) -> HexCoordinate {
        match self {
            AxialDirection::North => HexCoordinate { q: 0, r: -1 },
            AxialDirection::NorthEast => HexCoordinate { q: 1, r: -1 },
            AxialDirection::SouthEast => HexCoordinate { q: 1, r: 0 },
            AxialDirection::South => HexCoordinate { q: 0, r: 1 },
            AxialDirection::SouthWest => HexCoordinate { q: -1, r: 1 },
            AxialDirection::NorthWest => HexCoordinate { q: -1, r: 0 },
        }
    }

    pub fn all() -> [Self; 6] {
        [
            AxialDirection::North,
            AxialDirection::NorthEast,
            AxialDirection::SouthEast,
            AxialDirection::South,
            AxialDirection::SouthWest,
            AxialDirection::NorthWest,
        ]
    }
}

impl Add for HexCoordinate {
    type Output = HexCoordinate;

    fn add(self, rhs: Self) -> Self::Output {
        HexCoordinate {
            q: self.q + rhs.q,
            r: self.r + rhs.r,
        }
    }
}

impl Sub for HexCoordinate {
    type Output = HexCoordinate;

    fn sub(self, rhs: Self) -> Self::Output {
        HexCoordinate {
            q: self.q - rhs.q,
            r: self.r - rhs.r,
        }
    }
}

/// a hexagon with
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hexagon {
    center: HexCoordinate,
    size: f64,
}

/// Get the corner of a hexagon with center and size. Corners are valid from 0 -> 5
pub fn flat_hex_corner(center: Point, size: f64, corner: i32) -> Point {
    let angle_deg = (60.0).mul(corner as f64);
    let (sin, cos) = angle_deg.to_radians().sin_cos();
    Point::new(center.x + size * cos, center.y + size * sin)
}

#[cfg(test)]
mod tests {
    use quickcheck::Arbitrary;
    use quickcheck_macros::quickcheck;

    use crate::P;

    use super::*;

    impl Arbitrary for HexCoordinate {
        fn arbitrary(g: &mut quickcheck::Gen) -> Self {
            let q = i32::from(i16::arbitrary(g));
            let r = i32::from(i16::arbitrary(g));
            Self { q, r }
        }
    }

    impl Arbitrary for AxialDirection {
        fn arbitrary(g: &mut quickcheck::Gen) -> Self {
            *g.choose(&AxialDirection::all()).unwrap()
        }
    }

    #[test]
    fn test_neighbour() {
        let center = HexCoordinate::new(0, 0);

        let neighbours = center.neighbours();

        assert_eq!(
            neighbours,
            [
                HexCoordinate::new(0, -1),
                HexCoordinate::new(1, -1),
                HexCoordinate::new(1, 0),
                HexCoordinate::new(0, 1),
                HexCoordinate::new(-1, 1),
                HexCoordinate::new(-1, 0),
            ]
        )
    }

    #[test]
    fn test_distance() {
        let center = HexCoordinate::new(0, 0);

        let neighbours = center.neighbours();

        for n in neighbours {
            assert_eq!(n.distance(center), 1);
        }
    }

    #[quickcheck]
    fn neighbours_1_distance(center: HexCoordinate, direction: AxialDirection) -> bool {
        let neighbour = center.neighbour(direction);
        neighbour.distance(center) == 1
    }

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
