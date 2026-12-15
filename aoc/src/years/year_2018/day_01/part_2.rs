use std::collections::HashSet;

#[must_use]
pub fn solve(input: &str) -> i64 {
    let input = parse(input);
    let mut seen = HashSet::new();
    seen.insert(0);

    let mut frequency = 0;
    loop {
        for num in &input {
            frequency += num;
            if !seen.insert(frequency) {
                return frequency;
            }
        }
    }
}

fn parse(input: &str) -> Vec<i64> {
    input
        .lines()
        .map(str::trim)
        .map(str::parse)
        .map(Result::unwrap)
        .collect()
}
