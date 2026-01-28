// This file demonstrates the high-level "soft Rust" DSL and the explicit
// Rust code it is transformed into by the `#[soft_rust]` macro.
//
// High-level (what you'd write with the macro):
// #[soft_rust]
// fn demo() {
//     x = 1;
//     y = 2.5;
//     z = x + y;
//     s = "hello";
//     items = [1, 2, 3];
//     let c = || { println!("inside closure: items={:?}", items); };
//     c();
//     println!("x={}, y={}, z={}, s={}", x, y, z, s);
//     println!("items={:?}", items);
// }

// The macro would (roughly) expand the above into explicit Rust like this:
fn demo_transformed() {
    let x: i64 = 1;
    let y: f64 = 2.5;
    let z: f64 = (x as f64) + y;
    let s: String = "hello".to_string();
    let items: Vec<i64> = vec![1, 2, 3];

    // closure capturing `items` — the macro may wrap `items` in `Rc` if needed.
    let c = || {
        println!("inside closure: items={:?}", items);
    };
    c();

    println!("x={}, y={}, z={}, s={}", x, y, z, s);
    println!("items={:?}", items);
}

fn main() {
    demo_transformed();
}
