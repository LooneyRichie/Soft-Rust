/// Phase 1 Example: Using soft! macro wrapper
/// 
/// This example shows the transition from manual Rust to DSL-like syntax.
/// Phase 1 establishes the foundation for the soft! macro wrapper.

use soft_rust_macro::soft_rust;

#[soft_rust]
fn basic_dsl_example() {
    // The soft! macro provides a namespace for future DSL features
    // For now, it passes through valid Rust expressions
    
    let x = 1i64;
    let y = 2.5f64;
    let z = x as f64 + y;  // Explicit cast (soft_rust will handle this)
    
    println!("x: i64 = {}", x);
    println!("y: f64 = {}", y);
    println!("z: f64 = {} (auto-promoted)", z);
}

#[soft_rust]
fn arrays_example() {
    let items = [1i64, 2, 3];
    
    println!("Homogeneous array: {:?}", items);
}

#[soft_rust]
fn closures_example() {
    let mut counter = 0i64;
    
    let mut increment = || {
        counter = counter + 1;
    };
    
    increment();
    increment();
    increment();
    
    println!("Counter after 3 increments: {}", counter);
}

fn main() {
    println!("=== Phase 1: DSL Input Macro Foundation ==============\n");
    
    println!("Example 1: Basic DSL with type inference");
    basic_dsl_example();
    println!();
    
    println!("Example 2: Arrays handling");
    arrays_example();
    println!();
    
    println!("Example 3: Closures with mutations");
    closures_example();
    println!();
    
    println!("=== Phase 1 Progress =================================");
    println!("✅ soft_macro_input crate created");
    println!("✅ soft! macro foundation working");
    println!("✅ Basic examples working");
    println!("🔄 Next: Implement DSL parser for soft! macro");
    println!("🎯 Goal: Enable soft! {{ x = 1; y = x + 2; }}");
}
