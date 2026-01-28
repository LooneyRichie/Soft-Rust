// Phase 7 Example 2: Generic Collections & Nested Types
// Demonstrates how Phase 7 enables inference with Vec<T>, Option<T>, etc.

/// Transform items using a generic operation
fn transform<T: Clone>(items: Vec<T>, f: fn(T) -> T) -> Vec<T> {
    items.into_iter().map(f).collect()
}

/// Wrap values in Option
fn optionally<T>(value: T) -> Option<T> {
    Some(value)
}

/// Extract value from Option with default
fn unwrap_or_default<T: Default>(opt: Option<T>) -> T {
    opt.unwrap_or_default()
}

/// Generic pair operation
fn as_vec<T: Clone>(item: T) -> Vec<T> {
    vec![item.clone()]
}

fn main() {
    // Example 1: Vector transformations
    {
        let numbers = vec![1, 2, 3, 4, 5];
        
        // Phase 7 infers:
        // - Type of numbers: Vec<i64>
        // - transform<T>(items: Vec<T>, ...) -> Vec<T>
        // - Therefore: T = i64
        
        let doubled = transform(numbers, |x| x * 2);
        assert_eq!(doubled, vec![2, 4, 6, 8, 10]);
    }
    
    // Example 2: Optional values
    {
        let opt_value: Option<String> = Some("hello".to_string());
        
        // Phase 7 infers:
        // - opt_value is Option<String>
        // - unwrap_or_default<T>() where T = String
        // - Returns T = String
        
        let result = unwrap_or_default(opt_value);
        assert_eq!(result, "hello");
    }
    
    // Example 3: Nested container types
    {
        let value = 42i64;
        
        // Phase 7 infers:
        // - as_vec<T>(item: T) -> Vec<T>
        // - Argument: 42 → T = i64
        // - Return: Vec<i64>
        
        let vec_result = as_vec(value);
        assert_eq!(vec_result, vec![42]);
    }
    
    // Example 4: Option chains
    {
        let maybe_num = Some(100i32);
        
        // Phase 7 infers type through Option wrapper:
        // - optionally<T>(value: T) -> Option<T>
        // - Argument: unwrapped 100 → T = i32
        
        let wrapped = optionally(maybe_num.unwrap_or(0));
        assert_eq!(wrapped, Some(100));
    }
    
    println!("✅ Phase 7 Example 2: Collection generics working!");
}

