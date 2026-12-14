use std::collections::HashMap;
use std::fs::read_to_string;

struct LinkedList {
    items: Vec<char>,
    max_size: usize,
    current_index: usize,
    distance_travelled: u32,
}

impl LinkedList {
    fn move_next(&mut self) -> char {
        if self.current_index + 1 > self.max_size {
            self.current_index = 0;
        } else {
            self.current_index += 1;
        }
        self.distance_travelled += 1;
        self.items[self.current_index]
    }
    fn curr_tile(&self) -> char {
        self.items[self.current_index]
    }

    fn back_tile(&self, index: i32) -> char {
        // returns the tile backwards from current one by an index offset
        let rounded_index = (index % 6).abs(); // -1 -> mod 6 = 5 etc.
        println!("rounded_index = {}", rounded_index);
        self.items[rounded_index as usize]
    }

    fn find_index(&self, tile: char) -> usize {
        // returns the index given a tile
        let tiles = self.items.clone();
        tiles.iter().position(|&r| r == tile).unwrap()
    }
}

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

fn distance_to_next(instruction: char, q: &mut LinkedList) -> u32 {
    let mut current_instruction = q.curr_tile();
    // if first tile is the same then move one
    if instruction == current_instruction {
        q.move_next();
        current_instruction = q.curr_tile();
    }
    while instruction != current_instruction {
        current_instruction = q.move_next();
    }
    q.distance_travelled
}

fn count_letters(input: &str) -> HashMap<char, usize> {
    let mut counts = HashMap::new();
    for letter in input.chars() {
        *counts.entry(letter).or_insert(0) += 1;
    }
    counts
}

fn part_1() {
    let mut q = LinkedList {
        items: vec!['r', 'o', 'y', 'g', 'b', 'v'],
        max_size: 5,
        current_index: 0,
        distance_travelled: 0,
    };

    let lines = read_lines("../input.txt");
    let output = lines[0].clone();
    //let output = "vbgyor".to_string();
    for char in output.chars() {
        distance_to_next(char, &mut q);
    }
    println!("distance travelled = {}", q.distance_travelled);
}

fn optimal_tile(tile: &char, poss_tiles: &mut HashMap<char, usize>) -> char {
    let mut q = LinkedList {
        items: vec!['r', 'o', 'y', 'g', 'b', 'v'],
        max_size: 5,
        current_index: 0,
        distance_travelled: 0,
    };
    // assign index correctly
    q.current_index = q.find_index(tile.clone()); // set current index
    let mut c: char = 'z';
    for i in 0..6 {
        c = q.back_tile(-1 * i);
        if poss_tiles.contains_key(&c) {
            if let Some(value) = poss_tiles.get_mut(&c) {
                *value = value.saturating_sub(1);
            }
            poss_tiles.retain(|_key, value| *value != 0);
            return c;
        }
    }
    c
}

fn pre_process(output: &String) -> String {
    let mut poss_tiles = count_letters(output);
    let mut new_instruction = "".to_string();
    let mut curr_tile: char = 'r';
    for thing in output.chars() {
        println!("{}", thing);
        let new_tile = optimal_tile(&curr_tile, &mut poss_tiles);
        println!(" new tile is: {}", new_tile);
        println!("the poss_tiles {:?}", poss_tiles);
        new_instruction.push(new_tile);
        curr_tile = new_tile.clone();
    }
    new_instruction
}

fn part_2() {
    let mut q = LinkedList {
        items: vec!['r', 'o', 'y', 'g', 'b', 'v'],
        max_size: 5,
        current_index: 0,
        distance_travelled: 0,
    };

    let lines = read_lines("../input.txt");
    // let output = lines[0].clone();
    let output = "rybryb".to_string();

    let instructions = pre_process(&output);
    println!("new instructions = {}", instructions);

    for char in instructions.chars() {
        distance_to_next(char, &mut q);
    }

    println!("distance travelled = {}", q.distance_travelled);
}

fn main() {
    // part_1
    part_1();
    // part 2
    part_2();
}
