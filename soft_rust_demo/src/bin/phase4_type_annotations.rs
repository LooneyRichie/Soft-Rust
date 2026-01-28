// ============================================================================
// PHASE 4: Type Annotations - Explicit Type Control
// ============================================================================
//
// Phase 4 introduces optional explicit type annotations to give users control
// when inference isn't sufficient or clarity is desired.
//
// Syntax: `identifier: Type = expression`
// Example: `x: f64 = 1` explicitly declares x as f64 instead of i64
//
// This is an "escape hatch" that complements Phase 2's inference system:
// - Inference handles ~95% of cases automatically
// - Annotations handle the remaining ~5% where explicit control helps
//
// Benefits:
// 1. Clarity: Document intent in code
// 2. Control: Override default inference when needed
// 3. Simplicity: Still optional - backward compatible with Phase 1-3
// 4. Power: Enables advanced patterns not possible with inference alone
//

use soft_rust_macro::soft_rust;

#[soft_rust]
fn phase4_float_override() {
    use soft_macro_input::soft;

    // ========================================================================
    // Example 1: Float Override
    // ========================================================================
    println!("=== Phase 4: Type Annotations ===\n");
    println!("--- Example 1: Float Override ---");
    {
        soft! {
            x: f64 = 1.0;           // Explicitly declare as f64 (float literal)
            y: f64 = 2.5;
            z = x + y;            // z is inferred as f64 from x and y
        }
        println!("x: {}, y: {}, z: {}", x, y, z);
        println!("Type check: x + y = {} (f64 from annotations)\n", x + y);
    }
}

#[soft_rust]
fn phase4_mix_annotated_inferred() {
    use soft_macro_input::soft;

    // ========================================================================
    // Example 2: Mix Annotated and Inferred
    // ========================================================================
    println!("--- Example 2: Mix Annotated and Inferred ---");
    {
        soft! {
            count: i64 = 42;      // Explicit i64 (for clarity)
            items = 10;           // Inferred as i64 (no annotation needed)
            total = count + items;
        }
        println!("count: {}, items: {}, total: {}", count, items, total);
        println!("All are i64 type\n");
    }
}

#[soft_rust]
fn phase4_string_annotation() {
    use soft_macro_input::soft;

    // ========================================================================
    // Example 3: String Annotation
    // ========================================================================
    println!("--- Example 3: String Annotation ---");
    {
        soft! {
            name: String = "Alice";
            greeting = "Hello";
        }
        println!("name: {}, greeting: {}", name, greeting);
        println!("name is explicitly String\n");
    }
}

#[soft_rust]
fn phase4_bool_annotation() {
    use soft_macro_input::soft;

    // ========================================================================
    // Example 4: Bool Annotation for Clarity
    // ========================================================================
    println!("--- Example 4: Bool Annotation for Clarity ---");
    {
        soft! {
            is_active: bool = true;
            is_admin: bool = false;
            ready = is_active;
        }
        println!("is_active: {}, is_admin: {}, ready: {}", is_active, is_admin, ready);
        println!("Boolean flags explicitly annotated\n");
    }
}

#[soft_rust]
fn phase4_vector_annotation() {
    use soft_macro_input::soft;

    // ========================================================================
    // Example 5: Vector Annotation
    // ========================================================================
    println!("--- Example 5: Vector Annotation ---");
    {
        soft! {
            numbers: Vec = [1, 2, 3, 4, 5];
        }
        println!("numbers: {:?}", numbers);
        println!("Vec<i64> explicitly declared\n");
    }
}

#[soft_rust]
fn phase4_complex_type_mix() {
    use soft_macro_input::soft;

    // ========================================================================
    // Example 6: Complex Type Mix
    // ========================================================================
    println!("--- Example 6: Complex Type Mix ---");
    {
        soft! {
            base_count: i64 = 100;
            multiplier: f64 = 1.5;
            items: Vec = [1, 2, 3];
            active: bool = true;
        }
        println!("base_count: {} (i64)", base_count);
        println!("multiplier: {} (f64)", multiplier);
        println!("items: {:?} (Vec<i64>)", items);
        println!("active: {} (bool)", active);
        println!("\n");
    }
}

#[soft_rust]
fn phase4_clarity_improvement() {
    use soft_macro_input::soft;

    // ========================================================================
    // Example 7: Type Annotation Improves Clarity
    // ========================================================================
    println!("--- Example 7: Type Annotations for Clarity ---");
    println!("Without annotations, this is valid but unclear:");
    {
        soft! {
            a = 100;
            b = 200;
            c = a + b;
        }
        println!("a: {}, b: {}, c: {}\n", a, b, c);
    }

    println!("With annotations, intent is crystal clear:");
    {
        soft! {
            count1: i64 = 100;
            count2: i64 = 200;
            total_count = count1 + count2;
        }
        println!("count1: {}, count2: {}, total_count: {}", count1, count2, total_count);
        println!();
    }
}

#[soft_rust]
fn phase4_backward_compatibility() {
    use soft_macro_input::soft;

    // ========================================================================
    // Example 8: Backward Compatibility
    // ========================================================================
    println!("--- Example 8: Full Backward Compatibility ---");
    println!("Phase 4 doesn't break Phase 1-3 code:");
    {
        soft! {
            x: i64 = 1;
            y: i64 = 2;
            z = x + y;
            
            precise: f64 = 1.5;
            result = precise;
        }
        println!("x: {}, y: {}, z: {}, precise: {}, result: {}", x, y, z, precise, result);
        println!();
    }
}

fn main() {
    phase4_float_override();
    phase4_mix_annotated_inferred();
    phase4_string_annotation();
    phase4_bool_annotation();
    phase4_vector_annotation();
    phase4_complex_type_mix();
    phase4_clarity_improvement();
    phase4_backward_compatibility();

    // ========================================================================
    // Summary
    // ========================================================================
    println!("=== Phase 4 Summary ===");
    println!("✓ Type annotations are OPTIONAL");
    println!("✓ Can mix annotated and inferred variables");
    println!("✓ Provides explicit control when needed");
    println!("✓ Improves code clarity and maintainability");
    println!("✓ Fully backward compatible with Phases 1-3");
    println!("✓ Enables advanced patterns in Phase 5+ features");
}
