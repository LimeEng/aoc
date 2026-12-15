use brine::PuzzleId;

mod solvers;

pub fn discover_solvers() -> Vec<PuzzleId> {
    solvers::discover()
}
