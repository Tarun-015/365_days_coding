trait Container {
    type Item;
    fn get(&self, i: usize) -> Option<&Self::Item>;
    fn first(&self) -> Option<&Self::Item> {
        self.get(0)
    }
}

struct Names(Vec<String>);
struct Scores(Vec<f64>);

impl Container for Names {
    type Item = String;
    fn get(&self, i: usize) -> Option<&String> { self.0.get(i) }
}

impl Container for Scores {
    type Item = f64;
    fn get(&self, i: usize) -> Option<&f64> { self.0.get(i) }
}

fn main() {
    let n = Names(vec!["Tarun".into(), "Aman".into()]);
    let s = Scores(vec![91.5, 74.0]);

    println!("{:?} {:?}", n.first(), n.get(1));
    println!("{:?} {:?}", s.first(), s.get(5));
}
