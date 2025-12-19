use std::cmp::{max, min};
use std::fs;

fn main() {
    let list = fs::read_to_string("list.txt")
        .expect("Should have been able to read list.txt");

    let split = list.split("\n\n").collect::<Vec<&str>>();

    let ranges = &(split[0]
        .lines()
        .map(|r| {
            r.split("-")
                .map(|n| n.parse::<u64>().unwrap())
                .collect::<Vec<u64>>()
        }).collect::<Vec<Vec<u64>>>());
    let ingredients = split[1].lines().map(|n| n.parse().unwrap()).collect::<Vec<u64>>();

    println!("Fresh Count: {}", count_fresh(ranges, ingredients));
    println!("Fresh Value Count: {}", count_fresh_values(ranges));
}

fn count_fresh(ranges: &Vec<Vec<u64>>, ingredients: Vec<u64>) -> u16 {
    let mut count: u16 = 0;

    for ingredient in ingredients {
        for r in ranges {
            if ingredient >= r[0] && ingredient <= r[1] {
                count += 1;
                break;
            }
        }
    }

    count
}

fn merge(ranges: &Vec<Vec<u64>>) -> Option<Vec<Vec<u64>>> {
    let mut non_overlapping: Vec<Vec<u64>> = Vec::new();
    non_overlapping.push(ranges[0].clone());
    let mut changed: bool = false;

    for i in 1..ranges.len() {
        let mut intersects = false;
        let mut j = 0;

        while !intersects && j < non_overlapping.len() {
            if !(ranges[i][1] < non_overlapping[j][0] || non_overlapping[j][1] < ranges[i][0]) {
                non_overlapping[j][0] = min(non_overlapping[j][0], ranges[i][0]);
                non_overlapping[j][1] = max(non_overlapping[j][1], ranges[i][1]);
                intersects = true;
                changed = true;
                break;
            }

            j += 1;
        }

        if !intersects {
            non_overlapping.push(ranges[i].clone());
        }
    }

    if changed {
        Some(non_overlapping)
    } else {
        None
    }
}

fn count_fresh_values(ranges: &Vec<Vec<u64>>) -> u64 {
    let mut _ranges = ranges.clone();

    loop {
        if let Some(new_ranges) = merge(&_ranges) {
            _ranges = new_ranges;
        } else {
           return  _ranges.iter().map(|x| x[1] - x[0] + 1).sum()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_ranges() -> Vec<Vec<u64>> {
        Vec::from([Vec::from([3, 5]), Vec::from([10, 14]), Vec::from([16, 20]), Vec::from([12, 18])])
    }

    #[test]
    fn test_count_fresh() {
        let ranges: Vec<Vec<u64>> = get_ranges();
        let ingredients: Vec<u64> = Vec::from([1, 5, 8, 11, 17, 32]);
        assert_eq!(count_fresh(&ranges, ingredients), 3);
    }

    #[test]
    fn test_count_fresh_values() {
        let ranges: Vec<Vec<u64>> = get_ranges();
        assert_eq!(count_fresh_values(&ranges), 14);
    }
}