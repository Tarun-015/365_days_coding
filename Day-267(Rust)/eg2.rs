use std::thread;

fn main() {
    let data: Vec<u64> = (1..=1_000_000).collect();
    let chunks: Vec<Vec<u64>> = data.chunks(250_000).map(|c| c.to_vec()).collect();

    let handles: Vec<_> = chunks
        .into_iter()
        .enumerate()
        .map(|(i, chunk)| {
            thread::spawn(move || {
                let s: u64 = chunk.iter().sum();
                println!("thread {} partial sum = {}", i, s);
                s
            })
        })
        .collect();

    let total: u64 = handles.into_iter().map(|h| h.join().unwrap()).sum();
    println!("Total = {}", total);
}
