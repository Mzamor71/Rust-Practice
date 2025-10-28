pub fn sum(num1: i32, num2: i32) -> i32 {
    let mut sum : i32 = 0;
    sum = num1 + num2;
    return sum;
}

fn main(){
    println!("Sum of 5 and 6: {:?}", sum(5,6));
}