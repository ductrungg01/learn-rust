# 4.2 References and Borrowing

- `&T` borrows without taking ownership (like `const T&`); `&mut T` allows mutation (like `T&`). The `&` is written at the call site too: `f(&s)`, `f(&mut s)`.
- **Rule:** at any time, EITHER many `&T` OR exactly one `&mut T`. E0499 = two `&mut`; E0502 = `&` and `&mut` mixed.
- This blocks data races and single-threaded bugs like iterator invalidation (holding `&v[0]` then `v.push()`, or pushing into a Vec while looping over it).
- **NLL:** a borrow ends at its last use, not at the closing `}`.
- Dangling references are compile errors (E0106). Return an owned value instead.
- Returning a reference into a parameter is fine (`fn f(v: &Vec<String>) -> &String`): lifetime elision ties the output to the single input.
- The borrow checker tracks struct fields separately (`&mut p.hp` + `&mut p.mana` is OK) but not array indices (`&mut a[0]` + `&mut a[1]` is E0499). Use `split_at_mut` or `get_disjoint_mut`.
