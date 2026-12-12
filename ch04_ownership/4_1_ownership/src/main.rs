// Ownership rules
// 1. Each value in Rust has a variable that’s called its owner.
// 2. There can only be one owner at a time.
// 3. When the owner goes out of scope, the value will be dropped.

// Fast note: move vs copy depends on the `Copy` trait, not on stack vs heap.
// - Types that own heap memory (String, Vec, Box) are never Copy -> assignment MOVES them (like unique_ptr in C++).
// - Integers, floats, bool, char are Copy -> assignment copies bits.
// - Tuples and arrays are Copy only if ALL their elements are Copy:
//   (i32, f64, char) is copied, but [String; 2] lives on the stack and is still MOVED (see Q1).
// - A moved-from variable is never dropped: drop runs exactly once, at the last owner (see Q5).

//fn takes(s: String) { }          // s was moved into, dropped when function ends
fn makes_copy(n: i32) {
    let n = n + 1;
    println!("{n}");
}

fn main() {
    // let s = String::from("hi");
    // takes(s);                    // s was moved into the function and is no longer valid here
    // println!("{s}");             //❌ E0382

    let n = 5;
    makes_copy(n); // n was copied into the function and is still valid here
    println!("{n}");

    // Q1
    // let a = [String::from("x"), String::from("y")];
    // let b = a;
    // println!("{}", a.len());        //❌ E0382

    // Q2
    let t = (1, 2.5, 'c');
    let u = t;
    println!("{:?}", t);
    println!("{:?}", u);

    // Q3
    // let s = String::from("hp");
    // let r = if true { s } else { String::new() };
    // println!("{s}");                 // ❌ E0382

    // Q4
    // let s = String::from("loot");
    // for _ in 0..2 {
    //     let owned = s;               // ❌ E0382
    // }
}
