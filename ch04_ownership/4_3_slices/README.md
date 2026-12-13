# 4.3 The Slice Type

- A slice is a borrowed view into a contiguous part of a collection: `&str` ~ `std::string_view`, `&[T]` ~ `std::span<T>` / `TArrayView<T>`. Fat pointer (ptr + len), no copy.
- Syntax: `&s[0..5]`, `&s[6..]`, `&s[..5]`, `&s[..]`.
- Slices are borrows, so the borrow rules apply: holding `first_word(&s)` blocks `s.clear()` (E0502). Unlike `string_view`, a slice can't dangle.
- String literals are `&'static str`: they live in the binary, so returning one from a function is fine.
- Take `&str` / `&[T]` parameters, not `&String` / `&Vec<T>` (clippy `ptr_arg`): they accept owned values (via deref coercion), literals, and sub-slices.
- `String` is UTF-8 and indices are **bytes**: `s.len()` counts bytes (`"Đà Nẵng"` = 11), and slicing inside a multi-byte char panics at runtime. Use `chars()` / `char_indices()`.
- Ownership quiz takeaways (drop timing):
  - Reassigning `x = new` drops the old value immediately (nothing if `x` was moved out). Shadowing drops nothing until the end of scope.
  - Locals drop in reverse declaration order; elements and struct fields drop in forward order (C++ members: reverse).
  - `let _ = temp;` drops at the `;`; `let _ = x;` does nothing; `let _x = ...` lives to the end of scope.
  - You can't move out of `&T` / `&mut T` or out of `v[i]` (E0507): borrow, `.clone()`, or `std::mem::take` / `replace`.
  - `&T` is `Copy`; `&mut T` is not, but is implicitly reborrowed when passed to a function.
