fn age_group(age: u32) -> String {
    match age {
        child @ 0..=12 => format!("{} -> child", child),
        teen @ 13..=19 => format!("{} -> teenager", teen),
        adult @ 20..=59 => format!("{} -> adult", adult),
        senior => format!("{} -> senior", senior),
    }
}

fn main() {
    for a in [8, 16, 21, 67].iter() {
        println!("{}", age_group(*a));
    }
}
