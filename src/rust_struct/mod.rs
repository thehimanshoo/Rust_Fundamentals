// Rust Struct Fundamentals

// Defining a Struct
#[derive(Debug)]
#[allow(dead_code)]
struct Person {
    name: String,
    age: u8,
    is_student: bool,
    email: String,
    address: Option<String>
}

// Implementing Methods for the Struct
pub fn run() {
    let person_one = Person {
        name: String::from("John Doe"),
        age: 30,
        is_student: false,
        email: String::from("john.doe@gmail.com"),
        address: None,
    };
    println!("{:?}", person_one);
}