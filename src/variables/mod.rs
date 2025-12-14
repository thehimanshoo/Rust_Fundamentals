
// Rust Variables Fundamentals
pub fn variables() {
    // Immutable variable
    let x = 5;
    println!("The value of x is : {}", x);
    // x = 6; // This line would cause a compile-time error because x is immutable

    // Mutable variable
    let mut y = 10;
    println!("The initial value of y is : {}", y);
    y = 15; // Now we can change the value of y
    println!("The updated value of y is : {}", y);
}