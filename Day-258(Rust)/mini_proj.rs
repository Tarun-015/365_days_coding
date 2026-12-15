mod tasks {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub enum Priority {
        High,
        Medium,
        Low,
    }

    #[derive(Debug)]
    pub struct Task {
        pub id: u32,
        pub title: String,
        pub priority: Priority,
        pub done: bool,
    }

    pub struct TaskList {
        tasks: Vec<Task>,
        next_id: u32,
    }

    impl TaskList {
        pub fn new() -> TaskList {
            TaskList { tasks: Vec::new(), next_id: 1 }
        }

        pub fn add(&mut self, title: &str, priority: Priority) -> u32 {
            let id = self.next_id;
            self.tasks.push(Task { id, title: title.to_string(), priority, done: false });
            self.next_id += 1;
            id
        }

        pub fn complete(&mut self, id: u32) -> Result<(), String> {
            match self.tasks.iter_mut().find(|t| t.id == id) {
                Some(t) if t.done => Err(format!("task {} is already done", id)),
                Some(t) => {
                    t.done = true;
                    Ok(())
                }
                None => Err(format!("task {} not found", id)),
            }
        }

        pub fn pending(&self) -> Vec<&Task> {
            let mut list: Vec<&Task> = self.tasks.iter().filter(|t| !t.done).collect();
            list.sort_by_key(|t| (t.priority, t.id));
            list
        }

        pub fn filter<F: Fn(&Task) -> bool>(&self, condition: F) -> Vec<&Task> {
            self.tasks.iter().filter(|t| condition(t)).collect()
        }

        pub fn all(&self) -> &[Task] {
            &self.tasks
        }
    }
}

use std::cell::RefCell;
use std::rc::Rc;
use tasks::{Priority, TaskList};

fn summary(list: &TaskList) {
    let total = list.all().len();
    let done = list.all().iter().filter(|t| t.done).count();
    println!("\nTotal: {}  Done: {}  Pending: {}", total, done, total - done);
}

fn main() {
    let shared = Rc::new(RefCell::new(TaskList::new()));

    let tarun = Rc::clone(&shared);
    let aman = Rc::clone(&shared);

    tarun.borrow_mut().add("Finish Day 258 project", Priority::High);
    tarun.borrow_mut().add("Read about lifetimes", Priority::Low);
    aman.borrow_mut().add("Review pull request", Priority::Medium);
    aman.borrow_mut().add("Fix failing test", Priority::High);

    println!("Complete task 4: {:?}", aman.borrow_mut().complete(4));
    println!("Complete task 4 again: {:?}", tarun.borrow_mut().complete(4));
    println!("Complete task 9: {:?}", tarun.borrow_mut().complete(9));

    println!("\n===== PENDING (by priority) =====");
    for t in shared.borrow().pending() {
        println!("[{:?}] #{} {}", t.priority, t.id, t.title);
    }

    let list = shared.borrow();
    let high = list.filter(|t| t.priority == Priority::High);
    println!("\nHigh-priority tasks: {:?}", high.iter().map(|t| &t.title).collect::<Vec<_>>());

    summary(&list);
    println!("Owners of the list: {}", Rc::strong_count(&shared));
}
