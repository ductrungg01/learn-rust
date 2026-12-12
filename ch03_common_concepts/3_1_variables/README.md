# 3.1 Variables and Mutability

- Variables are immutable by default (E0384 when reassigning without `mut`).
- `const`: type annotation required, value computed at compile time, can only call `const fn` (like `constexpr`).
- Shadowing creates a new variable with the same name and **can change the type**. `mut` cannot change the type.
