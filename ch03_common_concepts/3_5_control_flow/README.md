# 3.5 Control Flow

- `if` needs no parentheses but always needs braces. The condition must be `bool`.
- `if` is an expression: `let n = if c { 5 } else { 6 };` replaces `?:`. Both branches must have the same type (E0308).
- `loop` can return a value with `break value;` (no C++ equivalent).
- Loop labels (`'outer: loop`) let `break 'outer` / `continue 'outer` target an outer loop, instead of flags or `goto` in C++.
- `while` works like C++. There is no `do-while`; use `loop` + `break`.
- `for x in a` is like `for (auto x : a)`; `for x in a.iter()` / `&a` gives references, like `const auto&`.
- There is no C-style `for (i = 0; i < n; i++)`: use ranges `0..n`, `1..=n`, `(1..4).rev()`, and `.enumerate()` for the index.
- `cargo clippy` flags a loop that never repeats (`never_loop`, denied by default).
