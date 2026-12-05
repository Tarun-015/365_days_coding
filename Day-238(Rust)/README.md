Mini Project: Employee Record Manager

A command-line application that manages employee information and demonstrates Rust's ownership and borrowing system.

Features

Displays employee information.

Updates employee salary.

Changes employee department.

Calculates annual salary.

Uses references to access data without transferring ownership.

Functions Implemented

Function

Responsibility

display_employee()

Reads employee details

update_salary()

Updates employee salary

update_department()

Modifies department

calculate_annual_salary()

Calculates annual salary

main()

Manages employee data


Key Learnings

Every Rust value has an owner.

Ownership transfers through move semantics.

Copy types are duplicated rather than moved.

Clone creates an independent copy of owned data.

References allow access without transferring ownership.

Mutable references allow controlled modification.

Rust prevents conflicting references through compile-time checks.

The borrow checker helps prevent dangling references and memory-safety issues.