// Example: Complete use case — Simple data processor
// Combines all abstraction features: inference, type promotion, arrays, closures, and mutations.

use soft_rust_runtime::SoftValue;

fn demo() {
    // What you'd write with #[soft_rust]:
    // numbers = [1, 2, 3, 4, 5];
    // sum = 0;
    // accumulate = || { 
    //     for n in numbers { sum = sum + n; }
    // };
    // accumulate();
    // result = sum / 5;

    // What the macro transforms it to:
    let numbers: std::rc::Rc<Vec<i64>> = std::rc::Rc::new(vec![1, 2, 3, 4, 5]);
    let sum: std::rc::Rc<std::cell::RefCell<i64>> = std::rc::Rc::new(std::cell::RefCell::new(0));

    let accumulate = {
        let numbers = numbers.clone();
        let sum = sum.clone();
        move || {
            for n in numbers.iter() {
                let mut s = sum.as_ref().borrow_mut();
                *s = *s + *n;
            }
        }
    };

    accumulate();

    let total = *sum.as_ref().borrow();
    let result: f64 = total as f64 / 5.0;

    println!("Numbers: {:?}", *numbers);
    println!("Sum: {}", total);
    println!("Average: {}", result);
}

fn demo_with_mixed_types() {
    // With heterogeneous arrays:
    // data = [1, "two", 3.0, true];

    let data: Vec<SoftValue> = vec![
        SoftValue::from(1i64),
        SoftValue::from("two"),
        SoftValue::from(3.0),
        SoftValue::Bool(true),
    ];

    println!("Mixed data: {}", SoftValue::List(data));
}

fn main() {
    println!("=== Data Processor Example ===");
    demo();
    println!();
    println!("=== Mixed Type Example ===");
    demo_with_mixed_types();
}
