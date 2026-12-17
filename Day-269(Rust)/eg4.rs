use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    let mut heap = BinaryHeap::new();
    for score in [42, 97, 15, 63, 88].iter() {
        heap.push(*score);
    }
    let top3: Vec<i32> = (0..3).filter_map(|_| heap.pop()).collect();
    println!("Top 3 scores: {:?}", top3);

    let mut min_heap = BinaryHeap::new();
    for t in [30, 5, 18].iter() {
        min_heap.push(Reverse(*t));
    }
    while let Some(Reverse(t)) = min_heap.pop() {
        println!("Next task due in {} minutes", t);
    }
}
