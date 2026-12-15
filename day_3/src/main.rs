use std::collections::HashMap;
use std::fs::read_to_string;

struct Board {
    board: Vec<String>,
    max_i: usize,
    max_j: usize,
}
impl Board {
    fn get(&self, i: usize, j: usize) -> char {
        let return_str: Vec<char> = self.board[i].chars().collect();
        return return_str[j];
    }
    fn check_square(&self, i: usize, j: usize, size: i32) -> bool {
        // check if tree exists at points that make a square
    }
}

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

fn part_1() {
    println!("part 1");
    let lines = read_lines("../input.txt");
    println!("{}", lines.len());
    println!("{}", lines[0].len());
}

fn part_2() {
    println!("part 2");
}

fn main() {
    // part_1
    part_1();
    // part 2
    part_2();
}
