trait Notifier {
    fn send(&self, msg: &str);
}

struct Email(String);
struct Sms(String);

impl Notifier for Email {
    fn send(&self, msg: &str) {
        println!("Email to {}: {}", self.0, msg);
    }
}

impl Notifier for Sms {
    fn send(&self, msg: &str) {
        println!("SMS to {}: {}", self.0, msg);
    }
}

fn broadcast(channels: &[&dyn Notifier], msg: &str) {
    for c in channels {
        c.send(msg);
    }
}

fn main() {
    let e = Email(String::from("tarun@example.com"));
    let s = Sms(String::from("+91-90000-00000"));

    broadcast(&[&e, &s], "Your model finished training");
}
