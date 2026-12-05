advent_of_code::solution!(3);

#[derive(Debug, PartialEq)]
struct Point {
    x: usize,
    y: usize,
}

impl Point {
    fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}

struct Pairs<T> {
    items: Vec<T>,
    i: usize,
    j: usize,
}

impl<T: Clone> Iterator for Pairs<T> {
    type Item = (T, T);

    fn next(&mut self) -> Option<Self::Item> {
        if self.i >= self.items.len() || self.j >= self.items.len() {
            return None;
        }

        let pair = (self.items[self.i].clone(), self.items[self.j].clone());

        self.j += 1;

        if self.j >= self.items.len() {
            self.i += 1;
            self.j = self.i + 1;
        }

        Some(pair)
    }
}

trait IteratorPairs: Iterator + Sized {
    fn pairs(self) -> Pairs<Self::Item>
    where
        Self::Item: Clone,
    {
        Pairs {
            items: self.collect(),
            i: 0,
            j: 1,
        }
    }
}

impl<I: Iterator> IteratorPairs for I {}

pub fn part_one(input: &str) -> Option<u64> {
    let mut points: Vec<Point> = Vec::new();
    input.lines().enumerate().for_each(|(y, row)| {
        row.chars().enumerate().for_each(|(x, c)| {
            if c == '#' {
                points.push(Point::new(x, y));
            }
        });
    });

    let result = points
        .iter()
        .pairs()
        .filter(|(a, b)| a.y == b.y)
        .fold(0, |acc, (a, b)| {
            let d = b.x - a.x;
            if points
                .iter()
                .find(|&p| *p == Point::new(a.x, a.y + d))
                .is_some()
                && points
                    .iter()
                    .find(|&p| *p == Point::new(b.x, b.y + d))
                    .is_some()
            {
                return acc + 1;
            } else {
                return acc;
            };
        });

    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut points: Vec<Point> = Vec::new();
    input.lines().enumerate().for_each(|(y, row)| {
        row.chars().enumerate().for_each(|(x, c)| {
            if c == '#' {
                points.push(Point::new(x, y));
            }
        });
    });

    let result = points
        .iter()
        .pairs()
        .filter(|(a, b)| a.y == b.y || a.x < b.x)
        .fold(0, |acc, (a, b)| {
            let dx = b.x.wrapping_sub(a.x);
            let dy = a.y.wrapping_sub(b.y);
            if points
                .iter()
                .find(|&p| *p == Point::new(a.x.wrapping_add(dy), a.y.wrapping_add(dx)))
                .is_some()
                && points
                    .iter()
                    .find(|&p| *p == Point::new(b.x.wrapping_add(dy), b.y.wrapping_add(dx)))
                    .is_some()
            {
                return acc + 1;
            } else {
                return acc;
            };
        });

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(196));
    }
}
