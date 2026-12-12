# 4.1 What Is Ownership?

- Rules: each value has exactly one owner; when the owner goes out of scope, the value is dropped (RAII, `drop` ~ destructor).
- `String` = `ptr`/`len`/`capacity` on the stack (24 bytes) + data on the heap, like `std::string`. `"hello"` is a `&str` baked into the binary.
- Assignment and pass-by-value **move** by default (C++ copies unless you write `std::move`).
- **Destructive move**: the moved-from variable can't be used (E0382) and its destructor never runs. No "valid but unspecified" state, no move constructors to write.
- Deep copies are explicit: `.clone()`.
- Move vs copy depends on the `Copy` trait, not stack vs heap. Tuples/arrays are `Copy` only if all elements are; `[String; 2]` is moved. A type can't be both `Copy` and `Drop`.
- The borrow checker is conservative: a move inside any `if` branch or a loop body counts, even if that path never runs (`if true`, `0..1`).
- Heap-owning types behave like `std::unique_ptr`; returning a value moves ownership out.
