use brine::{PuzzleId, storage::list_with_tests};

pub fn generate() -> String {
    println!("cargo:rerun-if-changed=../puzzles.enc");
    let tests = list_with_tests();
    generate_tests(&tests)
}

fn generate_tests(tests: &[PuzzleId]) -> String {
    tests
        .iter()
        .map(|puzzle| {
            format!(
                "#[test]\nfn puzzle_{}_{:02}_{:02}() {{ super::run_test({}, {}, {}); }}",
                puzzle.year(),
                puzzle.day(),
                puzzle.part(),
                puzzle.year(),
                puzzle.day(),
                puzzle.part()
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
