use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    let mut entries: Vec<String> = Vec::new();
    if let Ok(lines) = read_lines("../input.txt") {
        // Consumes the iterator, returns an (Optional) String
        for line in lines.map_while(Result::ok) {
            println!("{}", line);
            entries.push(line);
        }
    }

    // count the entries in entries
    entries.sort();
    let mut keys = entries.clone();
    keys.dedup();

    //let mut counts = std::collections::HashMap::new();
    //for entry in entries {
    //    *counts.entry(entry).or_insert(0) += 1;
    //}

    // use btree
    let count: BTreeMap<&u32, &String> = count.iter().map(|(k, v)| (v, k)).collect();
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
