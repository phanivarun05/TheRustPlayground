fn main() {
    let (max_temp, max_idx) = largest([22, 31, 18, 27, 35]);
    println!("The max temperature is {} at index {}", max_temp, max_idx);
}

fn largest(arr: [i32; 5]) -> (i32, usize) {
    let mut max = arr[0];
    let mut max_idx = 0;

    for (idx, &t) in arr.iter().enumerate() {
        if t > max {
            max = t;
            max_idx = idx;
        }
    }
    (max, max_idx)
}
