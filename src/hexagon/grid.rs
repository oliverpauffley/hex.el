use std::collections::HashMap;

use graphics::{
    character, line, polygon, text,
    types::{Color, FontSize},
    Context, Graphics, Transformed,
};

use super::{
    hexagon::{flat_hex_corner, to_cartesian, Border, HexCoordinate, Hexagon},
    point::Point,
};

#[derive(Clone, Copy, Debug)]
pub enum GridType {
    Hexagon { size: usize },
    Rectangle { width: usize, height: usize },
}

impl GridType {
    /// From the maximum allowed width and height derive the largest hexagon sizes that will fit
    fn hex_size(&self, border: usize, c_width: usize, c_height: usize) -> f64 {
        let max_width = c_width.saturating_sub(border * 2) as f64;
        let max_height = c_height.saturating_sub(border * 2) as f64;

        let (columns, rows) = match self {
            GridType::Rectangle { width, height } => (*width as f64, *height as f64 + 0.5),
            GridType::Hexagon { size } => {
                let diameter = (2 * *size + 1) as f64;
                (diameter, diameter)
            }
        };

        let r_from_width = max_width / (1.5 * columns + 0.5);
        let r_from_height = max_height / (3f64.sqrt() * rows);
        r_from_width.min(r_from_height)
    }

