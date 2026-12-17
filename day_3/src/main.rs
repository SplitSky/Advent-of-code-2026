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

    fn check_all_squares(&self) -> i32 {
        // check square at 0,0
        let mut square_count = 0;
        for i in 0..self.max_i {
            for j in 0..self.max_j {
                let mut limits: Vec<usize> = vec![self.max_i - i, self.max_j - j];
                limits.sort();
                let max_size = limits[0] - 1;
                if max_size != 0 {
                    for s in 0..max_size - 1 {
                        if self.check_square(i, j, s) {
                            square_count += 1;
                        }
                    }
                }
            }
        }
        square_count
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
    //let lines = read_lines("../test_input.txt");
    let lines = read_lines("../input.txt");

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
