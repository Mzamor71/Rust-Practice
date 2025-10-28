pub fn generate(num_rows: i32) -> Vec<Vec<i32>> {
    let n = num_rows as usize;
    let mut triangle: Vec<Vec<i32>> = Vec::new();

    for i in 0..n{
        let mut row = vec![1; i + 1];
        if i >= 2{
            for j in 1..i {
                row[j] = triangle[i - 1][j - 1] + triangle[i - 1][j];

            }
        }
        triangle.push(row);
    }
    triangle
}

fn main(){
    println!("Num Rows: 5 : {:?}", generate(5));

}