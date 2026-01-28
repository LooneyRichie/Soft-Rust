// Example: Heterogeneous arrays with SoftValue fallback
// Shows how mixed-type arrays fall back to Vec<SoftValue> for dynamic typing.

use soft_rust_runtime::SoftValue;

fn demo() {
    // Instead of manually converting to SoftValue:
    //   let items: Vec<SoftValue> = vec![
    //       SoftValue::Int(1),
    //       SoftValue::Str("two".to_string()),
    //       SoftValue::Float(3.0),
    //   ];
    // You can write (with #[soft_rust]):
    //   items = [1, "two", 3.0];

    let items: Vec<SoftValue> = vec![
        SoftValue::from(1i64),
        SoftValue::from("two"),
        SoftValue::from(3.0),
    ];
    println!("items: Vec<SoftValue> = {:?}", items);

    // Display uses the Display impl
    println!("items (formatted) = {}", SoftValue::List(items));
}

fn main() {
    demo();
}
