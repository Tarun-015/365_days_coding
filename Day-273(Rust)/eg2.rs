macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

macro_rules! max_of {
    ($a:expr) => { $a };
    ($a:expr, $($rest:expr),+) => {
        { let r = max_of!($($rest),+); if $a > r { $a } else { r } }
    };
}

fn main() {
    println!("square!(7) = {}", square!(7));
    println!("square!(2 + 3) = {}", square!(2 + 3));
    println!("max_of!(4, 19, 7, 12) = {}", max_of!(4, 19, 7, 12));
}
