// Example: Closure capturing with automatic Rc wrapping
// Shows how closures can capture variables and the macro wraps them in Rc if needed.

fn demo() {
    // Instead of:
    //   let items: std::rc::Rc<Vec<i64>> = std::rc::Rc::new(vec![1, 2, 3]);
    //   let c = || {
    //       println!("inside closure: items={:?}", items);
    //   };
    // You can write (with #[soft_rust]):
    //   items = [1, 2, 3];
    //   let c = || { println!("inside closure: items={:?}", items); };

    // Manual version to show what the macro does:
    let items: std::rc::Rc<Vec<i64>> = std::rc::Rc::new(vec![1, 2, 3]);
    let c = || {
        println!("inside closure (captured items via Rc): {:?}", *items);
    };
    c();
    println!("after closure, items still accessible: {:?}", *items);
}

fn main() {
    demo();
}
