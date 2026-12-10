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

    fn back_tile(&self, index: usize) -> char {
        // returns the tile backwards from current one by an index offset
        let rounded_index = index % 6; // -1 -> mod 6 = 5 etc.
        self.items[rounded_index]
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

fn remove_char(input: &mut String, character: char) {
    if let Some(index) = input.find(character) {
        input.remove(index);
    }
}

fn optimal_tile(tile: &char, poss_tiles: &mut String) -> char {
    let mut q = LinkedList {
        items: vec!['r', 'o', 'y', 'g', 'b', 'v'],
        max_size: 5,
        current_index: 0,
        distance_travelled: 0,
    };
    // assign index correctly
    q.current_index = q.find_index(tile); // set current index
    let poss_tiles: Vec<char> = poss_tiles.chars().collect();

    for i in 1..q.items.len() {
        // iterate over possible tiles
        let candidate = q.back_tile(i);
        if poss_tiles.contains(&candidate) {
            // pop tile from possible tiles and return tile
            remove_char(poss_tiles, candidate);
        } else {
            // the candidates is empty
            // return instruction
        }
    }
}

fn pre_process(tiles: String, q: LinkedList) -> String {
    // takes in the available tiles and returns an optimised instruction set
    let new_instruction = "".to_string();
    for tile in tiles.chars() {}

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
    let output = "vbgyor".to_string();

    let instructions = pre_process(output, q);

    for char in instructions.chars() {
        distance_to_next(char, &mut q);
    }

    println!("distance travelled = {}", q.distance_travelled);
}

fn main() {
    // part_1
    part_1();
    // part 2
    todo!();
}
