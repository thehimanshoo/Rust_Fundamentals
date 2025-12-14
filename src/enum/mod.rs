// Rust Enum Fundamentals

// Defining an Enum
#[derive(Debug)]
#[allow(dead_code)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

// Implementing Methods for the Enum
pub fn run() {
    let go = Direction::Up;
    println!("{:?}", go);
}