# 2. Programming a Guessing Game

- `let` is immutable; only `let mut` can be changed. `&mut` is a mutable reference (like `T&`); `&` is like `const T&`.
- `Result` (`Ok`/`Err`) instead of exceptions. `.expect()` **panics** on `Err` (like `checkf` in UE).
- The `rand` crate is added with `cargo add`. To call a trait's methods (`Rng`), the trait must be brought into scope with `use`.
- `match` must cover every case (E0004). `match` is an expression, so it can return a value.
- Shadowing: `let guess: u32 = guess.trim().parse()...` turns a `String` into a number.
- `loop` / `break` / `continue`. Invalid input is skipped with `Err(_) => continue`.
- `u32` rejects negative numbers; Rust doesn't silently wrap like C++.
