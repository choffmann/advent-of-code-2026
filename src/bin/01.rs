use std::collections::BTreeMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut map: BTreeMap<u64, u64> = BTreeMap::new();

    input.lines().for_each(|s| {
        let value: u64 = s.parse().unwrap();
        map.entry(value)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    });

    let mut i = map.iter().collect::<Vec<_>>();
    i.sort_by(|a, b| b.1.cmp(a.1));

    Some(i.iter().take(3).fold(1, |acc, e| acc * *e.0))
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut map: BTreeMap<u64, u64> = BTreeMap::new();

    input.lines().for_each(|s| {
        let value: u64 = s.parse().unwrap();
        map.entry(value)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    });

    let mut i = map.iter().collect::<Vec<_>>();
    i.sort_by(|a, b| a.1.cmp(b.1));

    Some(i.iter().take(3).fold(1, |acc, e| acc * *e.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
