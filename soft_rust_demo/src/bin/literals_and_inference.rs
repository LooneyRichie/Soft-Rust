// Example: Literal type inference
// Shows how the macro infers types from literals without explicit annotations.

fn demo() {
    // Instead of:
    //   let x: i64 = 1;
    //   let y: f64 = 2.5;
    //   let s: String = "hello".to_string();
    // You can write (with #[soft_rust]):
    //   x = 1;
    //   y = 2.5;
    //   s = "hello";

    let x: i64 = 1;
    let y: f64 = 2.5;
    let s: String = "hello".to_string();

    println!("x: i64 = {}", x);
    println!("y: f64 = {}", y);
    println!("s: String = {}", s);
}

fn main() {
    demo();
}
