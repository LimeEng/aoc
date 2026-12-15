use std::cmp::Reverse;

#[derive(Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn index(self) -> u64 {
        match self {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        }
    }

    fn distance_to(self, destination: Self) -> u64 {
        let num_colors = 6;
        let distance = (destination.index() + num_colors - self.index()) % num_colors;
        if distance == 0 { num_colors } else { distance }
    }
}

impl TryFrom<u8> for Color {
    type Error = u8;

    fn try_from(byte: u8) -> Result<Self, Self::Error> {
        match byte {
            b'r' => Ok(Self::Red),
            b'o' => Ok(Self::Orange),
            b'y' => Ok(Self::Yellow),
            b'g' => Ok(Self::Green),
            b'b' => Ok(Self::Blue),
            b'v' => Ok(Self::Violet),
            _ => Err(byte),
        }
    }
}

fn parse(input: &str) -> Vec<Color> {
    input
        .trim()
        .bytes()
        .map(Color::try_from)
        .map(Result::unwrap)
        .collect()
}

#[must_use]
pub fn solve(input: &str) -> u64 {
    let mut program = parse(input);
    program.sort_unstable_by_key(|&color| Reverse(Color::Red.distance_to(color)));

    program
        .into_iter()
        .fold((Color::Red, 0), |(current, distance), next| {
            (next, distance + current.distance_to(next))
        })
        .1
}
