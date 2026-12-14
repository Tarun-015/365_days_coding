enum Direction {
    North,
    South,
    East,
    West,
}

fn describe(d: &Direction) -> &str {
    match d {
        Direction::North => "Going up",
        Direction::South => "Going down",
        Direction::East => "Going right",
        Direction::West => "Going left",
    }
}

fn main() {
    let moves = [Direction::North, Direction::East, Direction::South, Direction::West];

    for d in moves.iter() {
        println!("{}", describe(d));
    }
}
