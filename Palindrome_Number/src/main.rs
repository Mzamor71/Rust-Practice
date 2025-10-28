pub fn is_palindrome(x: i32) -> bool {
        let mut x_string = x.to_string();
        let mut reversed = x.to_string();
        reversed = reversed.chars().rev().collect::<String>();

        if x_string == reversed{
            return true;
        }
        else{
            return false;
        }
    }

fn main(){

}