    fn coords(&self) -> Vec<HexCoordinate<i32>> {
        match self {
            GridType::Hexagon { size } => {
                let isize = *size as i32;
                let center = HexCoordinate::from_cartesian(isize, isize);
                let coords = HexCoordinate::<i32>::within_range(&center, isize);
                coords
            }
            GridType::Rectangle { width, height } => {
                let mut coords = Vec::with_capacity(width * height);
                for x in 0..(*width as i32) {
                    for y in 0..(*height as i32) {
                        coords.push(HexCoordinate::from_cartesian(x, y))
                    }
                }
                coords
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GridConfigBuilder {
    /// The number of pixels around the edge to keep empty
    border: usize,
    /// Background color of canvas.
    bg_color: Color,
    /// The total width of the canvas in pixels.
    canvas_width: Option<usize>,
    /// The total height of the canvas in pixels.
    canvas_height: Option<usize>,
    coords_labelled: bool,
}

impl Default for GridConfigBuilder {
    fn default() -> Self {
        Self {
            border: 10,
            bg_color: [0.0, 0.0, 0.0, 0.0],
            canvas_width: None,
            canvas_height: None,
            coords_labelled: false,
        }
    }
}

impl GridConfigBuilder {
    pub fn border(mut self, border: usize) -> Self {
        self.border = border;
        self
    }

    pub fn bg_color(mut self, bg_color: Color) -> Self {
        self.bg_color = bg_color;
        self
    }

    pub fn canvas_width(mut self, canvas_width: usize) -> Self {
        self.canvas_width = Some(canvas_width);
        self
    }

    pub fn canvas_height(mut self, canvas_height: usize) -> Self {
        self.canvas_height = Some(canvas_height);
        self
    }

    pub fn coords_labelled(mut self, labelled: bool) -> Self {
        self.coords_labelled = labelled;
        self
    }

    pub fn build(self) -> Option<GridConfig> {
        if self.canvas_height.is_none() || self.canvas_width.is_none() {
            return None;
        }
        Some(GridConfig {
            border: self.border,
            bg_color: self.bg_color,
            canvas_width: self.canvas_width.unwrap(),
            canvas_height: self.canvas_height.unwrap(),
            coords_labelled: self.coords_labelled,
        })
    }
}

#[derive(Copy, Clone, Debug)]
pub struct GridConfig {
    /// The number of pixels around the edge to keep empty
    border: usize,
    /// Background color of canvas.
    bg_color: Color,
    /// The total width of the canvas in pixels.
    canvas_width: usize,
    /// The total height of the canvas in pixels.
    canvas_height: usize,
    /// Should hexagons be labled with their coordinates?
    coords_labelled: bool,
}

impl GridConfig {
    pub fn builder() -> GridConfigBuilder {
        GridConfigBuilder::default()
    }
}

#[derive(Clone)]
pub struct Grid {
    config: GridConfig,
    grid_type: GridType,
    hexes: HashMap<HexCoordinate<i32>, Hexagon>,
    /// The distance from the center to the hexagon's outer circle.
    hex_size: f64,
}

impl Grid {
    pub fn get(&self, coord: HexCoordinate<i32>) -> Option<&Hexagon> {
        self.hexes.get(&coord)
    }

    pub fn set(&mut self, coord: HexCoordinate<i32>, value: Hexagon) {
        _ = self.hexes.insert(coord, value);
    }

    pub fn new(config: GridConfig, grid_type: GridType) -> Self {
        let coords = grid_type.coords();
        let hex_size = grid_type.hex_size(config.border, config.canvas_width, config.canvas_height);

        // TODO derive this from input values
        let coordV = coords.into_iter().map(|c| {
            (
                c,
                Hexagon {
                    color: [0.6, 0.8, 0.7, 0.7],
                    is_obstacle: false,
                    border: Some(Border {
                        color: [1.0, 1.0, 1.0, 1.0],
                        width: 2.0,
                    }),
                    label: None,
                },
            )
        });

        Grid {
            config,
            grid_type,
            hexes: HashMap::from_iter(coordV),
            hex_size,
        }
    }

    pub fn to_pixel(&self, coord: HexCoordinate<i32>) -> Point {
        let sqrt3 = 3f64.sqrt();
        let q = coord.q() as f64;
        let r = coord.r() as f64;

        let x = 1.5 * q * self.hex_size;
        let y = sqrt3 * (r + q / 2.0) * self.hex_size;

        let top_gap = match self.grid_type {
            GridType::Hexagon { size } if size % 2 == 1 => sqrt3 / 2.0 * self.hex_size,
            _ => 0.0,
        };

        let border = self.config.border as f64;
        Point {
            x: x + border + self.hex_size,
            y: y - top_gap + border + sqrt3 / 2.0 * self.hex_size,
        }
    }

    pub fn draw<C, G>(&self, c: Context, cache: &mut C, g: &mut G) -> Option<()>
    where
        C: character::CharacterCache,
        G: Graphics<Texture = <C as character::CharacterCache>::Texture>,
    {
        graphics::clear(self.config.bg_color, g);
        self.hexes.iter().for_each(|(coord, hex)| {
            let center = self.to_pixel(*coord);
            let corners =
                [0, 1, 2, 3, 4, 5].map(|p| flat_hex_corner(center, self.hex_size, p).to_array());
            polygon(hex.color, &corners, c.transform, g);
            if let Some(b) = &hex.border {
                for i in 0..6 {
                    let [x1, y1] = corners[i];
                    let [x2, y2] = corners[(i + 1) % 6];
                    line(b.color, b.width, [x1, y1, x2, y2], c.transform, g);
                }
            }

            if self.config.coords_labelled {
                let (x, y) = to_cartesian(*coord);
                // TODO config text color
                text(
                    [0.0, 0.0, 0.0, 1.0],
                    (self.hex_size / 3.0).round() as u32,
                    &format!("({},{})", x, y),
                    cache,
                    c.transform.trans(center.x - self.hex_size / 2.0, center.y),
                    g,
                )
                .ok();
            }
            // TODO if borders draw those?
            // TODO maybe section out the hex into sections that would take labels?
            // Label borders?
            // TODO all the custom hex stuff
        });
        Some(())
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_coords() {
        let grid_t = GridType::Rectangle {
            width: 5,
            height: 3,
        };

        let mut expected = vec![
            HexCoordinate::new(0, 0),
            HexCoordinate::new(0, 1),
            HexCoordinate::new(0, 2),
            HexCoordinate::new(1, 0),
            HexCoordinate::new(1, 1),
            HexCoordinate::new(1, 2),
            HexCoordinate::new(2, -1),
            HexCoordinate::new(2, 0),
            HexCoordinate::new(2, 1),
            HexCoordinate::new(3, -1),
            HexCoordinate::new(3, 0),
            HexCoordinate::new(3, 1),
            HexCoordinate::new(4, -2),
            HexCoordinate::new(4, -1),
            HexCoordinate::new(4, 0),
        ];
        expected.sort();
        let mut got = grid_t.coords();
        got.sort();

        assert_eq!(got, expected);
    }
}
