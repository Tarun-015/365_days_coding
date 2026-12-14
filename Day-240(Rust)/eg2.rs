struct User {
    username: String,
    email: String,
    active: bool,
}

fn build_user(username: String, email: String) -> User {
    User {
        username,
        email,
        active: true,
    }
}

fn main() {
    let user = build_user(String::from("tarun015"), String::from("tarun@example.com"));

    println!("{} | {} | active: {}", user.username, user.email, user.active);
}
