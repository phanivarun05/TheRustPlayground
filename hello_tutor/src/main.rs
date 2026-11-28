fn square(n: i32) -> i32 {
    return n * n;
}

fn main() {
    let base = 20;
    let mut total: i32 = 0;

    for i in 1..=5 {
        total += square(i) + base;
    }

    println!("The Total is {}", total);
}
