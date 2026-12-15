mod cipher;
mod components;

pub use cipher::SaltedKey;
pub use components::{
    Description, Puzzle, PuzzleInput, PuzzleMetadata, TestCase, decrypt_all, encrypt_all, get,
    get_all, get_description, list, list_with_descriptions, list_with_inputs, list_with_tests,
    read_input, save_description, save_input,
};

/// Directory containing plaintext puzzle files
const PUZZLES_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../puzzles");

/// File extension for encrypted files
const ENC_EXTENSION: &str = "enc";

/// Directory containing encrypted puzzle files
const PUZZLES_ENC_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../puzzles.enc");
