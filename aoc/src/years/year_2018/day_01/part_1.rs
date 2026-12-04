#[must_use]
pub fn solve(input: &str) -> i64 {
    parse(input).iter().sum()
}

fn parse(input: &str) -> Vec<i64> {
    input
        .lines()
        .map(str::trim)
        .map(str::parse)
        .map(Result::unwrap)
        .collect()
}
