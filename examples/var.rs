#![allow(unused)]

fn add(x: u32, y: u32) -> (u32, bool) {
   return (x + y, true);
}

fn multiply(x: u32, y: u32) -> u32 {
   return x * y
}
fn main() {
    let mut x = 5;
    let y = 10;
    let (sum, is_positive) = add(x, y);
    let product = multiply(x, y);
    println!("Hello, world! x = {}", x);
    //println!("Sum: {}, Is Positive: {}", sum, is_positive);
    println!("Product: {}", product);
}
