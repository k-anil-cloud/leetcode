use std::collections::HashMap;
fn main() {
    println!("target indices {:?}", two_sum(vec![2,7,11,15], 9));
}

fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
    let mut map = HashMap::new();
    for (i, &value) in nums.iter().enumerate() {
        let complement = target - value;
        if  map.contains_key(&complement) {
            return vec!(*map.get(&complement).unwrap() as i32, i as i32);
        }
        map.insert(value, i);
    }
    vec![]
}