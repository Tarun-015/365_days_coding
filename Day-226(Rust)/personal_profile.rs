use std::io;

fn main() {
    let mut name = String::new();
    let mut age = String::new();
    let mut height = String::new();
    let mut student = String::new();

    println!("Enter your name:");
    io::stdin()
        .read_line(&mut name)
        .expect("Input error");

    println!("Enter your age:");
    io::stdin()
        .read_line(&mut age)
        .expect("Input error");

    println!("Enter your height in cm:");
    io::stdin()
        .read_line(&mut height)
        .expect("Input error");

    println!("Are you a student? (yes/no)");
    io::stdin()
        .read_line(&mut student)
        .expect("Input error");

    let age: u32 = age.trim().parse().expect("Invalid age");
    let height: f64 = height.trim().parse().expect("Invalid height");

    let student_status = student.trim().to_lowercase() == "yes";

    println!("\n========== PERSONAL PROFILE ==========");
    println!("Name: {}", name.trim());
    println!("Age: {} years", age);
    println!("Height: {:.2} cm", height);
    println!("Student: {}", student_status);
    println!("======================================");
}