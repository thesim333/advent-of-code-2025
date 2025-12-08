use std::fs;

fn main() {
    let batteries = fs::read_to_string("batteries.txt")
        .expect("Should have been able to read batteries.txt");

    let mut total_part_1: u64 = 0;
    let mut total_part_2: u64 = 0;

    for bank in batteries.lines() {
        total_part_1 += get_largest(bank, 2);
        total_part_2 += get_largest(bank, 12);
    }

    println!("Total power part 1: {}", total_part_1);
    println!("Total power part 2: {}", total_part_2);
}

fn get_largest(bank_str: &str, count: usize) -> u64 {
    let bank = bank_str.as_bytes();
    let mut index: usize = 0;
    let mut current: u8;
    let mut number: Vec<u8> = Vec::new();

    while number.len() < count {
        current = bank[index];

        for i in index + 1..bank.len() - (count - 1 - number.len()) {
            if bank[i] > current {
                current = bank[i];
                index = i;
            }
        }

        number.push(bank[index]);
        index += 1;
    }

    String::from_utf8(number.clone()).unwrap().parse().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_best_1_1() {
        assert_eq!(get_largest("987654321111111", 2), 98);
    }
    #[test]
    fn get_best_1_2() {
        assert_eq!(get_largest("811111111111119", 2), 89);
    }
    #[test]
    fn get_best_1_3() {
        assert_eq!(get_largest("234234234234278", 2), 78);
    }
    #[test]
    fn get_best_1_4() {
        assert_eq!(get_largest("818181911112111", 2), 92);
    }
    #[test]
    fn get_best_1_5() {
        assert_eq!(get_largest("4523243223212435313322422312211521112124312233422323212422435422241222224523333114235222142222223212", 2), 55);
    }
    #[test]
    fn get_best_1_6() {
        assert_eq!(get_largest("46789", 2), 89);
    }

    #[test]
    fn get_best_2_1() {
        assert_eq!(get_largest("987654321111111", 12), 987654321111);
    }

    #[test]
    fn get_best_2_2() {
        assert_eq!(get_largest("811111111111119", 12), 811111111119);
    }

    #[test]
    fn get_best_2_3() {
        assert_eq!(get_largest("234234234234278", 12), 434234234278);
    }

    #[test]
    fn get_best_2_4() {
        assert_eq!(get_largest("818181911112111", 12), 888911112111);
    }
}
