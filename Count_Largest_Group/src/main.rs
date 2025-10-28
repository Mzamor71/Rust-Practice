use std::collections::HashMap;

pub fn count_largest_group(n: i32) -> i32 {
    // Create a mutable variable hashmap
    let mut groups: HashMap<i32, i32> = HashMap::new();

    //Iterate i till it reaches the number of n
    for i in 1..=n{
        // Create num and set it to 0 and num to i
        let mut num = i;
        let mut sum = 0;
        //loop until num is greater than 0
        while num > 0{
            // sum = sum + num % 10
            sum += num % 10;
            // num = num / 10
            num /= 10;
        }
            
        if groups.contains_key(&sum){
            *groups.get_mut(&sum).unwrap() += 1;
        }
        else{
            groups.insert(sum, 1);
        }
    }

    let mut max_size = 0;
    for &count in groups.values(){
        if count > max_size {
            max_size = count;
        }
    }
        
    let mut result = 0;
    for &count in groups.values(){
        if count == max_size{
            result += 1;
        }
    }
    result
}

fn main() {
    println!("Hello, world!");
}
