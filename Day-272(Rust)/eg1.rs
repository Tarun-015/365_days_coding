fn double(x: i32) -> i32 { x * 2 }
fn square(x: i32) -> i32 { x * x }

fn apply_all(fs: &[fn(i32) -> i32], x: i32) -> Vec<i32> {
    fs.iter().map(|f| f(x)).collect()
}

fn main() {
    let ops: [fn(i32) -> i32; 2] = [double, square];
    println!("{:?}", apply_all(&ops, 7));

    let strs: Vec<String> = vec![1, 2, 3].into_iter().map(|n: i32| n.to_string()).collect();
    println!("{:?}", strs);
}
