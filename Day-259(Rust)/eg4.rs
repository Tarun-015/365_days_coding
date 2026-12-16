fn parse_pair(s: &str) -> Option<(i32, i32)> {
    let Some((left, right)) = s.split_once(',') else {
        return None;
    };
    let (Ok(a), Ok(b)) = (left.trim().parse(), right.trim().parse()) else {
        return None;
    };
    Some((a, b))
}

fn main() {
    println!("{:?}", parse_pair("3, 4"));
    println!("{:?}", parse_pair("3 4"));

    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("Popped {}", top);
    }
}
