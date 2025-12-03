use std::fs;

fn main() {
    let instructions = fs::read_to_string("instructions.txt")
        .expect("Should have been able to read instructions.txt");

    println!("Part 1: {:#?}", count_times_rotated_to_zero(50, instructions.clone()));
    println!("Part 2: {:#?}", count_times_passing_zero(50, instructions.clone()));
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

fn count_times_passing_zero(initial: u16, instructions: String) -> u16 {
    let mut current: i16 = initial as i16;
    let mut counter: u16 = 0;

    for rotation in instructions.lines() {
        let direction: char = rotation.chars().nth(0).unwrap();
        let number: i16 = rotation[1..].parse().unwrap();

        if direction == 'L' && current != 0 {
            counter += ((number + 100 - current) / 100) as u16;
        } else {
            counter += ((number + current) / 100) as u16;
        }

        match direction {
            'L' => current = (current - number).rem_euclid(100),
            'R' => current = (current + number).rem_euclid(100),
            _ => panic!("Unrecognized instruction: {:?}", direction),
        }
    }

    counter
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_times_rotated_to_zero() {
        let instructions: String = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82".to_string();
        assert_eq!(count_times_rotated_to_zero(50, instructions), 3);
    }

    #[test]
    fn test_count_times_passing_zero() {
        let instructions: String = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82".to_string();
        assert_eq!(count_times_passing_zero(50, instructions), 6);
    }
}