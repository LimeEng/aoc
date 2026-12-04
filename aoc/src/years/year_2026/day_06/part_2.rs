use std::{
    collections::{HashMap, VecDeque, hash_map::Entry},
    fmt::{self, Display, Formatter},
    ops::{Add, Sub},
};

struct LightGrid {
    graph: HashMap<u64, Vec<u64>>,
}

impl From<&str> for LightGrid {
    fn from(input: &str) -> Self {
        let mut graph: HashMap<u64, Vec<u64>> = HashMap::new();
        for line in input.lines() {
            let (light, connected) = line.split_once('-').unwrap();
            let light = light.parse().unwrap();
            for other in connected.split(',').map(str::parse).map(Result::unwrap) {
                graph.entry(light).or_default().push(other);
                graph.entry(other).or_default().push(light);
            }
        }
        Self { graph }
    }
}

impl LightGrid {
    /// The four corners are the only lights with exactly two connections.
    fn corners(&self) -> Vec<u64> {
        self.graph
            .iter()
            .filter(|(_, connected)| connected.len() == 2)
            .map(|(&id, _)| id)
            .collect()
    }

    /// Breadth-first distances from `start` to every light.
    fn distances(&self, start: u64) -> HashMap<u64, u64> {
        let mut distances = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);
        while let Some(current) = queue.pop_front() {
            let distance = distances[&current] + 1;
            for &next in &self.graph[&current] {
                if let Entry::Vacant(entry) = distances.entry(next) {
                    entry.insert(distance);
                    queue.push_back(next);
                }
            }
        }
        distances
    }

    /// Recovers the grid position of every light (up to rotation and flipping)
    /// by measuring distances from two adjacent corners. Taking one corner as
    /// the origin and the other as lying on the x-axis, a light at (x, y) is
    /// x + y steps from the origin corner and (side-1-x) + y steps from the
    /// corner on the x-axis.
    fn positions(&self) -> HashMap<u64, Point> {
        let corners = self.corners();
        assert_eq!(corners.len(), 4);

        let from_origin = self.distances(corners[0]);
        let &on_x_axis = corners[1..]
            .iter()
            .min_by_key(|corner| from_origin[corner])
            .unwrap();
        let side = from_origin[&on_x_axis] + 1;
        let from_x_axis = self.distances(on_x_axis);

        self.graph
            .keys()
            .map(|&light| {
                let (d_origin, d_x) = (from_origin[&light], from_x_axis[&light]);
                let x = (d_origin + side - 1 - d_x) / 2;
                let y = d_origin - x;
                (light, Point::new(x.cast_signed(), y.cast_signed()))
            })
            .collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    fn orientations(self) -> [Self; 8] {
        let Self { x, y } = self;
        [
            Self::new(x, y),
            Self::new(x, -y),
            Self::new(-x, y),
            Self::new(-x, -y),
            Self::new(y, x),
            Self::new(y, -x),
            Self::new(-y, x),
            Self::new(-y, -x),
        ]
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Display for Point {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

/// Rotates, flips, and translates `light` so that it ends up where it belongs
/// once every `intrinsic` anchor is made to land on its `target`.
fn align(intrinsic: &[Point; 3], target: &[Point; 3], light: Point) -> Point {
    // The correct orientation is the one where all three anchors would need
    // the same translation to reach their targets.
    let (orientation, translation) = (0..8)
        .map(|i| {
            let rotated = intrinsic.map(|p| p.orientations()[i]);
            let translations: [Point; 3] = std::array::from_fn(|k| target[k] - rotated[k]);
            (i, translations)
        })
        .find(|(_, translations)| translations[1..].iter().all(|t| *t == translations[0]))
        .map(|(i, translations)| (i, translations[0]))
        .unwrap();

    light.orientations()[orientation] + translation
}

#[must_use]
pub fn solve(input: &str) -> Point {
    let grid = LightGrid::from(input);
    let light = 2026;
    let anchors = [
        (1, Point::new(47, 30)),
        (2, Point::new(29, 59)),
        (3, Point::new(56, 35)),
    ];
    let positions = grid.positions();
    let intrinsic = anchors.map(|(id, _)| positions[&id]);
    let target = anchors.map(|(_, coords)| coords);

    align(&intrinsic, &target, positions[&light])
}
