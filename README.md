# LearnRust

Code bài tập và ghi chú khi học Rust theo sách **The Rust Programming Language** ("The Rust Book"),
bản online chính thức: https://doc.rust-lang.org/book. Ghi chú có so sánh với C++.

Toolchain: rustc/cargo 1.100.1, Windows.

## Cấu trúc thư mục
Mỗi chương một thư mục `chNN_<tên>`, mỗi bài là một project Cargo đặt tên `<chương>_<mục>_<tên>`, đánh số theo mục lục của sách.

```
ch01_getting_started/
    1_2_hello_world/      (rustc, không dùng Cargo)
    1_3_hello_cargo/
ch02_guessing_game/
    2_guessing_game/
ch03_common_concepts/
    3_1_variables/
    3_2_datatypes/
    3_3_functions/
    3_5_control_flow/     (3.4 Comments không có project riêng)
```

Chạy một bài: `cd` vào thư mục project rồi `cargo run`.

## Chương 1: Getting Started
### 1_2_hello_world
- Biên dịch trực tiếp bằng `rustc main.rs`.
- `println!` là **macro** (có dấu `!`), không phải hàm.

### 1_3_hello_cargo
- `cargo new`, `cargo build`, `cargo run`, `cargo check`.
- `Cargo.toml` khai báo project và các dependency (giống vcpkg/Conan + CMake, hoặc `.Build.cs` trong UE).

## Chương 2: Programming a Guessing Game
### 2_guessing_game
- `let` bất biến, `let mut` mới sửa được. `&mut` là tham chiếu cho phép sửa (như `T&`), `&` giống `const T&`.
- `Result` (`Ok`/`Err`) thay cho exception. `.expect()` gây **panic** khi gặp `Err` (như `checkf` trong UE).
- Crate `rand`: thêm bằng `cargo add`. Muốn gọi method của trait (`Rng`) thì phải `use` trait đó.
- `match` bắt buộc phủ hết các trường hợp (E0004). `match` là biểu thức nên trả về giá trị được.
- Shadowing: `let guess: u32 = guess.trim().parse()...` để đổi `String` thành số.
- `loop` / `break` / `continue`. Bỏ qua input sai bằng `Err(_) => continue`.
- `u32` không nhận số âm, Rust không tự wrap như C++.

## Chương 3: Common Programming Concepts
### 3_1_variables
- Biến mặc định bất biến (E0384 nếu gán lại mà không có `mut`).
- `const`: bắt buộc ghi kiểu, giá trị tính lúc biên dịch, chỉ gọi được `const fn` (như `constexpr`).
- Shadowing: tạo biến mới cùng tên, **được đổi kiểu**. `mut` thì không đổi được kiểu.

### 3_2_datatypes
- Không chuyển kiểu ngầm, kể cả giữa các kiểu số; ép kiểu bằng `as`.
- Tràn số: bản debug thì panic, bản release thì wrap. Chọn rõ cách xử lý bằng `wrapping_*`, `checked_*` (trả về `Option`), `overflowing_*`, `saturating_*`.
- Số thực `f32`/`f64` (mặc định `f64`). Gọi method trên literal chưa rõ kiểu thì lỗi E0689. Chia số thực cho 0 cho ra `inf`/`NaN`, không panic.
- `char` là Unicode 4 byte. `bool` không tự chuyển từ số.
- Tuple `(i32, f64, u8)`: destructuring `let (x, y, z) = tup;`, truy cập `tup.0`, in bằng `{:?}`. `()` là unit (như `void`).
  Rust được tự sắp xếp lại field để giảm padding: tuple này 16 byte, còn struct C++ tương đương 24 byte (`#[repr(C)]` để giữ layout như C).
- Array `[i32; 5]` (như `std::array`), `[0; 5]` để lặp giá trị. Truy cập ngoài mảng thì panic, không phải UB; `a.get(i)` trả về `Option`.
- `&str` là fat pointer (con trỏ + độ dài = 16 byte), giống `std::string_view`.
- Code chia mỗi demo thành một function, `main` gọi lần lượt. Không cần khai báo trước (forward declaration) như C++.

### 3_3_functions
- Tham số bắt buộc ghi kiểu. Không có overload và tham số mặc định như C++.
- **Statement** (`let ...;`) không trả về giá trị, **expression** (`x + 1`, `{ }`, `if`, `match`, lời gọi hàm) thì có. Phép gán trả về `()`, nên không viết được `x = y = 6`.
- Giá trị trả về là expression cuối cùng của hàm (không có `;`). `return` chỉ dùng để thoát sớm.
- Thêm `;` vào dòng cuối thì hàm trả về `()` → E0308 "remove this semicolon". Trong khối `let y = { ...; }` thì `y` thành `()`.
- Hàm không dùng tới thì bị warning `dead_code`.

### 3_5_control_flow
- (đang học)
