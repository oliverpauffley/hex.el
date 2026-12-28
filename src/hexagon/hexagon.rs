use std::ops::{Add, Mul, Sub};

use super::point::Point;

use super::numbers::Number;

/// Axial coordinates for a hexagon
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HexCoordinate<T: Number> {
    q: T,
    r: T,
}

impl<T: Number> HexCoordinate<T> {
    pub fn new(q: T, r: T) -> Self {
        Self { q, r }
    }

    pub fn from_cube(q: T, r: T, _s: T) -> Self {
        Self { q, r }
    }

    pub fn q(self) -> T {
        self.q
    }
    pub fn r(self) -> T {
        self.r
    }
    pub fn s(self) -> T {
        -self.q - self.r
    }
    /// Get the cube coordinates for the hexagon.
    /// see https://www.redblobgames.com/grids/hexagons/#coordinates-cube
    pub fn cube(self) -> HexCubeCoordinate<T> {
        HexCubeCoordinate {
            q: self.q,
            r: self.r,
            s: self.s(),
        }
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
        ((dq * dq + dr * dr + dq * dr).into() as i32).isqrt()
    }

    pub fn axial_round(frac: HexCoordinate<f64>) -> HexCoordinate<i32> {
        frac.cube().cube_round().to_axial()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HexCubeCoordinate<T: Number> {
    q: T,
    r: T,
    s: T,
}

impl<T: Number> HexCubeCoordinate<T> {
    pub fn new(q: T, r: T, s: T) -> Option<Self> {
        if s != -q - r {
            return None;
        }
        Some(HexCubeCoordinate { q, r, s })
    }

    pub fn to_axial(&self) -> HexCoordinate<T> {
        HexCoordinate {
            q: self.q,
            r: self.r,
        }
    }
}

impl HexCubeCoordinate<f64> {
    pub fn cube_round(self) -> HexCubeCoordinate<i32> {
        let mut q = (self.q).round();
        let mut r = (self.r).round();
        let mut s = (self.s).round();

        let q_diff = (q - self.q).abs();
        let r_diff = (r - self.r).abs();
        let s_diff = (s - self.s).abs();

        if q_diff > r_diff && q_diff > s_diff {
            q = -r - s
        } else if r_diff > s_diff {
            r = -q - s
        } else {
            s = -q - r
        }
        return HexCubeCoordinate::<i32>::new(q as i32, r as i32, s as i32).unwrap();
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
    pub fn vector<T: Number>(&self) -> HexCoordinate<T> {
        let zero = T::zero();
        let one = T::one();

        let (q, r) = match self {
            AxialDirection::North => (zero, -one),
            AxialDirection::NorthEast => (one, -one),
            AxialDirection::SouthEast => (one, zero),
            AxialDirection::South => (zero, one),
            AxialDirection::SouthWest => (-one, one),
            AxialDirection::NorthWest => (-one, zero),
        };

        HexCoordinate { q, r }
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

impl<T: Number> Add for HexCoordinate<T> {
    type Output = HexCoordinate<T>;

    fn add(self, rhs: Self) -> Self::Output {
        HexCoordinate {
            q: self.q + rhs.q,
            r: self.r + rhs.r,
        }
    }
}

impl<T: Number> Sub for HexCoordinate<T> {
    type Output = HexCoordinate<T>;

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
    center: HexCoordinate<i32>,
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

    impl Arbitrary for HexCoordinate<i32> {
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
        let center = HexCoordinate::<i32>::new(0, 0);

        let neighbours = center.neighbours();

        assert_eq!(
            neighbours,
            [
                HexCoordinate::<i32>::new(0, -1),
                HexCoordinate::<i32>::new(1, -1),
                HexCoordinate::<i32>::new(1, 0),
                HexCoordinate::<i32>::new(0, 1),
                HexCoordinate::<i32>::new(-1, 1),
                HexCoordinate::<i32>::new(-1, 0),
            ]
        )
    }

    #[test]
    fn test_distance() {
        let center = HexCoordinate::<i32>::new(0, 0);

        let neighbours = center.neighbours();

        for n in neighbours {
            assert_eq!(n.distance(center), 1);
        }
    }

    #[quickcheck]
    fn neighbours_1_distance(center: HexCoordinate<i32>, direction: AxialDirection) -> bool {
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
