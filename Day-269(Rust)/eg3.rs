use std::collections::VecDeque;

fn main() {
    let mut queue = VecDeque::new();

    queue.push_back("job-1");
    queue.push_back("job-2");
    queue.push_front("urgent-job");

    while let Some(job) = queue.pop_front() {
        println!("Processing {}", job);
    }

    let mut window: VecDeque<i32> = VecDeque::new();
    for x in [5, 8, 2, 9, 4, 7].iter() {
        window.push_back(*x);
        if window.len() > 3 {
            window.pop_front();
        }
        let avg = window.iter().sum::<i32>() as f64 / window.len() as f64;
        println!("window {:?} avg {:.2}", window, avg);
    }
}
