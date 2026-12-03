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
    for (i, &(ax, ay)) in trees.iter().enumerate() {
        for &(bx, by) in trees[i + 1..].iter().filter(|&&(bx, _)| bx > ax) {
            // Every square has exactly one side that points right and down from its
            // topmost corner, so each square is counted exactly once.
            let (dx, dy) = (bx - ax, by - ay);
            let (Some(cx), Some(fx)) = (ax.checked_sub(dy), bx.checked_sub(dy)) else {
                continue;
            };
            if grid.is(cx, ay + dx, Tile::Tree) && grid.is(fx, by + dx, Tile::Tree) {
                squares += 1;
            }
        }
    }

    squares
}
