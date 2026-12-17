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
    fn check_square(&self, i: usize, j: usize, size: usize) -> bool {
        // check if tree exists at points that make a square
        if self.check(i, j) {
            if self.check(i + size, j) {
                if self.check(i, j + size) {
                    if self.check(i + size, j + size) {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn check(&self, i: usize, j: usize) -> bool {
        let value = self.get(i, j);
        value == '#'
    }

    fn check_all_squares(&self) -> u32 {
        let mut tree_count = 0;
        for i in 0..self.max_i - 1 {
            for j in 0..self.max_j - 1 {
                let mut limits: Vec<usize> = vec![self.max_i, self.max_j];
                limits.sort();
                limits.reverse();
                let max_size = limits[0];
                for size in 0..self.max_i - 1 {
                    // limit to be under len - i
                    if self.check_square(i, j, size) {
                        tree_count += 1;
                    }
                }
            }
        }

        tree_count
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
    //println!("{:?}", lines);

    let board: Board = Board {
        board: lines.clone(),
        max_i: lines.len(),
        max_j: lines[0].len(),
    };

    let count = board.check_all_squares();
    println!("tree count = {}", count);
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
