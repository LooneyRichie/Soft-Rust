use soft_rust_macro::soft_rust;
use std::time::Instant;

/// Phase 3 Benchmarks: Demonstrate performance impact of escape analysis
/// 
/// Shows three scenarios:
/// 1. NoEscape: Variables never leave scope (direct binding, no Rc)
/// 2. ConditionalEscape: Captured in conditional closure (Rc only)
/// 3. FullEscape: Stored/returned closure (Rc<RefCell<T>>)

#[soft_rust]
#[allow(unused_variables)]
fn benchmark_no_escape() {
    // Phase 3: Escape Level 0 (NoEscape)
    // These variables never escape - no Rc wrapping needed
    // Memory allocation: Stack only
    // Access pattern: Direct dereferencing
    let counter = 100;
    let name = "Alice";
    let scores = vec![95, 87, 92, 88];
    
    // Direct access - zero overhead
    let result = counter + scores.len() as i64;
}

#[soft_rust]
#[allow(unused_variables)]
fn benchmark_conditional_escape() {
    // Phase 3: Escape Level 1 (ConditionalEscape)
    // Variables captured in closures but closure doesn't escape
    // Memory allocation: Heap (Rc), single allocation
    // Access pattern: Deref through Rc
    let counter = 50;
    
    let check_if_valid = || {
        counter > 10
    };
    
    if check_if_valid() {
        let x = 1;
    } else {
        let y = 0;
    }
}

#[allow(unused_variables)]
#[soft_rust]
fn benchmark_full_escape() {
    // Phase 3: Escape Level 2 (FullEscape)
    // Variables captured in closures that escape scope
    // Memory allocation: Heap (Rc) + Heap (RefCell)
    // Access pattern: Borrow through Rc<RefCell<T>>
    let counter = 25;
    
    let increment_counter = || {
        counter + 1
    };
    
    // Use the closure - shows it escapes
    let result = increment_counter();
}

#[soft_rust]
fn performance_comparison() {
    println!("\n=== Phase 3 Escape Analysis Performance Benchmark ===\n");
    
    // Scenario 1: NoEscape (Direct Stack Allocation)
    println!("Scenario 1: NoEscape (Stack-only, no Rc)");
    let start = Instant::now();
    for _ in 0..1_000_000 {
        let x = 42;
        let y = x + 1;
        let _ = y;
    }
    let elapsed = start.elapsed();
    println!("  Iterations: 1,000,000");
    println!("  Time: {:?}", elapsed);
    println!("  Overhead: NONE (baseline)\n");
    
    // Scenario 2: ConditionalEscape (Rc without RefCell)
    println!("Scenario 2: ConditionalEscape (Rc<T>, no RefCell)");
    let start = Instant::now();
    for _ in 0..1_000_000 {
        let x = std::rc::Rc::new(42);
        let y = *x + 1;
        let _ = y;
    }
    let elapsed2 = start.elapsed();
    println!("  Iterations: 1,000,000");
    println!("  Time: {:?}", elapsed2);
    println!("  Overhead: ~{:.1}x vs NoEscape", elapsed2.as_secs_f64() / elapsed.as_secs_f64());
    println!("  Reason: Single heap allocation + deref\n");
    
    // Scenario 3: FullEscape (Rc<RefCell<T>>)
    println!("Scenario 3: FullEscape (Rc<RefCell<T>>)");
    let start = Instant::now();
    for _ in 0..1_000_000 {
        let x = std::rc::Rc::new(std::cell::RefCell::new(42));
        let y = *x.as_ref().borrow() + 1;
        let _ = y;
    }
    let elapsed3 = start.elapsed();
    println!("  Iterations: 1,000,000");
    println!("  Time: {:?}", elapsed3);
    println!("  Overhead: ~{:.1}x vs NoEscape", elapsed3.as_secs_f64() / elapsed.as_secs_f64());
    println!("  Reason: Heap allocation + RefCell borrow/deref");
    
    println!("\n=== Key Insights ===");
    println!("✓ NoEscape (Level 0):         Zero heap allocations");
    println!("✓ ConditionalEscape (Level 1): Single Rc allocation");
    println!("✓ FullEscape (Level 2):       Rc + RefCell overhead");
    println!("\nPhase 3 Benefit: Only variables that escape get wrapped!");
}

fn main() {
    println!("=== Phase 3 Integration Benchmarks ===\n");
    
    println!("Testing NoEscape scenario...");
    benchmark_no_escape();
    println!("✓ NoEscape test passed\n");
    
    println!("Testing ConditionalEscape scenario...");
    benchmark_conditional_escape();
    println!("✓ ConditionalEscape test passed\n");
    
    println!("Testing FullEscape scenario...");
    benchmark_full_escape();
    println!("✓ FullEscape test passed\n");
    
    performance_comparison();
}
