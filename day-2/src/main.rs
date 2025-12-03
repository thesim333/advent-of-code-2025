use std::fs;

fn main() {
    let range_list = fs::read_to_string("ranges.txt")
        .expect("Should have been able to read ranges.txt");

    let mut total:u64 = 0;
    let ranges: Vec<&str> = range_list.split(',').collect();

    for range in ranges {
        total += find_invalid(range).iter().sum::<u64>();
    }

    println!("{}", total);
}

fn find_invalid(range: &str) -> Vec<u64> {
    let mut invalid: Vec<u64> = Vec::new();
    let parts: Vec<u64> = range.split('-').map(|x| x.parse().unwrap()).collect();

    for i in parts[0]..=parts[1] {
        let as_str = i.to_string();
        let half = as_str.len() / 2;

        if as_str[0..half] == as_str[half..] {
            invalid.push(i);
        }
    }

    invalid
}

#[cfg(test)]
mod tests {
    use crate::find_invalid;

    #[test]
    fn test_range_1() {
        assert_eq!(find_invalid("11-22"), vec![11, 22]);
    }
    #[test]
    fn test_range_2() {
        assert_eq!(find_invalid("95-115"), vec![99]);
    }
    #[test]
    fn test_range_3() {
        assert_eq!(find_invalid("998-1012"), vec![1010]);
    }
    #[test]
    fn test_range_4() {
        assert_eq!(find_invalid("1188511880-1188511890"), vec![1188511885]);
    }
    #[test]
    fn test_range_5() {
        assert_eq!(find_invalid("222220-222224"), vec![222222]);
    }
    #[test]
    fn test_range_6() {
        assert_eq!(find_invalid("1698522-1698528"), vec![]);
    }
    #[test]
    fn test_range_7() {
        assert_eq!(find_invalid("446443-446449"), vec![446446]);
    }
    #[test]
    fn test_range_8() {
        assert_eq!(find_invalid("38593856-38593862"), vec![38593859]);
    }
}