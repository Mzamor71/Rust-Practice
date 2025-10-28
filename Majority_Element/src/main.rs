use std::collections::HashMap;


pub fn majority_element(nums: Vec<i32>) -> i32 {
    let mut counts = HashMap::new();
    let n = nums.len();

    for &num in &nums {
        *counts.entry(num).or_insert(0) += 1;
        if counts[&num] > (n / 2) as i32{
            return num;
        }
    }

    *counts.iter().max_by_key(|entry| entry.1).unwrap().0
}

fn main() {
    let mut nums = vec![11,1,11,1,11,2,3,33,4];
    println!("Majority Element: {:?}", majority_element(nums));
}
