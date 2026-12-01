use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

fn parse(input: &str) -> Vec<u64> {
    input.lines().map(|line| line.parse().unwrap()).collect()
}

fn count(ids: Vec<u64>) -> HashMap<u64, u64> {
    ids.into_iter().fold(HashMap::new(), |mut counts, item| {
        *counts.entry(item).or_insert(0) += 1;
        counts
    })
}

#[must_use]
pub fn solve(input: &str) -> u64 {
    let top_n = 3;
    let mut heap = BinaryHeap::with_capacity(top_n + 1);

    for (id, count) in count(parse(input)) {
        heap.push(Reverse((count, id)));
        if heap.len() > top_n {
            heap.pop();
        }
    }

    heap.into_sorted_vec()
        .into_iter()
        .map(|Reverse((_, id))| id)
        .product()
}
