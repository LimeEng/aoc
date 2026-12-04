use std::collections::{HashMap, VecDeque, hash_map::Entry};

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
    fn lights(&self) -> impl Iterator<Item = u64> + '_ {
        self.graph.keys().copied()
    }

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
}

#[must_use]
pub fn solve(input: &str) -> u64 {
    let grid = LightGrid::from(input);

    let corners = grid.corners();
    assert_eq!(corners.len(), 4);

    // The center is the only light equidistant from all four corners.
    let distances: Vec<_> = corners
        .iter()
        .map(|&corner| grid.distances(corner))
        .collect();
    let (first, rest) = distances.split_first().unwrap();
    grid.lights()
        .find(|id| rest.iter().all(|d| d[id] == first[id]))
        .unwrap()
}
