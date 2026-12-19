fn main() {
    let mut nums = vec![42, 7, 19, 3, 88, 19, 1];
    nums.sort();
    println!("Ascending:  {:?}", nums);

    nums.sort_unstable_by(|a, b| b.cmp(a));
    println!("Descending: {:?}", nums);

    let mut words = vec!["pear", "Apple", "banana", "cherry"];
    words.sort_by_key(|w| w.to_lowercase());
    println!("Case-insensitive: {:?}", words);
}
