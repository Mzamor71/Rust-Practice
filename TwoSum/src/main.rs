
pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
    let mut sum_vector: Vec<i32> = Vec::new();
    let mut sum = 0;

    for i in 0..nums.len(){
        for j in 1..nums.len(){
            sum = 0;
            sum = sum + nums[i] + nums[j];
            if j == i{
                continue;
            }
            else if sum == target{
                sum_vector.push(i.try_into().unwrap());
                sum_vector.push(j.try_into().unwrap());
                break;
            }
            else{
                continue;
            }
        }
        if sum == target{
            break;
        }
    }
    println!("Sum Vector: {:?}", sum_vector);
    println!("Sum: {}", sum);
    return sum_vector;
}



fn main(){
    println!("TwoSum");
}