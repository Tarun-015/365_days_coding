fn main() {
    let names = vec!["Tarun", "Aman", "Riya"];
    let scores = vec![91, 74, 82];

    for (i, name) in names.iter().enumerate() {
        println!("{}. {}", i + 1, name);
    }

    let paired: Vec<String> = names
        .iter()
        .zip(scores.iter())
        .map(|(n, s)| format!("{}={}", n, s))
        .collect();

    println!("{:?}", paired);
}
