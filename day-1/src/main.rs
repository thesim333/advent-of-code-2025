use std::fs;

fn main() {
    let instructions = fs::read_to_string("instructions.txt")
        .expect("Should have been able to read instructions.txt");

    println!("{:#?}", count_times_rotated_to_zero(50, instructions));
}

fn count_times_rotated_to_zero(initial: u16, instructions: String) -> u16 {
    let mut current: i16 = initial as i16;
    let mut counter = 0;

    for rotation in instructions.lines() {
        let direction: char = rotation.chars().nth(0).unwrap();
        let number: i16 = rotation[1..].parse().unwrap();

        match direction {
            'L' => current = (current - number) % 100,
            'R' => current = (current + number) % 100,
            _ => panic!("Unrecognized instruction: {:?}", direction),
        }

        if current == 0 {
            counter += 1;
        }

    }

    counter
}

#[cfg(test)]
mod tests {
    use super::count_times_rotated_to_zero;

    #[test]
    fn test_count_times_rotated_to_zero() {
        let instructions: String = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82".to_string();
        assert_eq!(count_times_rotated_to_zero(50, instructions), 3);
    }
}