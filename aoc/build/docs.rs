use crate::write;
use brine::storage::{get_description, list_with_descriptions};
use std::io;

pub fn generate(password: &str) -> io::Result<()> {
    println!("cargo:rerun-if-changed=../puzzles.enc");
    for id in list_with_descriptions() {
        if let Ok(description) = get_description(&id, password) {
            let filename = format!("aoc_{}_{:02}_{}.html", id.year(), id.day(), id.part());
            write(&filename, &description.description)?;
        }
    }
    Ok(())
}
