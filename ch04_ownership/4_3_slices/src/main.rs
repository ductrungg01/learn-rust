fn main() {
    string_slices();

    let mut s = String::from("hello world");
    let word = first_word(&s);   // borrow s
    // s.clear();                   // ❌ E0502
    // println!("{word}");

    println!("{word}");         // Last use of word -> end of borrow
    s.clear();                  // ✅ OK, since nothing borrow s

    string_literal();

    str_over_string();

let a = [1, 2, 3];
let b = a;
let mut c = a;
c[0] = 99;
println!("{:?} {:?} {:?}", a, b, c);
}

fn string_slices() {
    let s = String::from("Hello world");
    let hello: &str = &s[0..5];
    let world: &str = &s[6..11];
    let all = &s[..];

    println!("{hello} {world} {all}");
}

// ===== Part 3: string literals are &str =====
fn string_literal() {
    // A literal is a `&'static str`: a slice pointing into read-only data inside the .exe.
    // Nothing is allocated on the heap, and it lives for the whole program (`'static`).
    let s: &str = "Hello, world!";
    println!("literal: {s}, len = {} bytes", s.len()); // 13 bytes = its length

    // A literal is immutable: there is no way to push into it.
    // s.push_str("!");          // ❌ E0599: no method named `push_str` found for reference `&str`

    // To get an owned, growable string, copy it into a String (allocates on the heap).
    let mut owned = String::from(s); // or s.to_string() / s.to_owned()
    owned.push_str(" Bye!");
    println!("owned: {owned}");

    // Returning a literal from a function is fine: it never dangles, because it lives in the binary.
    println!("tag: {}", tag());
}

fn tag() -> &'static str {
    "boss"
}

// ===== Part 4: take &str, not &String =====
// `&str` accepts BOTH a String (via deref coercion) and a literal.
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}

// `&String` only accepts a String: clippy warns `ptr_arg`.
// fn first_word_bad(s: &String) -> &str { ... }

fn str_over_string() {
    let my_string = String::from("hello world");

    // All of these work with `s: &str`:
    let w1 = first_word(&my_string); // &String -> &str automatically (deref coercion)
    let w2 = first_word(&my_string[..]); // explicit slice of the whole String
    let w3 = first_word(&my_string[0..6]); // slice of part of the String
    println!("from String: {w1}, {w2}, {w3}");

    let my_literal = "hello world"; // already a &str
    let w4 = first_word(my_literal); // ✅ works directly
    let w5 = first_word(&my_literal[0..6]); // slice of a literal
    println!("from literal: {w4}, {w5}");

    // If the parameter were `&String`, the literal calls would fail:
    // first_word_bad(my_literal);   // ❌ E0308: expected `&String`, found `&str`

    // Same idea for arrays/Vec: take `&[T]` instead of `&Vec<T>`.
    let v = vec![10, 20, 30];
    let a = [1, 2, 3];
    println!("sum of vec = {}, sum of array = {}", sum(&v), sum(&a));
}

fn sum(values: &[i32]) -> i32 {
    let mut total = 0;
    for x in values {
        total += x;
    }
    total
}