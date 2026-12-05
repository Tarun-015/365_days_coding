fn display_employee(name: &str, department: &str, salary: f64) {
    println!("\n===== EMPLOYEE DETAILS =====");
    println!("Name: {}", name);
    println!("Department: {}", department);
    println!("Salary: {:.2}", salary);
}

fn update_salary(salary: &mut f64, increment: f64) {
    *salary += increment;
}

fn update_department(department: &mut String, new_department: &str) {
    department.clear();
    department.push_str(new_department);
}

fn calculate_annual_salary(monthly_salary: f64) -> f64 {
    monthly_salary * 12.0
}

fn main() {
    let name = String::from("Tarun");
    let mut department = String::from("Data Analytics");
    let mut salary = 50000.0;

    // Immutable borrowing
    display_employee(&name, &department, salary);

    // Mutable borrowing
    update_salary(&mut salary, 5000.0);

    update_department(&mut department, "Machine Learning");

    // Calculate annual salary
    let annual_salary = calculate_annual_salary(salary);

    println!("\n===== UPDATED EMPLOYEE DETAILS =====");

    display_employee(&name, &department, salary);

    println!("Annual Salary: {:.2}", annual_salary);
}