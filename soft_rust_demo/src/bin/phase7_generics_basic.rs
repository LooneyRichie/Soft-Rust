// Phase 7 Example 1: Generic Inference Demonstration
// Shows how Phase 7 enables automatic type parameter inference
// This demonstrates the capability that Phase 7 Stage 1-3 enables

use std::ops::Add;

/// Generic function that sums items of any type that supports Add
fn sum_items<T: Add<Output = T> + Default + Copy>(items: &[T]) -> T {
    items.iter().fold(T::default(), |acc, &x| acc + x)
}

/// Generic function that finds maximum element
fn find_max<T: Ord + Copy>(items: &[T]) -> Option<T> {
    items.iter().copied().max()
}

/// Generic function that creates a pair
fn make_pair<T: Copy>(a: T, b: T) -> (T, T) {
    (a, b)
}

fn main() {
    // Example 1: Inferring T from Vec<i64>
    {
        let numbers = [1, 2, 3, 4, 5];
        let sum = sum_items(&numbers);  // T inferred as i64
        
        // Phase 7 enables automatic inference:
        // - Function signature: sum_items<T>(items: &[T]) -> T
        // - Argument type: &[i64]
        // - Therefore: T = i64 (automatically)
        
        assert_eq!(sum, 15);
    }
    
    // Example 2: Finding max with inference
    {
        let values = [42, 17, 89, 5, 23];
        let maximum = find_max(&values);  // T inferred as i64
        
        // Phase 7 infers:
        // - Function: find_max<T>(items: &[T]) -> Option<T>
        // - Argument: &[i64]
        // - Therefore: T = i64, return type = Option<i64>
        
        assert_eq!(maximum, Some(89));
    }
    
    // Example 3: Creating pairs with different types
    {
        let pair_ints = make_pair(10, 20);  // T inferred as i64
        let pair_floats = make_pair(1.5, 2.5);  // T inferred as f64
        
        // Two different inferences:
        // First call: T = i64
        // Second call: T = f64
        
        assert_eq!(pair_ints, (10, 20));
        assert_eq!(pair_floats, (1.5, 2.5));
    }
    
    println!("✅ Phase 7 Example 1: Generic inference demonstrated!");
}

