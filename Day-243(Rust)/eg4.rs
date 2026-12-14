enum TrafficLight {
    Red,
    Yellow,
    Green,
}

impl TrafficLight {
    fn wait_time(&self) -> u32 {
        match self {
            TrafficLight::Red => 60,
            TrafficLight::Yellow => 5,
            TrafficLight::Green => 45,
        }
    }
}

fn main() {
    let light = TrafficLight::Red;

    println!("Wait for {} seconds", light.wait_time());
    println!("Yellow: {} s", TrafficLight::Yellow.wait_time());
    println!("Green: {} s", TrafficLight::Green.wait_time());
}
