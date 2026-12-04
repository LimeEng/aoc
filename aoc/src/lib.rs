//! Advent of Code solutions and tools for managing puzzle data.

#![doc(html_logo_url = "https://cdn.github.emileng.se/repo/aoc/festive_ferris.svg")]

pub use aoc_api as api;
pub use brine::{PuzzleId, storage};

pub mod cli;
pub mod years;

include!(concat!(env!("OUT_DIR"), "/solvers.rs"));
