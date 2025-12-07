use std::fs;

fn main() {
    let range_list = fs::read_to_string("ranges.txt")
        .expect("Should have been able to read ranges.txt");

    let mut total_1:u64 = 0;
    let mut total_2:u64 = 0;
    let ranges: Vec<&str> = range_list.split(',').collect();

    for range in ranges {
        total_1 += find_invalid(range).iter().sum::<u64>();
        total_2 += find_invalid2(range).iter().sum::<u64>();
    }

    println!("{}", total_1);
    println!("{}", total_2);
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

fn chunk(bites: &[u8], size: usize) -> Vec<&[u8]> {
    let mut chunks: Vec<&[u8]> = Vec::new();
    let end = bites.len() - size;
    let mut i = 0;

    while i <= end {
        chunks.push(&bites[i..i + size]);
        i += size;
    }

    chunks
}

fn has_part_2_invalid(chunks: Vec<&[u8]>) -> bool {
    let first = chunks[0];

    for i in 1..chunks.len() {
        if chunks[i] != first {
            return false
        }
    }

    true
}

fn find_invalid2(range: &str) -> Vec<u64> {
    let mut invalid: Vec<u64> = Vec::new();
    let parts: Vec<&str> = range.split('-').collect();
    let number_range: Vec<u64> = parts.iter().map(|x| x.parse().unwrap()).collect();

    for i in number_range[0]..=number_range[1] {
        let bytes = i.to_string().into_bytes();
        let half = bytes.len() / 2;

        for j in 1..=half {
            if bytes.len() % j != 0 {
                continue;
            }

            let chunks = chunk(&bytes, j);
            assert_eq!(chunks.len(), bytes.len() / j);

            if has_part_2_invalid(chunks) {
                invalid.push(i);
                break;
            }
        }
    }

    invalid
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_range_1_1() {
        assert_eq!(find_invalid("11-22"), vec![11, 22]);
    }
    #[test]
    fn test_range_1_2() {
        assert_eq!(find_invalid("95-115"), vec![99]);
    }
    #[test]
    fn test_range_1_3() {
        assert_eq!(find_invalid("998-1012"), vec![1010]);
    }
    #[test]
    fn test_range_1_4() {
        assert_eq!(find_invalid("1188511880-1188511890"), vec![1188511885]);
    }
    #[test]
    fn test_range_1_5() {
        assert_eq!(find_invalid("222220-222224"), vec![222222]);
    }
    #[test]
    fn test_range_1_6() {
        assert_eq!(find_invalid("1698522-1698528"), vec![]);
    }
    #[test]
    fn test_range_1_7() {
        assert_eq!(find_invalid("446443-446449"), vec![446446]);
    }
    #[test]
    fn test_range_1_8() {
        assert_eq!(find_invalid("38593856-38593862"), vec![38593859]);
    }



    #[test]
    fn test_range_2_1() {
        assert_eq!(find_invalid2("11-22"), vec![11, 22]);
    }
    #[test]
    fn test_range_2_2() {
        assert_eq!(find_invalid2("95-115"), vec![99, 111]);
    }
    #[test]
    fn test_range_2_3() {
        assert_eq!(find_invalid2("998-1012"), vec![999, 1010]);
    }
    #[test]
    fn test_range_2_4() {
        assert_eq!(find_invalid2("1188511880-1188511890"), vec![1188511885]);
    }
    #[test]
    fn test_range_2_5() {
        assert_eq!(find_invalid2("222220-222224"), vec![222222]);
    }
    #[test]
    fn test_range_2_6() {
        assert_eq!(find_invalid2("1698522-1698528"), vec![]);
    }
    #[test]
    fn test_range_2_7() {
        assert_eq!(find_invalid2("446443-446449"), vec![446446]);
    }
    #[test]
    fn test_range_2_8() {
        assert_eq!(find_invalid2("38593856-38593862"), vec![38593859]);
    }
    #[test]
    fn test_range_2_9() {
        assert_eq!(find_invalid2("565653-565659"), vec![565656]);
    }
    #[test]
    fn test_range_2_10() {
        assert_eq!(find_invalid2("824824821-824824827"), vec![824824824]);
    }
    #[test]
    fn test_range_2_11() {
        assert_eq!(find_invalid2("2121212118-2121212124"), vec![2121212121]);
    }
}
