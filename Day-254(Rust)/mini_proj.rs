struct Student {
    name: String,
    marks: f64,
}

fn average<T: Copy + Into<f64>>(values: &[T]) -> f64 {
    let total: f64 = values.iter().map(|&v| v.into()).sum();
    total / values.len() as f64
}

fn grade(marks: f64) -> char {
    match marks {
        m if m >= 90.0 => 'A',
        m if m >= 75.0 => 'B',
        m if m >= 60.0 => 'C',
        m if m >= 40.0 => 'D',
        _ => 'F',
    }
}

fn filter_students<'a, F>(students: &'a [Student], condition: F) -> Vec<&'a Student>
where
    F: Fn(&Student) -> bool,
{
    students.iter().filter(|s| condition(s)).collect()
}

fn top_student<'a>(students: &'a [Student]) -> Option<&'a Student> {
    students
        .iter()
        .max_by(|a, b| a.marks.partial_cmp(&b.marks).unwrap())
}

fn main() {
    let students = vec![
        Student { name: String::from("Tarun"), marks: 91.0 },
        Student { name: String::from("Aman"), marks: 74.5 },
        Student { name: String::from("Riya"), marks: 82.0 },
        Student { name: String::from("Kabir"), marks: 38.0 },
        Student { name: String::from("Neha"), marks: 66.0 },
    ];

    let marks: Vec<f64> = students.iter().map(|s| s.marks).collect();

    println!("===== GRADE REPORT =====");
    for s in &students {
        println!("{:<6} {:>5.1}  {}", s.name, s.marks, grade(s.marks));
    }

    println!("\nClass average: {:.2}", average(&marks));
    println!("Average of integer scores: {:.2}", average(&[7u8, 8, 9]));

    if let Some(best) = top_student(&students) {
        println!("Top student: {} ({})", best.name, best.marks);
    }

    let pass_mark = 40.0;
    let failed = filter_students(&students, |s| s.marks < pass_mark);
    let distinction = filter_students(&students, |s| s.marks >= 80.0);

    println!("Failed: {:?}", failed.iter().map(|s| &s.name).collect::<Vec<_>>());
    println!("Distinction: {:?}", distinction.iter().map(|s| &s.name).collect::<Vec<_>>());
}
