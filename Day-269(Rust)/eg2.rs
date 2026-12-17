use std::collections::BTreeMap;

fn main() {
    let mut marks = BTreeMap::new();
    marks.insert("Riya", 82);
    marks.insert("Aman", 74);
    marks.insert("Tarun", 91);
    marks.insert("Kabir", 38);

    for (name, m) in &marks {
        println!("{:<6} {}", name, m);
    }

    let first = marks.iter().next().unwrap();
    println!("First alphabetically: {:?}", first);

    let range: Vec<_> = marks.range("B".."S").collect();
    println!("Names from B to R: {:?}", range);
}
