use std::fs;
use std::cmp;

fn main() {
    let rolls = fs::read_to_string("rolls.txt")
        .expect("Should have been able to read rolls.txt");

    let stack: Vec<Vec<char>> = rolls.lines().map(|line| line.chars().collect()).collect();

    println!("Accessible Rolls: {}", count_accessible_rolls(&mut stack.clone(), false));
    println!("Rolls Removed: {}", remove_all_rolls(stack));
}

fn roll_accessible(i: usize, j:usize, stack: &Vec<Vec<char>>) -> bool {
    let mut found_neighbours = 0;
    for k in i.saturating_sub(1)..=cmp::min(i + 1, stack.len() - 1) {
        for l in j.saturating_sub(1)..=cmp::min(j + 1, stack[0].len() - 1) {

            if !(k == i && l == j) && stack[k][l] == '@' {
                found_neighbours += 1;
            }
        }
    }

    found_neighbours < 4
}

fn count_accessible_rolls(stack: &mut Vec<Vec<char>>, remove_rolls: bool) -> u16
{
    let mut count: u16 = 0;

    for i in 0..stack.len() {
        for j in 0..stack[i].len() {
            if stack[i][j] == '@' && roll_accessible(i, j, &stack) {
                count += 1;

                if remove_rolls {
                    stack[i][j] = '.';
                }
            }
        }
    }

    roll_accessible(0, 0, &stack);

    count
}

fn remove_all_rolls(mut stack: Vec<Vec<char>>) -> u16 {
    let mut count: u16 = 0;

    loop {
        let result = count_accessible_rolls(&mut stack, true);

        if result > 0 {
            count += result;
        } else {
            break;
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_accessible_rolls_test() {
        let mut rolls = String::from("..@@.@@@@.\n@@@.@.@.@@\n@@@@@.@.@@\n@.@@@@..@.\n@@.@@@@.@@\n.@@@@@@@.@\n.@.@.@.@@@\n@.@@@.@@@@\n.@@@@@@@@.\n@.@.@@@.@.")
            .lines().map(|line| line.chars().collect()).collect();
        assert_eq!(count_accessible_rolls(&mut rolls, false), 13);
    }

    #[test]
    fn count_rolls_removed_test() {
        let rolls = String::from("..@@.@@@@.\n@@@.@.@.@@\n@@@@@.@.@@\n@.@@@@..@.\n@@.@@@@.@@\n.@@@@@@@.@\n.@.@.@.@@@\n@.@@@.@@@@\n.@@@@@@@@.\n@.@.@@@.@.")
            .lines().map(|line| line.chars().collect()).collect();
        assert_eq!(remove_all_rolls(rolls), 43);
    }
}
