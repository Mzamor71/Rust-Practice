pub fn valid_palindrome(s: String) -> bool {
    fn is_palindrome(chars: &[u8], mut l: usize, mut r: usize) -> bool{
        while l < r {
            if chars[l] != chars[r] {
                return false;
            }
            l += 1;
            if r == 0 {
                break;
            }
            r -= 1;
        }
        true
    }
    let chars = s.as_bytes();
    let (mut l, mut r) = (0, chars.len() - 1);

    while l < r {
        if chars[l] != chars[r] {
            return is_palindrome(chars, l + 1, r) || is_palindrome(chars, l, r - 1);

        }
        l += 1;
        if r == 0 {
            break;
        }
        r -= 1;
    }
    true
}