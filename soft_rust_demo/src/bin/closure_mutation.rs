// Example: Mutation with automatic RefCell wrapping
// Shows how mutated variables captured in closures are wrapped in Rc<RefCell<T>>.

fn demo() {
    // Instead of:
    //   let counter: std::rc::Rc<std::cell::RefCell<i64>> = std::rc::Rc::new(std::cell::RefCell::new(0));
    //   let increment = || {
    //       let mut c = counter.as_ref().borrow_mut();
    //       *c += 1;
    //   };
    //   increment();
    // You can write (with #[soft_rust]):
    //   counter = 0;
    //   let increment = || { counter = counter + 1; };
    //   increment();

    let counter: std::rc::Rc<std::cell::RefCell<i64>> = std::rc::Rc::new(std::cell::RefCell::new(0));
    let increment = || {
        let mut c = counter.as_ref().borrow_mut();
        *c += 1;
        println!("Counter incremented to: {}", *c);
    };

    increment();
    increment();
    increment();

    println!("Final counter: {}", *counter.as_ref().borrow());
}

fn main() {
    demo();
}
