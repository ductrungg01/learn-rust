fn main() {
    print_label_measurement(10, 'm');
    expression_example();
    println!("Five: {}", five());
    println!("Five plus one: {}", plus_one(5));
    println!("damage: {}", damage(10, 1.5)); // 15
    println!("is_alive(0): {}", is_alive(0)); // false
    println!("heal: {}", heal(250, 10)); // 255
}

/// Function that prints a measurement with a unit label
fn print_label_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}

fn expression_example() {
    let y = {
        let x = 3;

        // The last expression without a semicolon becomes the return value
        x + 1
    };

    println!("The value of y is: {y}");
}

fn five() -> i32 {
    5 // return 5, which is an i32
    // 5;   // return (), which is called the unit type
}

fn plus_one(x: i32) -> i32 {
    x + 1
}

fn damage(base: u32, multiplier: f32) -> u32 {
    (base as f32 * multiplier).round() as u32
}

fn is_alive(hp: u32) -> bool {
    hp > 0
}

fn heal(hp: u8, amount: u8) -> u8 {
    hp.saturating_add(amount)
}
