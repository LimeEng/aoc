struct Barcode {
    instructions: Vec<Instruction>,
}

impl From<&str> for Barcode {
    fn from(code: &str) -> Self {
        let instructions = code.bytes().map(Instruction::from).collect();
        Self { instructions }
    }
}

impl Barcode {
    fn shortest_repeat_length(&self) -> usize {
        (1..=self.instructions.len())
            .find(|&length| self.fits_repeat_length(length))
            .unwrap_or(self.instructions.len())
    }

    fn fits_repeat_length(&self, length: usize) -> bool {
        (0..length).all(|offset| {
            let mut column = self
                .instructions
                .iter()
                .skip(offset)
                .step_by(length)
                .filter(|instruction| **instruction != Instruction::Wildcard);
            match column.next() {
                Some(first) => column.all(|instruction| instruction == first),
                None => true,
            }
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Instruction {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Wildcard,
}

impl From<u8> for Instruction {
    fn from(byte: u8) -> Self {
        match byte {
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            b'?' => Self::Wildcard,
            _ => panic!("Invalid character: {byte}"),
        }
    }
}

fn parse(input: &str) -> Vec<Barcode> {
    input.lines().map(Barcode::from).collect()
}

#[must_use]
pub fn solve(input: &str) -> usize {
    parse(input)
        .iter()
        .map(Barcode::shortest_repeat_length)
        .sum()
}
