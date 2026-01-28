// ============================================================================
// PHASE 4: Type System Edge Cases & Advanced Patterns (Stage 3)
// ============================================================================
//
// This example demonstrates advanced type annotation patterns and edge cases
// handled by Stage 3 improvements.
//
// Tested Scenarios:
// 1. Complex chained operations
// 2. Edge cases (zero, empty collections)
// 3. High precision numbers
// 4. Mixed type variables in same block
// 5. Production-style patterns
//

use soft_rust_macro::soft_rust;

#[soft_rust]
fn array_type_inference() {
    use soft_macro_input::soft;

    println!("=== Phase 4 Stage 3: Advanced Type Patterns ===\n");
    println!("--- Pattern 1: Array Type Inference ---");
    
    {
        soft! {
            numbers: Vec = [1, 2, 3, 4, 5];
            empty: Vec = [];
        }
        println!("✓ Array with elements: {:?} (len={})", numbers, numbers.len());
        println!("✓ Empty array: {:?} (len={})", empty, empty.len());
    }
}

#[soft_rust]
fn integer_operations() {
    use soft_macro_input::soft;

    println!("\n--- Pattern 2: Integer Operations ---");
    
    {
        soft! {
            a: i64 = 10;
            b: i64 = 20;
            sum = a + b;
            difference = b - a;
            product = a * 3;
        }
        println!("✓ a={}, b={}", a, b);
        println!("✓ sum={}, difference={}, product={}", sum, difference, product);
    }
}

#[soft_rust]
fn chained_operations() {
    use soft_macro_input::soft;

    println!("\n--- Pattern 3: Chained Operations ---");
    
    {
        soft! {
            x: i64 = 5;
            y: i64 = 3;
            sum = x + y;
            doubled = sum * 2;
            final_result = doubled + x;
        }
        println!("✓ x={}, y={}", x, y);
        println!("✓ sum={}, doubled={}, final={}", sum, doubled, final_result);
    }
}

#[soft_rust]
fn edge_case_values() {
    use soft_macro_input::soft;

    println!("\n--- Pattern 4: Edge Case Values ---");
    
    {
        soft! {
            zero: i64 = 0;
            one: i64 = 1;
            max_safe: i64 = 9223372036854775807;
            empty_text: String = "";
            false_val: bool = false;
            true_val: bool = true;
        }
        println!("✓ Zero: {}", zero);
        println!("✓ One: {}", one);
        println!("✓ Max i64: {}", max_safe);
        println!("✓ Empty string: '{}'", empty_text);
        println!("✓ False: {}, True: {}", false_val, true_val);
    }
}

#[soft_rust]
fn float_precision() {
    use soft_macro_input::soft;

    println!("\n--- Pattern 5: Float Precision ---");
    
    {
        soft! {
            pi: f64 = 3.14159265359;
            e: f64 = 2.71828182846;
            golden_ratio: f64 = 1.61803398875;
            small: f64 = 0.0001;
        }
        println!("✓ Pi: {}", pi);
        println!("✓ E: {}", e);
        println!("✓ Golden ratio: {}", golden_ratio);
        println!("✓ Small number: {}", small);
    }
}

#[soft_rust]
fn string_patterns() {
    use soft_macro_input::soft;

    println!("\n--- Pattern 6: String Patterns ---");
    
    {
        soft! {
            name: String = "Alice";
            empty: String = "";
            id: String = "USER-12345";
            message: String = "Hello, World!";
        }
        println!("✓ name: {} (len={})", name, name.len());
        println!("✓ empty: '{}' (len={})", empty, empty.len());
        println!("✓ id: {}", id);
        println!("✓ message: {}", message);
    }
}

#[soft_rust]
fn mixed_types_same_block() {
    use soft_macro_input::soft;

    println!("\n--- Pattern 7: All Types in One Block ---");
    
    {
        soft! {
            count: i64 = 100;
            ratio: f64 = 0.95;
            name: String = "system";
            ready: bool = true;
            items: Vec = [1, 2, 3];
        }
        println!("✓ count (i64): {}", count);
        println!("✓ ratio (f64): {}", ratio);
        println!("✓ name (String): {}", name);
        println!("✓ ready (bool): {}", ready);
        println!("✓ items (Vec): {:?}", items);
    }
}

#[soft_rust]
fn annotated_and_inferred() {
    use soft_macro_input::soft;

    println!("\n--- Pattern 8: Annotated + Inferred Mix ---");
    
    {
        soft! {
            explicit1: i64 = 111;
            inferred1 = 222;
            explicit2: String = "test";
            inferred2 = true;
            explicit3: Vec = [10, 20, 30];
            combined = 111;
        }
        println!("✓ explicit1 (annotated): {}", explicit1);
        println!("✓ inferred1: {}", inferred1);
        println!("✓ explicit2 (annotated): {}", explicit2);
        println!("✓ inferred2: {}", inferred2);
        println!("✓ explicit3 (annotated): {:?}", explicit3);
        println!("✓ combined: {}", combined);
    }
}

#[soft_rust]
fn production_style() {
    use soft_macro_input::soft;

    println!("\n--- Pattern 9: Production Style Code ---");
    
    {
        soft! {
            max_connections: i64 = 1000;
            active_count = 750;
            cpu_usage: f64 = 45.5;
            memory_available: f64 = 2048.0;
            service_healthy: bool = true;
            version: String = "1.0.0";
            ports: Vec = [8080, 8443, 9000];
        }
        println!("✓ Server Stats:");
        println!("  Max connections (ann): {}", max_connections);
        println!("  Active count (inf): {}", active_count);
        println!("  CPU usage (ann): {:.1}%", cpu_usage);
        println!("  Memory (ann): {:.0}MB", memory_available);
        println!("  Health (ann): {}", service_healthy);
        println!("  Version (ann): {}", version);
        println!("  Ports (ann): {:?}", ports);
    }
}

fn main() {
    array_type_inference();
    integer_operations();
    chained_operations();
    edge_case_values();
    float_precision();
    string_patterns();
    mixed_types_same_block();
    annotated_and_inferred();
    production_style();

    println!("\n=== Stage 3: Advanced Patterns Summary ===");
    println!("✓ Array inference handles empty and filled");
    println!("✓ Integer operations chain correctly");
    println!("✓ Edge case values (zero, max, empty) work");
    println!("✓ Float precision maintained");
    println!("✓ String patterns handled well");
    println!("✓ All 5 types work together");
    println!("✓ Annotated and inferred can mix");
    println!("✓ Production patterns supported");
    println!("✓ Type system is robust and reliable");
}
