# LearnRust

Exercises and notes from learning Rust with **The Rust Programming Language** ("The Rust Book"),
official online edition: https://doc.rust-lang.org/book. Notes include comparisons with C++.

Toolchain: rustc/cargo 1.100.1, Windows.

## Folder structure
One folder per chapter, `chNN_<name>`. Each lesson is a Cargo project named `<chapter>_<section>_<name>`, numbered after the book's table of contents. Each lesson has its own `README.md` with a short summary.

```
ch01_getting_started/
    1_2_hello_world/      (rustc, no Cargo)
    1_3_hello_cargo/
ch02_guessing_game/
    2_guessing_game/
ch03_common_concepts/
    3_1_variables/
    3_2_datatypes/
    3_3_functions/
    3_5_control_flow/     (3.4 Comments has no project)
ch04_ownership/
    4_1_ownership/
    4_2_references/
    4_3_slices/
```

To run a lesson, `cd` into its project folder and run `cargo run`.
