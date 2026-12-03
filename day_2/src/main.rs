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
}

fn main() {
    let mut q = LinkedList {
        items: vec!['r', 'o', 'v', 'g', 'b', 'v'],
        max_size: 5,
        current_index: 0,
        distance_travelled: 0,
    };
    let next_instruction = 'o';
    let mut current_instruction = 'z';
    while next_instruction != current_instruction {
        current_instruction = q.move_next();
    }
    println!("{}", q.distance_travelled);
}
