use soft_rust_macro::soft_rust;

/// Example with strings and edge cases
#[soft_rust]
fn string_examples() {
    use soft_macro_input::soft;

    {
        soft! {
            greeting = "Hello"
            separator = " "
            name = "DSL"
            exclamation = "!"
        }
        println!("{}{}{}{}", greeting, separator, name, exclamation);
    }
}

/// Example with single element arrays
#[soft_rust]
fn single_element_arrays() {
    use soft_macro_input::soft;

    {
        soft! {
            single = [42]
            pair = [1, 2]
        }
        println!("Single: {:?}", single);
        println!("Pair: {:?}", pair);
    }
}

/// Example with zero and one
#[soft_rust]
fn edge_case_values() {
    use soft_macro_input::soft;

    {
        soft! {
            zero = 0
            one = 1
            result1 = zero + one
            result2 = one - one
            result3 = one * one
        }
        println!("0 + 1 = {}", result1);
        println!("1 - 1 = {}", result2);
        println!("1 * 1 = {}", result3);
    }
}

/// Example combining multiple features
#[soft_rust]
fn comprehensive_example() {
    use soft_macro_input::soft;

    {
        soft! {
            count = 5
            base = 10
            total = count * base
            items = [1, 2, 3, 4, 5]
            label = "Result"
        }
        println!("{}: {} x {} = {}", label, count, base, total);
        println!("Items: {:?}", items);
    }
}

fn main() {
    println!("=== DSL Edge Cases & Comprehensive Examples ===\n");
    
    println!("--- String Examples ---");
    string_examples();
    
    println!("\n--- Single Element Arrays ---");
    single_element_arrays();
    
    println!("\n--- Edge Case Values ---");
    edge_case_values();
    
    println!("\n--- Comprehensive Example ---");
    comprehensive_example();
}
