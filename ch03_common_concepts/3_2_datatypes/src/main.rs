// Chapter 3.2: Data Types

fn main() {
    // Scalar types: integers, floats, boolean, character
    integers_overflow();
    floats();
    operations();
    boolean();
    character();

    // Compound types: tuples, arrays
    tuples();
    arrays();
}

// ===== 1. Integers: handling overflow =====
fn integers_overflow() {
    println!("--- 1. Integers: overflow ---");

    // u8 = unsigned 8 bits, range 0..=255
    let x: u8 = 250;

    // Plain `+` that overflows:
    // - constant values (like here): compile error (`arithmetic_overflow` lint)
    // - runtime values: panic in debug build, wrap around in release build
    // let x = x + 10;

    // wrapping_*: always wrap around (two's complement). 250 + 10 -> 4
    let y = x.wrapping_add(10);
    println!("wrapping_add:    {y}");

    // checked_*: returns Option -> Some(result), or None on overflow
    match x.checked_add(10) {
        Some(value) => println!("checked_add:     {value}"),
        None => println!("checked_add:     overflow!"),
    }

    // overflowing_*: returns a tuple (wrapped result, did_overflow)
    let (y, overflowed) = x.overflowing_add(10); // (4, true)
    println!("overflowing_add: {y}, overflowed: {overflowed}");

    // `100u8` = literal 100 with type u8 (type suffix)
    let (y, overflowed) = 100u8.overflowing_add(10); // (110, false)
    println!("overflowing_add: {y}, overflowed: {overflowed}");

    // saturating_*: clamp at the type's min/max (like FMath::Clamp)
    // Game example: HP never goes above 255 or below 0
    let hp: u8 = 250;
    let healed = hp.saturating_add(10); // 255 (max of u8)
    println!("saturating_add:  {healed}");

    let hp: u8 = 3;
    let after_damage = hp.saturating_sub(5); // 0 (min of u8)
    println!("saturating_sub:  {after_damage}");
}

// ===== 2. Floating-point: f32, f64 =====
fn floats() {
    println!("--- 2. Floating-point ---");

    let a = 2.0; // f64 by default (like double in C++)
    let b: f32 = 3.0; // f32 (like float in C++)
    println!("a: {a} (f64), b: {b} (f32)");

    // Float literals need a dot:
    // let c: f64 = 2; -> E0308 (2 is an integer)

    // Same rounding issues as C++: 0.1 and 0.2 can't be stored exactly in binary floating-point
    let sum: f64 = 0.1 + 0.2;
    println!("0.1 + 0.2 = {sum}");
    println!("0.1 + 0.2 == 0.3? {}", sum == 0.3); // false

    // Compare floats with a tolerance (epsilon) instead of ==
    let nearly_equal = (sum - 0.3).abs() < f64::EPSILON;
    println!("nearly equal to 0.3? {nearly_equal}");

    // Float division by zero doesn't panic, but returns infinity or NaN
    let inf = 1.0 / 0.0; // infinity
    let nan = 0.0 / 0.0; // NaN (not a number)
    println!("1.0 / 0.0 = {inf}, 0.0 / 0.0 = {nan}");

    const INF: f64 = f64::INFINITY;
    const NAN: f64 = f64::NAN;
    println!("f64::INFINITY: {INF}, f64::NAN: {NAN}");

    // Size in bytes of float types
    println!(
        "size of f32: {} bytes, size of f64: {} bytes",
        std::mem::size_of::<f32>(),
        std::mem::size_of::<f64>()
    );
}

// ===== 3. Operations =====
fn operations() {
    println!("--- 3. Operations ---");

    let sum = 5 + 10;
    let difference = 95.5 - 4.3;
    let product = 4 * 30;
    let quotient = 56.7 / 32.2;
    let truncated = -5 / 3; // -1: integer division truncates toward zero, like C++
    let remainder = 43 % 5; // 3

    println!(
        "sum = {sum}, difference = {difference}, product = {product}, quotient = {quotient}, truncated = {truncated}, remainder = {remainder}"
    );

    let a: i32 = 5;
    let b: f64 = 2.5;
    // let c = a * b;        // ❌ E0277: cannot multiply `i32` by `f64`
    let c = a as f64 * b; // ✅ cast `a` to f64
    println!("c = {c}");
}

// ===== 4. Boolean =====
fn boolean() {
    println!("--- 4. Boolean ---");

    let is_true = true;
    let is_false: bool = false; // explicit type annotation
    println!("is_true = {is_true}, is_false = {is_false}");

    let hp = 10;
    // if hp {}         // ❌ E0308: expected `bool`, found integer

    if hp != 0 {
        println!("Player is alive");
    }
}

// ===== 5. Character =====
fn character() {
    println!("--- 5. Character ---");
    let c = 'z';
    let z: char = 'ℤ'; // Unicode character
    let heart_eyed_cat = '😻';
    let crab = '🦀'; // Rust mascot
    println!("c = {c}, z = {z}, heart_eyed_cat = {heart_eyed_cat}, crab = {crab}");
}

// ===== 6. Tuples =====
fn tuples() {
    println!("--- 6. Tuples ---");

    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tup; // destructuring
    let first = tup.0; // access by index
    let second = tup.1;
    let third = tup.2;
    println!("by index: {first}, {second}, {third}");
    println!("destructured: x = {x}, y = {y}, z = {z}");

    // Size is 16, not 13 (4 + 8 + 1): Rust may REORDER fields to reduce padding
    // (f64, i32, u8 + 3 padding). C++ keeps declaration order -> 24 bytes.
    // Use #[repr(C)] when you need C/C++-compatible layout.

    println!("size of tuple: {} bytes", std::mem::size_of_val(&tup));

    println!("print whole tuple: {:?}", tup); // must use :? (Debug), since tuple doesn't implement Display

    let knight = ("Sir Lancelot", 42u8, true); // u8: age is never negative
    println!("knight = {:?}", knight);
    let (name, age, is_alive) = knight;
    println!(
        "knight: name = {}, age = {}, is_alive = {}",
        name, age, is_alive
    );

    let empty_tuple = (); // unit type
    println!("empty_tuple = {:?}", empty_tuple);
}

// ===== 7. Arrays =====
fn arrays() {
    println!("--- 7. Arrays ---");

    let a = [1, 2, 3, 4, 5]; // type inferred: [i32; 5]
    println!("a.len = {}, a = {:?}", a.len(), a);
    println!("size of a: {} bytes", std::mem::size_of_val(&a));

    let x = a.get(10);
    println!("a.get(10) = {:?}", x);
    match x {
        Some(value) => println!("a[10] = {}", value),
        None => println!("a[10] is out of bounds"),
    }

    let months: [&str; 3] = ["January", "February", "March"];
    println!("months = {:?}", months);
    // size_of_val = size of the array itself, NOT the total length of the strings.
    // Each &str is a "fat pointer" (like std::string_view in C++):
    //   pointer (8 bytes) + length (8 bytes) = 16 bytes on 64-bit
    // 3 elements * 16 bytes = 48 bytes.
    // The text "January"... lives in the program's read-only data, not in the array.
    println!("size of months: {} bytes", std::mem::size_of_val(&months));
    println!("size of one &str: {} bytes", std::mem::size_of::<&str>());

    let zeros = [0; 5]; // array of 5 zeros
    println!("zeros = {:?}", zeros);
    println!("size of zeros: {} bytes", std::mem::size_of_val(&zeros));
}
