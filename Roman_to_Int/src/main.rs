use std::collections::HashMap;

pub fn roman_to_int(s: String) -> i32 {
    let mut values = HashMap::new();
    values.insert('I', 1);
    values.insert('V', 5);
    values.insert('X', 10);
    values.insert('L', 50);
    values.insert('C', 100);
    values.insert('D', 500);
    values.insert('M', 1000);

    let chars: Vec<char> = s.chars().collect();
    let mut total = 0;
    let mut prev_value = 0;

    for &c in chars.iter().rev() {
        let value = *values.get(&c).unwrap();
        if value < prev_value {
            total -= value;
        } 
        else {
            total += value;
        }
        prev_value = value;
    }

    total
}

fn main() {
    let value :String = "MCCCDIII".to_string();
    println!("Value: {:?}", roman_to_int(value));
}
