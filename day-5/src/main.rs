use std::fs;

fn main() {
    let list = fs::read_to_string("list.txt")
        .expect("Should have been able to read list.txt");

    println!("Fresh: {}", count_fresh(list));
}

fn count_fresh(list: String) -> u64 {
    let mut count: u64 = 0;
    let split = list.split("\n\n").collect::<Vec<&str>>();

    let ranges = split[0]
        .lines()
        .map(|r| {
            r.split("-")
                .map(|n| n.parse::<u64>().unwrap())
                .collect::<Vec<u64>>()
        }).collect::<Vec<Vec<u64>>>();
    let ingredients = split[1].lines().map(|n| n.parse().unwrap()).collect::<Vec<u64>>();

    for ingredient in ingredients {
        for r in &ranges {
            if ingredient >= r[0] && ingredient <= r[1] {
                count += 1;
                break;
            }
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_fresh() {
        let list: String = String::from("3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32");
        assert_eq!(count_fresh(list), 3);
    }
}