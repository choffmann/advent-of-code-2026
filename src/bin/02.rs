advent_of_code::solution!(2);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord)]
enum Color {
    R,
    V,
    B,
    G,
    Y,
    O,
}

impl TryFrom<char> for Color {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Color::R),
            'o' => Ok(Color::O),
            'y' => Ok(Color::Y),
            'g' => Ok(Color::G),
            'b' => Ok(Color::B),
            'v' => Ok(Color::V),
            _ => Err(String::from("no valid color").into()),
        }
    }
}

impl Color {
    fn value(&self) -> i32 {
        match *self {
            Color::R => 1,
            Color::O => 2,
            Color::Y => 3,
            Color::G => 4,
            Color::B => 5,
            Color::V => 6,
        }
    }

    fn distance(&self, to: Color) -> u64 {
        let d = (to.value() - self.value() + 6) % 6;
        if d == 0 { 6 } else { d as u64 }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut current = Color::R;
    let result = input
        .chars()
        .into_iter()
        .map(|c| Color::try_from(c).unwrap())
        .fold(0, |acc, next| {
            let d = &current.distance(next);
            current = next;
            acc + d
        });

    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut iter: Vec<_> = input.chars().map(|c| Color::try_from(c).unwrap()).collect();
    iter.sort();

    let mut current = Color::R;
    let result = iter.iter().fold(0, |acc, next| {
        let d = current.distance(*next);
        current = *next;
        acc + d
    });

    Some(result)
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
        assert_eq!(result, Some(32));
    }
}
