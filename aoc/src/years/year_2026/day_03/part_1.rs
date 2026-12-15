#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    Tree,
    Ground,
}

impl From<char> for Tile {
    fn from(input: char) -> Self {
        match input {
            '#' => Tile::Tree,
            '.' => Tile::Ground,
            _ => panic!("Unknown tile '{input}'"),
        }
    }
}

struct Grid {
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
}

impl Grid {
    fn parse(input: &str) -> Self {
        let rows: Vec<_> = input.trim().lines().map(str::trim).collect();

        let width = rows.first().map(|row| row.len()).unwrap_or(0);
        let height = rows.len();
        for row in &rows {
            assert_eq!(row.len(), width);
        }

        let tiles = rows
            .into_iter()
            .flat_map(str::chars)
            .map(Tile::from)
            .collect();

        Self {
            width,
            height,
            tiles,
        }
    }

    fn get(&self, x: usize, y: usize) -> Option<Tile> {
        if x < self.width && y < self.height {
            Some(self.tiles[y * self.width + x])
        } else {
            None
        }
    }

    fn is(&self, x: usize, y: usize, tile: Tile) -> bool {
        self.get(x, y) == Some(tile)
    }

    fn trees(&self) -> Vec<(usize, usize)> {
        self.tiles
            .iter()
            .enumerate()
            .filter(|(_, tile)| **tile == Tile::Tree)
            .map(|(i, _)| (i % self.width, i / self.width))
            .collect()
    }
}

#[must_use]
pub fn solve(input: &str) -> u64 {
    let grid = Grid::parse(input);
    let trees = grid.trees();

    let mut squares = 0;
    for (i, &(x1, y1)) in trees.iter().enumerate() {
        for &(x2, _) in trees[i + 1..].iter().filter(|&&(_, y2)| y2 == y1) {
            // The pair is the square's top edge, the bottom corners lie one edge-length further down.
            let bottom = y1 + (x2 - x1);
            if grid.is(x1, bottom, Tile::Tree) && grid.is(x2, bottom, Tile::Tree) {
                squares += 1;
            }
        }
    }

    squares
}
