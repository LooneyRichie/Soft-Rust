use soft_rust_macro::soft_rust;

/// Example demonstrating complex arithmetic with DSL
#[soft_rust]
fn complex_math_example() {
    use soft_macro_input::soft;

    {
        soft! {
            radius = 5
            pi_approx = 314
            diameter = radius * 2
            circumference = diameter * pi_approx / 100
            area = pi_approx * radius * radius / 100
        }
        println!("Circle Radius: {}", radius);
        println!("Circumference: {}", circumference);
        println!("Area: {}", area);
    }
}

/// Example with method calls on collections
#[soft_rust]
fn collection_operations() {
    use soft_macro_input::soft;

    {
        soft! {
            numbers = [10, 20, 30, 40, 50]
            squares = [1, 4, 9, 16, 25]
        }
        println!("Numbers: {:?}", numbers);
        println!("Squares: {:?}", squares);
        println!("Count of numbers: {}", numbers.len());
        println!("Count of squares: {}", squares.len());
    }
}

/// Example with nested operations
#[soft_rust]
fn nested_operations() {
    use soft_macro_input::soft;

    {
        soft! {
            a = 2
            b = 3
            c = 4
            result1 = a + b * c
            result2 = (a + b) * c
            result3 = a * b + c
        }
        println!("2 + 3 * 4 = {}", result1);  // Should be 14
        println!("(2 + 3) * 4 = {}", result2); // Should be 20
        println!("2 * 3 + 4 = {}", result3); // Should be 10
    }
}

/// Example with modulo operations
#[soft_rust]
fn modulo_example() {
    use soft_macro_input::soft;

    {
        soft! {
            value = 17
            divisor = 5
            remainder = value % divisor
            quotient = value / divisor
        }
        println!("{} divided by {} = {} remainder {}", value, divisor, quotient, remainder);
    }
}

/// Example with multiple array types
#[soft_rust]
fn multi_array_example() {
    use soft_macro_input::soft;

    {
        soft! {
            small_numbers = [1, 2, 3]
            medium_numbers = [10, 20, 30, 40]
            large_numbers = [100, 200, 300, 400, 500]
        }
        println!("Small: {:?}", small_numbers);
        println!("Medium: {:?}", medium_numbers);
        println!("Large: {:?}", large_numbers);
    }
}

fn main() {
    println!("=== Advanced DSL Examples ===\n");
    
    println!("--- Complex Math Example ---");
    complex_math_example();
    
    println!("\n--- Collection Operations ---");
    collection_operations();
    
    println!("\n--- Nested Operations (Operator Precedence) ---");
    nested_operations();
    
    println!("\n--- Modulo Operations ---");
    modulo_example();
    
    println!("\n--- Multiple Arrays ---");
    multi_array_example();
}
