use soft_rust_macro::soft_rust;

/// Phase 2: Type compatibility and edge cases

#[soft_rust]
fn same_type_operations() {
    use soft_macro_input::soft;

    {
        soft! {
            a = 10
            b = 20
            sum = a + b
            product = a * b
        }
        
        println!("a={}, b={}, sum={}, product={}", a, b, sum, product);
    }
}

#[soft_rust]
fn float_operations() {
    use soft_macro_input::soft;

    {
        soft! {
            x = 1.5
            y = 2.5
            total = x + y
            ratio = x / y
        }
        
        println!("x={}, y={}, total={}, ratio={}", x, y, total, ratio);
    }
}

#[soft_rust]
fn nested_arrays() {
    use soft_macro_input::soft;

    {
        soft! {
            small = [1, 2, 3]
            medium = [10, 20, 30, 40]
            large = [100, 200, 300, 400, 500]
        }
        
        println!("small: {:?}", small);
        println!("medium: {:?}", medium);
        println!("large: {:?}", large);
    }
}

#[soft_rust]
fn string_and_numeric_mix() {
    use soft_macro_input::soft;

    {
        soft! {
            label = "Count"
            value = 42
        }
        
        println!("{}: {}", label, value);
    }
}

#[soft_rust]
fn boolean_flags() {
    use soft_macro_input::soft;

    {
        soft! {
            is_ready = true
            is_done = false
        }
        
        println!("Ready: {}, Done: {}", is_ready, is_done);
    }
}

fn main() {
    println!("=== Phase 2: Type Compatibility Examples ===\n");
    
    println!("--- Same Type Operations ---");
    same_type_operations();
    
    println!("\n--- Float Operations ---");
    float_operations();
    
    println!("\n--- Nested Arrays ---");
    nested_arrays();
    
    println!("\n--- String and Numeric Mix ---");
    string_and_numeric_mix();
    
    println!("\n--- Boolean Flags ---");
    boolean_flags();
}
