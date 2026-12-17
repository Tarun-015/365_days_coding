use std::collections::HashSet;

fn main() {
    let ml: HashSet<&str> = ["python", "numpy", "pytorch", "sql"].into_iter().collect();
    let web: HashSet<&str> = ["javascript", "react", "sql", "python"].into_iter().collect();

    let mut both: Vec<_> = ml.intersection(&web).collect();
    let mut all: Vec<_> = ml.union(&web).collect();
    let mut only_ml: Vec<_> = ml.difference(&web).collect();
    both.sort();
    all.sort();
    only_ml.sort();

    println!("Both: {:?}", both);
    println!("All: {:?}", all);
    println!("Only ML: {:?}", only_ml);
}
