fn main() {
    let s1 = String::from("hello");
    println!("The length of '{}' is {}.", s1, calculate_length(&s1));

    let mut s2 = String::from("hello");
    change(&mut s2);
    println!("The changed string is '{}'.", s2);

    borrow_multiples();

    // dangle();
}

// `&String` borrows the String without taking ownership (like `const std::string&`),
// so the caller can still use it after this call. Nothing is dropped when `s` goes out of scope.
fn calculate_length(s: &String) -> usize {
    s.len()
}

// `&mut String` lets the function modify the caller's value without taking ownership (like `std::string&`).
// The caller's variable must be `mut` and passed as `&mut`.
fn change(s: &mut String) {
    s.push_str(", world");
}

// Borrowing rule: at any time, EITHER many `&T` OR exactly one `&mut T`.
fn borrow_multiples() {
    let mut s = String::from("hello");
    let r1 = &mut s;
    // let r2 = &mut s;          // ❌ E0499: cannot borrow `s` as mutable more than once at a time
    // println!("{r1} {r2}");
    println!("{r1}");

    let r1 = &s;
    let r2 = &s; // ✅ many immutable borrows at once are fine
    // let r3 = &mut s;          // ❌ E0502: cannot borrow `s` as mutable because it is also borrowed as immutable
    // println!("{r1} {r2} {r3}");
    println!("{r1} {r2}"); // last use of r1 and r2 -> their borrows end here (NLL), not at the closing `}`

    let r3 = &mut s; // ✅ OK: no other borrow is still in use
    r3.push('!');
    println!("{r3}");
}

// Dangling reference demo
// fn dangle() -> &String {      // ❌ E0106: missing lifetime specifier
//     let s = String::from("hello");
//     &s                        // `s` is dropped when the function returns -> the reference would point to freed memory
// }
// Fix: return the String itself (`-> String`) to move ownership out to the caller.
