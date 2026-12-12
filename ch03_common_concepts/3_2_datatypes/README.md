# 3.2 Data Types

- No implicit conversions, not even between numeric types; cast with `as`.
- Integer overflow: panics in debug builds, wraps in release. Choose the behavior explicitly with `wrapping_*`, `checked_*` (returns `Option`), `overflowing_*`, `saturating_*`.
- Floats `f32`/`f64` (default `f64`). Calling a method on a float literal of unknown type is error E0689. Dividing a float by 0 gives `inf`/`NaN` instead of panicking.
- `char` is a 4-byte Unicode scalar value. `bool` doesn't convert from numbers.
- Tuple `(i32, f64, u8)`: destructure with `let (x, y, z) = tup;`, access with `tup.0`, print with `{:?}`. `()` is the unit type (like `void`).
  Rust may reorder fields to reduce padding: this tuple is 16 bytes, while the equivalent C++ struct is 24 bytes (`#[repr(C)]` keeps C layout).
- Array `[i32; 5]` (like `std::array`); `[0; 5]` repeats a value. Out-of-bounds access panics instead of being UB; `a.get(i)` returns `Option`.
- `&str` is a fat pointer (pointer + length = 16 bytes), like `std::string_view`.
- Each demo lives in its own function, called from `main`. No forward declarations needed, unlike C++.
