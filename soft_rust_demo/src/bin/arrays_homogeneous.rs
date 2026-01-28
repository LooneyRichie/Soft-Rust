// Example: Homogeneous array inference
// Shows how arrays of the same type are inferred as Vec<T>.

fn demo() {
    // Instead of:
    //   let items: Vec<i64> = vec![1, 2, 3];
    // You can write (with #[soft_rust]):
    //   items = [1, 2, 3];

    let items: Vec<i64> = vec![1, 2, 3];
    println!("items: Vec<i64> = {:?}", items);

    let floats: Vec<f64> = vec![1.0, 2.5, 3.14];
    println!("floats: Vec<f64> = {:?}", floats);
}

fn main() {
    demo();
}
