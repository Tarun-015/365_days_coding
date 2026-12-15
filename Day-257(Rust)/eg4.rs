mod school {
    pub mod students {
        pub fn enroll(name: &str) -> String {
            format!("{} enrolled", name)
        }
    }

    pub mod reports {
        use super::students;

        pub fn welcome(name: &str) -> String {
            format!("{} -> welcome letter sent", students::enroll(name))
        }
    }
}

use school::reports;

fn main() {
    println!("{}", school::students::enroll("Aman"));
    println!("{}", reports::welcome("Riya"));
}
