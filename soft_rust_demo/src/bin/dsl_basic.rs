use soft_rust_macro::soft_rust;

#[soft_rust]
fn dsl_integers_only() {
    use soft_macro_input::soft;

    // DSL with integers only - no type promotion needed
    {
        soft! {
            x = 1
            y = 2
            sum = x + y
        }
        println!("x: {} y: {} sum: {}", x, y, sum);
    }
}

#[soft_rust]
fn dsl_arithmetic() {
    use soft_macro_input::soft;

    // DSL with various arithmetic operations (integers)
    {
        soft! {
            x = 100
            y = 25
            add_result = x + y
            sub_result = x - y
            mul_result = x * y
            div_result = x / y
            mod_result = x % y
        }
        println!("add: {} sub: {} mul: {} div: {} mod: {}",
                 add_result, sub_result, mul_result, div_result, mod_result);
    }
}

#[soft_rust]
fn dsl_with_arrays() {
    use soft_macro_input::soft;

    // DSL with array literals
    {
        soft! {
            numbers = [1, 2, 3, 4, 5]
            values = [10, 20, 30]
        }
        println!("numbers: {:?}", numbers);
        println!("values: {:?}", values);
    }
}

#[soft_rust]
fn dsl_strings() {
    use soft_macro_input::soft;

    // DSL with string literals
    {
        soft! {
            greeting = "Hello"
            name = "Rust"
        }
        println!("{} {}", greeting, name);
    }
}

#[soft_rust]
fn dsl_floats_only() {
    use soft_macro_input::soft;

    // DSL with floats only
    {
        soft! {
            a = 3.14
            b = 2.86
            c = a + b
        }
        println!("a: {} b: {} c: {}", a, b, c);
    }
}

fn main() {
    println!("=== DSL Examples ===\n");
    dsl_integers_only();
    println!();
    dsl_arithmetic();
    println!();
    dsl_with_arrays();
    println!();
    dsl_strings();
    println!();
    dsl_floats_only();
}
