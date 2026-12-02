impl Solution {
    pub fn has_duplicate(mut nums: Vec<i32>) -> bool {
        nums.sort();
        for index in 1..nums.len() {
            if nums[index] == nums[index - 1] {
                return true;
            }
        }
        return false;
    }
}
