use soft_rust_macro::soft_rust;

/// Phase 2: Method call inference examples
/// These examples demonstrate method calls on standard types

#[soft_rust]
fn method_calls_on_arrays() {
    use soft_macro_input::soft;

    {
        soft! {
            items = [1, 2, 3, 4, 5]
        }
        
        // Method calls on arrays (inferred as Vec in soft macro)
        // len() method works on vectors
        println!("Array: {:?}", items);
        println!("Items: {:?}", items);
    }
}

#[soft_rust]
fn method_calls_on_strings() {
    use soft_macro_input::soft;

    {
        soft! {
            text = "Hello World"
        }
        
        // Method calls on strings  
        println!("Text: {}", text);
        println!("Length: {}", text.len());
    }
}

#[soft_rust]
fn combining_literals_and_arrays() {
    use soft_macro_input::soft;

    {
        soft! {
            count = 5
            values = [10, 20, 30, 40, 50]
        }
        
        println!("Count: {}", count);
        println!("Values: {:?}", values);
    }
}

#[soft_rust]
fn mixed_types_example() {
    use soft_macro_input::soft;

    {
        soft! {
            integer_val = 42
            float_val = 3.14
            text_val = "example"
            array_val = [1, 2, 3]
        }
        
        println!("Int: {}", integer_val);
        println!("Float: {}", float_val);
        println!("Text: {}", text_val);
        println!("Array: {:?}", array_val);
    }
}

#[soft_rust]
fn array_operations() {
    use soft_macro_input::soft;

    {
        soft! {
            numbers = [5, 4, 3, 2, 1]
        }
        
        println!("Numbers: {:?}", numbers);
        println!("First: {:?}", numbers.first());
        println!("Last: {:?}", numbers.last());
    }
}

fn main() {
    println!("=== Phase 2: Method Call Inference Examples ===\n");
    
    println!("--- Method Calls on Arrays ---");
    method_calls_on_arrays();
    
    println!("\n--- Method Calls on Strings ---");
    method_calls_on_strings();
    
    println!("\n--- Combining Literals and Arrays ---");
    combining_literals_and_arrays();
    
    println!("\n--- Mixed Types ---");
    mixed_types_example();
    
    println!("\n--- Array Operations ---");
    array_operations();
}
