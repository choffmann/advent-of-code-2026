use std::str::Chars;

advent_of_code::solution!(4);

struct Barcode {
    barcode: Vec<char>,
    pattern: Vec<char>,
}

impl Barcode {
    fn new(barcode: Vec<char>) -> Self {
        Self {
            barcode: barcode,
            pattern: Vec::new(),
        }
    }

    fn clear(&mut self, value: Chars<'_>) {
        self.barcode.clear();
        self.barcode.extend(value);
    }

    fn resize(&mut self, size: usize) {
        self.pattern.clear();
        self.pattern.resize(size, '?');
    }

    fn valid_width(&mut self) -> bool {
        self.barcode
            .iter()
            .zip((0..self.pattern.len()).cycle())
            .all(|(&b, p)| {
                let slot = &mut self.pattern[p];

                if *slot == '?' {
                    *slot = b;
                    true
                } else if b != '?' && *slot != b {
                    false
                } else {
                    true
                }
            })
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut barcode = Barcode::new(Vec::new());

    let result: usize = input
        .lines()
        .map(|line| {
            barcode.clear(line.chars());

            (1..=barcode.barcode.len())
                .find(|&i| {
                    barcode.resize(i);
                    barcode.valid_width()
                })
                .unwrap()
        })
        .sum();

    Some(result as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut barcode = Barcode::new(input.chars().filter(|c| !c.is_ascii_whitespace()).collect());

    let result: usize = (1..=barcode.barcode.len())
        .find(|&i| {
            barcode.resize(i);
            barcode.valid_width()
        })
        .unwrap();
    Some(result as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
