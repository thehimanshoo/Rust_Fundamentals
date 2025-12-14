// Rust Functions Fundamentals

// Simple Function without Parameters
fn say_hello() {
    println!("Hello, World!");
}

// Function with Parameter
fn greet(name: &str) {
    println!("Hello, {}!", name)
}

// Function with Return Value
fn add(a: i32, b: i32) -> i32 {
    let sum = a + b;
    sum
}

// Function with Explicit return
fn multiply(a: i32, b: i32) -> i32 {
    return a * b;
}

// Function Returning Multiple Values (Tuple)
fn calculate(a: i32, b: i32) -> (i32, i32) {
    let sum :i32 = a + b;
    let product :i32 = a * b;
    (sum, product)
}

// Function with Mutable Parameters
fn increment(value: &mut i32) {
    *value += 1;
}

// This function module is for exporting function-related examples to main.rs
pub fn functions() {
    greet("John");
    say_hello();
    println!("Function returning value: {}", add(5, 10));
    println!("Function with explicit return: {}", multiply(4, 6));
    let (sum, product) = calculate(3, 7);
    println!("Function returning Tuple:--> Sum: {}, Product: {}", sum, product); 

    let mut_num :i32 = 10;
    let mut mutable_value = mut_num;

    increment(&mut mutable_value);
    println!("Function with mutable parameter: {}", mutable_value);

}