fn main() {
    demo_if();
    demo_loop();
    demo_while();
    demo_for();
}

fn demo_if() {
    let x = 5;
    if x < 5 {
        println!("x is less than 5");
    } else if x == 5 {
        println!("x is equal to 5");
    } else {
        println!("x is greater than 5");
    }

    let condition = true;
    let number = if condition { 5 } else { 6 }; // No ?: operator in Rust, but this is a ternary-like expression
    println!("The value of number is: {}", number);
}

fn demo_loop() {
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 10 {
            break count * 2; // Breaks the loop and returns a value
        }
    };

    println!("The result is: {}", result);

    // Loop labels: `break` exits the innermost loop, `break 'label` exits the labeled one
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break; // exits only the inner loop
            }
            if count == 2 {
                break 'counting_up; // exits the outer loop
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");
}

fn demo_while() {
    let mut number = 3;

    while number != 0 {
        println!("{}!", number);
        number -= 1;
    }

    println!("LIFTOFF!!!");
}

fn demo_for() {
    let a = [10, 20, 30, 40, 50];

    println!("Iterating over the array using a for loop:");
    for element in a {
        print!("{} ", element);
    }

    println!("\nIterating over a range using a for loop:");
    for number in (1..4).rev() {
        print!("{}! ", number);
    }

    println!("\nIterating over a range using a for loop with inclusive range:");
    for number in 1..=4 {
        print!("{}! ", number);
    }

    println!("\nIterating over the array using iter():");
    for element in a.iter() {
        print!("{} ", element);
    }

    println!("\nIterating over the array in reverse using iter().rev():");
    for element in a.iter().rev() {
        print!("{} ", element);
    }

    println!("\nIterating over the array with index using enumerate():");
    for (index, value) in a.iter().enumerate() {
        println!("the value at index {} is: {}", index, value);
    }
}
