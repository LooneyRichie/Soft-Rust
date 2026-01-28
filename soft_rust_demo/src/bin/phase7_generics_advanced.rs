// Phase 7 Example 3: Multiple Generics & Trait Bounds
// Demonstrates how Phase 7 handles functions with multiple type parameters

use std::fmt::Display;

/// Generic function combining two types
fn combine<T, U>(first: T, second: U) -> (T, U) {
    (first, second)
}

/// Swap two values
fn swap<T, U>(pair: (T, U)) -> (U, T) {
    (pair.1, pair.0)
}

/// Get display string if type implements Display
fn display_as_string<T: Display>(value: T) -> String {
    format!("{}", value)
}

/// Wrap in tuple
fn make_pair<T>(value: T) -> (T, T) 
where
    T: Clone,
{
    (value.clone(), value)
}

fn main() {
    // Example 1: Combining different types
    {
        let value1 = 42;
        let value2 = "hello";
        
        // Phase 7 infers:
        // combine<T, U>(first: T, second: U) -> (T, U)
        // - First argument: 42 → T = i32
        // - Second argument: "hello" → U = &str
        // - Return: (i32, &str)
        
        let result = combine(value1, value2);
        assert_eq!(result.0, 42);
        assert_eq!(result.1, "hello");
    }
    
    // Example 2: Generic transformations
    {
        let pair_orig = (100i32, "test");
        
        // Phase 7 infers:
        // swap<T, U>(pair: (T, U)) -> (U, T)
        // - Input: (100i32, "test") → (i32, &str)
        // - T = i32, U = &str
        // - Return: (&str, i32)
        
        let pair_swapped = swap(pair_orig);
        assert_eq!(pair_swapped.0, "test");
        assert_eq!(pair_swapped.1, 100);
    }
    
    // Example 3: Bounded generics with Display
    {
        let text = "Phase 7 Complete!";
        
        // Phase 7 infers with trait bounds:
        // display_as_string<T: Display>(value: T) -> String
        // - Argument: "Phase 7 Complete!" → T = &str (&str implements Display)
        // - Return: String
        
        let display_result = display_as_string(text);
        assert_eq!(display_result, "Phase 7 Complete!");
    }
    
    // Example 4: Constrained generics
    {
        let num = 42;
        
        // Phase 7 infers:
        // make_pair<T: Clone>(value: T) -> (T, T)
        // - Argument: 42 → T = i32 (implements Clone)
        // - Return: (i32, i32)
        
        let pair = make_pair(num);
        assert_eq!(pair, (42, 42));
    }
    
    println!("✅ Phase 7 Example 3: Multiple generics with trait bounds!");
}

