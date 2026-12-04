use std::collections::HashSet;

#[derive(Clone, Copy)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl From<&str> for Button {
    fn from(token: &str) -> Self {
        let token = token.trim_matches(['[', ']']);
        if token == "oct" {
            Self::Octal
        } else if token == "bksp" {
            Self::Backspace
        } else if let Some(factor) = token.strip_prefix('*') {
            Self::Multiply(factor.parse().unwrap())
        } else if let Some(divisor) = token.strip_prefix('/') {
            Self::Divide(divisor.parse().unwrap())
        } else if let Some((from, to)) = token.split_once("->") {
            Self::Replace(from.parse().unwrap(), to.parse().unwrap())
        } else {
            Self::Append(token.parse().unwrap())
        }
    }
}

impl Button {
    fn apply(self, value: u64) -> u64 {
        match self {
            Self::Append(digits) => {
                let width = 10_u64.pow(digits.checked_ilog10().map_or(1, |log| log + 1));
                value * width + digits
            }
            Self::Multiply(factor) => value * factor,
            Self::Divide(divisor) => value / divisor,
            Self::Replace(from, to) => {
                // Surely there's a better way?
                let (from, to) = (char::from(b'0' + from), char::from(b'0' + to));
                value
                    .to_string()
                    .chars()
                    .map(|c| if c == from { to } else { c })
                    .collect::<String>()
                    .parse()
                    .unwrap()
            }
            Self::Octal => format!("{value:o}").parse().unwrap(),
            Self::Backspace => value / 10,
        }
    }
}

struct Microwave {
    buttons: Vec<Button>,
}

impl From<&str> for Microwave {
    fn from(input: &str) -> Self {
        let buttons = input.split_whitespace().map(Button::from).collect();
        Self { buttons }
    }
}

impl Microwave {
    fn reachable(&self, max_presses: u64) -> HashSet<u64> {
        let mut values = HashSet::new();
        let mut frontier = vec![0];
        for _ in 0..max_presses {
            let mut next = Vec::new();
            for &value in &frontier {
                for &button in &self.buttons {
                    let reached = button.apply(value);
                    if values.insert(reached) {
                        next.push(reached);
                    }
                }
            }
            frontier = next;
        }
        values
    }
}

#[must_use]
pub fn solve(input: &str) -> u64 {
    let max_presses = 3;
    Microwave::from(input).reachable(max_presses).iter().sum()
}
