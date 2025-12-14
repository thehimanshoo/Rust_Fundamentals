// Rust Data Types Fundamentals

pub fn data_types() {
    // ------------------- Scalar Types (to store single value at a time) -------------------
    // Integer type
    let int: i32 = 42;
    println!("Integer: {}", int);

    // Floating-point type
    let float: f64 = 3.14;
    println!("Float: {}", float);

    // Boolean type
    let boolean: bool = true;
    println!("Boolean: {}", boolean);

    // Character type
    let characther: char = 'R';
    println!("Character: {}", characther);


    // --------------------- Compound Types (to store multiple values at a time) ---------------------
    // Tuple type
    let tuple: (i32, f64, char, &str) = (42, 3.14, 'R', "Tuple");
    println!("Tuple: {:?}", tuple);

    // Array 1D type
    let array_1d: [i32; 4] = [15, 25, 35, 45];
    println!("1D Array: {:?}", array_1d);

    // Array 2D type
    let array_2d: [[i32; 3]; 2] = [[1, 2, 3], [4, 5, 6]];
    println!("2D Array: {:?}", array_2d);

    // 3D Array type
    let array_3d: [[[i32; 2]; 3]; 3] = [
        [[1, 2], [3, 4], [5, 6]],
        [[7, 8], [9, 10], [11, 12]],
        [[13, 14], [15, 16], [17, 18]],
    ];
    println!("3D Array: {:?}", array_3d);

    // Slice type
    let slice: &[i32] = &array_1d[1..3];
    println!("Slice: {:?}", slice);


    // --------------------- Heap-Allocated Collections ---------------------
    // Vector type
    let vector: Vec<i32> = vec![100, 200, 300, 400];
    println!("Vector: {:?}", vector);

    // String type
    let string: &str = "Hello World!";
    println!("String: {}", string);

    // Box type
    let boxed_int: Box<i32> = Box::new(500);
    println!("Boxed Integer: {}", boxed_int);

    // --------------------- Enums ---------------------
    // Option type
    let some_number: Option<i32> = Some(10);
    let no_number: Option<i32> = None;
    println!("Option Some: {:?}", some_number);
    println!("Option None: {:?}", no_number);

    // Result type
    let ok_result: Result<i32, &str> = Ok(20);
    let err_result: Result<i32, &str> = Err("An error occurred");
    println!("Result Ok: {:?}", ok_result);
    println!("Result Err: {:?}", err_result);


    // --------------------- References & Pointers ---------------------
    // Immutable reference
    let num = 50;
    let ref_num: &i32 = &num;
    println!("Immutable Reference: {}", ref_num);

    // Mutable reference
    let mut mutable_num = 60;
    {
        let ref_mut_num: &mut i32 = &mut mutable_num;
        *ref_mut_num += 10; // Modify the value through the mutable reference
    }
    println!("Mutable Reference: {}", mutable_num);

    // Raw pointers
    let raw_num: i32 = 70;
    let raw_ptr: *const i32 = &raw_num as *const i32;
    unsafe {
        println!("Raw Pointer: {}", *raw_ptr);
    }

    // Mutable raw pointers
    let mut raw_mut_num: i32 = 80;
    let raw_mut_ptr: *mut i32 = &mut raw_mut_num as *mut i32;
    unsafe {
        *raw_mut_ptr += 20;
        println!("Mutable Raw Pointer: {}", *raw_mut_ptr);
    }
    println!("Final value of raw_mut_num: {}", raw_mut_num);


    // --------------------- Function & ClosuresTypes ---------------------
    // Function pointer
    fn add(a: i32, b: i32) -> i32 {
        a + b
    }
    let func_ptr: fn(i32, i32) -> i32 = add;
    let sum = func_ptr(5, 10);
    println!("Function Pointer Result: {}", sum);

    // Closure
    let closure = |x: i32, y: i32| x * y;
    let product = closure(4, 5);
    println!("Closure Result: {}", product);


    // --------------------- Oter Special Type ---------------------
    // Unit type
    let unit: () = ();
    println!("Unit Type: {:?}", unit);

    // Never type
    // The never type `!` is used for functions that never return.
    // Uncommenting the following lines will cause the program to panic.
    fn never_return() -> ! {
        panic!("This function never returns!");
    }
    never_return();

    }