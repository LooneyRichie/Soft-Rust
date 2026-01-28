// Example: Automatic type promotion in arithmetic
// Shows how mixed-type arithmetic is automatically promoted to the "wider" type.

fn demo() {
    // Instead of:
    //   let x: i64 = 1;
    //   let y: f64 = 2.5;
    //   let z: f64 = (x as f64) + y;  // manual cast
    // You can write (with #[soft_rust]):
    //   x = 1;
    //   y = 2.5;
    //   z = x + y;  // automatic promotion

    let x: i64 = 1;
    let y: f64 = 2.5;
    let z: f64 = (x as f64) + y;

    println!("x: i64 = {}", x);
    println!("y: f64 = {}", y);
    println!("z: f64 = {} (auto-promoted from i64 + f64)", z);

    // String concatenation also works
    let s1: String = "hello".to_string();
    let s2: String = " world".to_string();
    let s3: String = s1 + &s2;

    println!("s3: String = {}", s3);
}

fn main() {
    demo();
}
