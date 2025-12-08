use std::fs;

fn main() {
    let batteries = fs::read_to_string("batteries.txt")
        .expect("Should have been able to read batteries.txt");

    let mut total_part_1: u32 = 0;
    let mut total_part_2: u64 = 0;

    for bank in batteries.lines() {
        total_part_1 += get_best(bank);
        total_part_2 += get_largest(bank);
    }

    println!("Total power part 1: {}", total_part_1);
    println!("Total power part 2: {}", total_part_2);
}

fn get_best(bank_str: &str) -> u32
{
    let bank = bank_str.as_bytes();
    let first_range = &bank[0..bank.len() - 1];
    let mut first_index: usize = 0;
    let mut first_number:u8 = bank[0];

    for i in 1..first_range.len() {
        if first_range[i] > first_number {
            first_number = first_range[i];
            first_index = i;
        }
    }

    let second_range = &bank[first_index + 1..bank.len()];
    let mut second_number:u8 = bank[first_index + 1];

    for i in 1..second_range.len() {
        if second_range[i] > second_number {
            second_number = second_range[i];
        }
    }

    format!("{}{}", first_number as char, second_number as char)
        .parse::<u32>().unwrap()
}

fn get_largest(bank_str: &str) -> u64 {
    let bank = bank_str.as_bytes();
    let mut index: usize = 0;
    let mut current: u8;
    let mut number: Vec<u8> = Vec::new();

    while number.len() < 12 {
        current = bank[index];

        for i in index + 1..bank.len() - (11 - number.len()) {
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
        assert_eq!(get_best("987654321111111"), 98);
    }
    #[test]
    fn get_best_1_2() {
        assert_eq!(get_best("811111111111119"), 89);
    }
    #[test]
    fn get_best_1_3() {
        assert_eq!(get_best("234234234234278"), 78);
    }
    #[test]
    fn get_best_1_4() {
        assert_eq!(get_best("818181911112111"), 92);
    }
    #[test]
    fn get_best_1_5() {
        assert_eq!(get_best("4523243223212435313322422312211521112124312233422323212422435422241222224523333114235222142222223212"), 55);
    }
    #[test]
    fn get_best_1_6() {
        assert_eq!(get_best("46789"), 89);
    }

    #[test]
    fn get_best_2_1() {
        assert_eq!(get_largest("987654321111111"), 987654321111);
    }

    #[test]
    fn get_best_2_2() {
        assert_eq!(get_largest("811111111111119"), 811111111119);
    }

    #[test]
    fn get_best_2_3() {
        assert_eq!(get_largest("234234234234278"), 434234234278);
    }

    #[test]
    fn get_best_2_4() {
        assert_eq!(get_largest("818181911112111"), 888911112111);
    }
}
