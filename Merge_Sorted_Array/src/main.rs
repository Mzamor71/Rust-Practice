pub fn merge(nums1: &mut Vec<i32>, m: i32, nums2: &mut Vec<i32>, n: i32) {
    let mut i = (m - 1) as i32; // pointer for nums1's last valid element
    let mut j = (n - 1) as i32; // pointer for nums2's last element
    let mut k = (m + n - 1) as i32; // fill position in nums1 (from end)

    while j >= 0 {
        if i >= 0 && nums1[i as usize] > nums2[j as usize] {
            nums1[k as usize] = nums1[i as usize];
            i -= 1;
        } else {
            nums1[k as usize] = nums2[j as usize];
            j -= 1;
        }
        k -= 1;
    }
}

fn main(){
    
}