// Chương 3.1: Variables and Mutability

// Hằng số: bắt buộc chú thích kiểu, giá trị phải tính được lúc biên dịch (như constexpr)
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

fn main() {
    // 1. Biến mặc định bất biến; cần `mut` để gán lại
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");

    // 2. Hằng số
    println!("Three hours = {THREE_HOURS_IN_SECONDS} seconds");

    // 3. Shadowing: mỗi `let` tạo biến mới, che biến cũ
    let y = 5;
    let y = y + 1; // y = 6
    {
        let y = y * 2; // chỉ trong scope này: y = 12
        println!("The value of y in the inner scope is: {y}");
    }
    println!("The value of y is: {y}"); // 6

    // 4. Shadowing cho phép đổi kiểu (với `mut` thì lỗi E0308)
    let spaces = "   "; // &str
    let spaces = spaces.len(); // usize
    println!("Number of spaces: {spaces}");
}
