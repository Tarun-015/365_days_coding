enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

fn process(msg: Message) {
    match msg {
        Message::Quit => println!("Quit"),
        Message::Move { x, y } => println!("Move to ({}, {})", x, y),
        Message::Write(text) => println!("Text: {}", text),
    }
}

fn main() {
    process(Message::Move { x: 5, y: 10 });
    process(Message::Write(String::from("hello")));
    process(Message::Quit);
}
