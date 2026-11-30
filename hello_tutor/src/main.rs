fn main() {
    let v = vec![100u8, 150, 200];

    for i in &v {
        match i.checked_add(100) {
            Some(r) => println!("Sum is {}", r),
            None => println!("Overflow!"),
        }
    }
    println!("{}", v.len());
}
