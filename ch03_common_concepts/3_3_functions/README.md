# 3.3 Functions

- Parameter types are required. No overloading and no default arguments, unlike C++.
- **Statements** (`let ...;`) don't produce a value; **expressions** (`x + 1`, `{ }`, `if`, `match`, function calls) do. Assignment returns `()`, so `x = y = 6` doesn't work.
- The return value is the function's final expression (no `;`). `return` is only for returning early.
- Adding `;` to the last line makes the function return `()` → E0308 "remove this semicolon". In a block `let y = { ...; }`, `y` becomes `()`.
- Unused functions trigger the `dead_code` warning.
