pub fn longest_common_prefix(strs: Vec<String>) -> String {
    if strs.is_empty(){
        return String::new();
    }

    let mut prefix = strs[0].clone();

    for s in strs.iter().skip(1){
        while !s.starts_with(&prefix){
            if let Some(new_len) = prefix.len().checked_sub(1){
                prefix.truncate(new_len);
            }
            if prefix.is_empty(){
                return String::new();
            }
        }
    }
    prefix
}

fn main(){
    
}