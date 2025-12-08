use std::fs;
use std::cmp;

fn main() {
    let rolls = fs::read_to_string("rolls.txt")
        .expect("Should have been able to read rolls.txt");

    println!("Accessible Rolls: {}", count_accessible_rolls(rolls));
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

fn count_accessible_rolls(rolls: String) -> u32
{
    let stack: Vec<Vec<char>> = rolls.lines().map(|line| line.chars().collect()).collect();
    let mut count: u32 = 0;

    for i in 0..stack.len() {
        for j in 0..stack[i].len() {
            if stack[i][j] == '@' && roll_accessible(i, j, &stack) {
                count += 1;
            }
        }
    }

    roll_accessible(0, 0, &stack);

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let rolls = String::from("..@@.@@@@.\n@@@.@.@.@@\n@@@@@.@.@@\n@.@@@@..@.\n@@.@@@@.@@\n.@@@@@@@.@\n.@.@.@.@@@\n@.@@@.@@@@\n.@@@@@@@@.\n@.@.@@@.@.");
        assert_eq!(count_accessible_rolls(rolls), 13);
    }
}
