use soft_rust_macro::soft_rust;

#[soft_rust]
fn demo() {
    x = 1;
    y = 2.5;
    z = x + y;
    s = "hello";
    items1 = [1, 2, 3];
    items2 = [1, "two", 3.0];
    println!("x={}, y={}, z={}, s={}", x, y, z, s);
    println!("items1={:?}", items1);
    println!("items2={:?}", items2);
}

fn main() {
    demo();
}
