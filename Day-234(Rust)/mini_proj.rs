use std::io;

fn get_input(message: &str) -> String {
    let mut input = String::new();

    println!("{}", message);

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

fn calculate_average(m1: f64, m2: f64, m3: f64) -> f64 {
    (m1 + m2 + m3) / 3.0
}

fn get_grade(average: f64) -> &'static str {
    if average >= 90.0 {
        "A"
    } else if average >= 75.0 {
        "B"
    } else if average >= 60.0 {
        "C"
    } else if average >= 40.0 {
        "D"
    } else {
        "Fail"
    }
}

fn display_report(name: &str, age: u32, average: f64, grade: &str) {
    println!("\n========== STUDENT REPORT ==========");
    println!("Name: {}", name);
    println!("Age: {}", age);
    println!("Average Marks: {:.2}", average);
    println!("Grade: {}", grade);
    println!("====================================");
}

fn main() {
    println!("===== STUDENT MANAGEMENT SYSTEM =====");

    let name = get_input("Enter student name:");

    let age: u32 = get_input("Enter student age:")
        .parse()
        .expect("Invalid age");

    let m1: f64 = get_input("Enter subject 1 marks:")
        .parse()
        .expect("Invalid marks");

    let m2: f64 = get_input("Enter subject 2 marks:")
        .parse()
        .expect("Invalid marks");

    let m3: f64 = get_input("Enter subject 3 marks:")
        .parse()
        .expect("Invalid marks");

    let average = calculate_average(m1, m2, m3);

    let grade = get_grade(average);

    display_report(&name, age, average, grade);
}