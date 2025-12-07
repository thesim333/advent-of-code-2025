use std::fs;

fn main() {
    let batteries = fs::read_to_string("batteries.txt")
        .expect("Should have been able to read batteries.txt");

    let mut total = 0;

    for bank in batteries.lines() {
        total += get_best(bank);
    }

    println!("Total power: {}", total);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_best_1() {
        assert_eq!(get_best("987654321111111"), 98);
    }
    #[test]
    fn get_best_2() {
        assert_eq!(get_best("811111111111119"), 89);
    }
    #[test]
    fn get_best_3() {
        assert_eq!(get_best("234234234234278"), 78);
    }
    #[test]
    fn get_best_4() {
        assert_eq!(get_best("818181911112111"), 92);
    }
    #[test]
    fn get_best_5() {
        assert_eq!(get_best("4523243223212435313322422312211521112124312233422323212422435422241222224523333114235222142222223212"), 55);
    }
    #[test]
    fn get_best_6() {
        assert_eq!(get_best("46789"), 89);
    }
}
