macro_rules! hashmap {
    ($($key:expr => $value:expr),* $(,)?) => {{
        let mut map = std::collections::HashMap::new();
        $( map.insert($key, $value); )*
        map
    }};
}

fn main() {
    let marks = hashmap! {
        "Tarun" => 91,
        "Aman" => 74,
        "Riya" => 82,
    };

    let mut names: Vec<_> = marks.keys().collect();
    names.sort();
    for n in names {
        println!("{} -> {}", n, marks[n]);
    }
}
