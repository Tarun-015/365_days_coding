#[derive(Debug, PartialEq)]
enum Status {
    Available,
    Issued(String),
}

#[derive(Debug)]
enum LibraryError {
    NotFound,
    AlreadyIssued,
    NotIssued,
}

struct Book {
    id: u32,
    title: String,
    status: Status,
}

struct Library {
    books: Vec<Book>,
}

impl Library {
    fn new() -> Library {
        Library { books: Vec::new() }
    }

    fn add_book(&mut self, id: u32, title: &str) {
        self.books.push(Book {
            id,
            title: String::from(title),
            status: Status::Available,
        });
    }

    fn find_book(&mut self, id: u32) -> Option<&mut Book> {
        self.books.iter_mut().find(|b| b.id == id)
    }

    fn issue_book(&mut self, id: u32, student: &str) -> Result<(), LibraryError> {
        let book = self.find_book(id).ok_or(LibraryError::NotFound)?;
        if book.status != Status::Available {
            return Err(LibraryError::AlreadyIssued);
        }
        book.status = Status::Issued(String::from(student));
        Ok(())
    }

    fn return_book(&mut self, id: u32) -> Result<(), LibraryError> {
        let book = self.find_book(id).ok_or(LibraryError::NotFound)?;
        if book.status == Status::Available {
            return Err(LibraryError::NotIssued);
        }
        book.status = Status::Available;
        Ok(())
    }

    fn list_books(&self) {
        println!("\n===== LIBRARY =====");
        for b in &self.books {
            match &b.status {
                Status::Available => println!("{} - {} [Available]", b.id, b.title),
                Status::Issued(name) => println!("{} - {} [Issued to {}]", b.id, b.title, name),
            }
        }
    }
}

fn main() {
    let mut lib = Library::new();

    lib.add_book(1, "The Rust Programming Language");
    lib.add_book(2, "Hands-On Machine Learning");
    lib.add_book(3, "Clean Code");

    println!("Issue 1 to Tarun: {:?}", lib.issue_book(1, "Tarun"));
    println!("Issue 1 to Aman: {:?}", lib.issue_book(1, "Aman"));
    println!("Issue 9: {:?}", lib.issue_book(9, "Tarun"));
    println!("Return 2: {:?}", lib.return_book(2));

    lib.list_books();
}
