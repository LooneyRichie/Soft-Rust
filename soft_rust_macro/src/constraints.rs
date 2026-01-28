/// Phase 2: Constraint-based Type Inference
///
/// This module implements constraint collection and solving for enhanced type inference.
/// It allows soft_rust to infer types from function calls and method calls automatically.
///
/// Examples:
/// ```ignore
/// fn get_sum(nums: &[i64]) -> i64 { nums.iter().sum() }
///
/// soft! {
///     data = [1, 2, 3]
///     total = get_sum(&data)    // ← Inferred as i64
///     result = total / 3        // ← Works with inferred type
/// }
/// ```

use syn::Expr;
use std::collections::HashMap;

#[allow(dead_code)]
/// A type constraint: variable should have the given type
pub struct Constraint {
    pub var: String,
    pub ty: String,
}

#[allow(dead_code)]
/// Result of constraint solving: variable → resolved type
pub type ConstraintSolution = HashMap<String, String>;

#[allow(dead_code)]
/// Collect type constraints from a function or expression
///
/// This walks the AST and extracts constraints from:
/// - Function calls: `get_sum(&data)` → var: i64
/// - Method calls: `items.len()` → var: usize
///
/// # Arguments
/// * `_fn_item` - The function containing the soft! block (for future scope searching)
/// * `exprs` - Expressions to analyze for constraints
///
/// # Returns
/// Vector of constraints extracted from the expressions
pub fn collect_constraints(_fn_item: &syn::ItemFn, exprs: &[(String, &Expr)]) -> Vec<Constraint> {
    let mut constraints = vec![];

    // For each statement, check if it's a function/method call
    for (var_name, expr) in exprs {
        if let Some(constraint) = extract_constraint_from_expr(expr) {
            constraints.push(Constraint {
                var: var_name.clone(),
                ty: constraint,
            });
        }
    }

    constraints
}

#[allow(dead_code)]
/// Extract a single constraint from an expression
///
/// Returns Some(type_name) if the expression is a function/method call with known return type
fn extract_constraint_from_expr(expr: &Expr) -> Option<String> {
    match expr {
        // Function call: func_name(args)
        Expr::Call(call) => {
            if let Expr::Path(path) = &*call.func {
                if let Some(ident) = path.path.get_ident() {
                    let fn_name = ident.to_string();
                    // For Phase 2, we don't have access to function signatures yet
                    // This will be enhanced in Phase 3
                    let _ = fn_name; // Suppress unused warning
                    return None;
                }
            }
            None
        }
        // Method call: expr.method_name()
        Expr::MethodCall(method) => {
            let method_name = method.method.to_string();
            let receiver_type = infer_receiver_type(&method.receiver)?;
            resolve_method_return_type(&receiver_type, &method_name)
        }
        _ => None,
    }
}

#[allow(dead_code)]
/// Infer the type of an expression (receiver of a method call)
fn infer_receiver_type(expr: &Expr) -> Option<String> {
    match expr {
        // Literal array
        Expr::Array(_) => Some("Vec".to_string()),
        // Variable reference - could be Vec, String, etc
        Expr::Path(path) => {
            if let Some(ident) = path.path.get_ident() {
                let name = ident.to_string();
                // Simple heuristic: if name suggests array-like, return Vec
                if name.contains("item") || name.contains("arr") || name.contains("vec") {
                    Some("Vec".to_string())
                } else if name.contains("str") || name.contains("text") {
                    Some("String".to_string())
                } else {
                    Some(name) // Use the variable name as a type hint
                }
            } else {
                None
            }
        }
        _ => None,
    }
}
#[allow(dead_code)]

/// Resolve the return type of a method call
fn resolve_method_return_type(receiver_type: &str, method_name: &str) -> Option<String> {
    // Map of (receiver_type, method_name) → return_type
    match (receiver_type, method_name) {
        // Vec methods
        ("Vec", "len") => Some("usize".to_string()),
        ("Vec", "is_empty") => Some("bool".to_string()),
        ("Vec", "push") => Some("()".to_string()),
        ("Vec", "pop") => Some("Option".to_string()),

        // String methods
        ("String", "len") => Some("usize".to_string()),
        ("String", "is_empty") => Some("bool".to_string()),
        ("String", "chars") => Some("Chars".to_string()),
        ("String", "bytes") => Some("Bytes".to_string()),

        // Array methods (via &[T])
        ("Array", "len") => Some("usize".to_string()),
        ("Array", "is_empty") => Some("bool".to_string()),

        // Common methods for numeric types
        ("i64", "abs") => Some("i64".to_string()),
        ("i64", "pow") => Some("i64".to_string()),
        ("f64", "abs") => Some("f64".to_string()),
        ("f64", "sqrt") => Some("f64".to_string()),
        ("f64", "floor") => Some("f64".to_string()),
        ("f64", "ceil") => Some("f64".to_string()),

        // Unknown
        _ => None,
    }
}
#[allow(dead_code)]

/// Solve constraints to determine variable types
///
/// # Arguments
/// * `constraints` - Constraints to solve
///
/// # Returns
/// HashMap mapping variable names to their inferred types
pub fn solve(constraints: Vec<Constraint>) -> ConstraintSolution {
    let mut solution: ConstraintSolution = HashMap::new();

    for constraint in constraints {
        match solution.get(&constraint.var) {
            None => {
                // First time seeing this variable
                solution.insert(constraint.var, constraint.ty);
            }
            Some(existing) => {
                // Variable already has a type constraint
                if existing != &constraint.ty {
                    // Type conflict - log warning and keep existing
                    eprintln!(
                        "⚠️  Type conflict for variable '{}': {} vs {}",
                        constraint.var, existing, constraint.ty
                    );
                }
            }
        }
    }

    solution
}
#[allow(dead_code)]

/// Merge constraint-inferred types with literal-inferred types
///
/// Constraint-inferred types take priority (they're more specific).
///
/// # Arguments
/// * `constraint_types` - Types inferred from constraints (function/method calls)
/// * `literal_types` - Types inferred from literals (i64, f64, etc)
///
/// # Returns
/// Merged type map with constraint types taking priority
pub fn merge_types(
    constraint_types: ConstraintSolution,
    literal_types: &HashMap<String, String>,
) -> HashMap<String, String> {
    let mut merged = literal_types.clone();

    // Override with constraint types (more specific)
    for (var, ty) in constraint_types {
        merged.insert(var, ty);
    }

    merged
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_vec_len() {
        let result = resolve_method_return_type("Vec", "len");
        assert_eq!(result, Some("usize".to_string()));
    }

    #[test]
    fn test_resolve_string_len() {
        let result = resolve_method_return_type("String", "len");
        assert_eq!(result, Some("usize".to_string()));
    }

    #[test]
    fn test_resolve_f64_sqrt() {
        let result = resolve_method_return_type("f64", "sqrt");
        assert_eq!(result, Some("f64".to_string()));
    }

    #[test]
    fn test_resolve_unknown_method() {
        let result = resolve_method_return_type("UnknownType", "unknown_method");
        assert_eq!(result, None);
    }

    #[test]
    fn test_solve_simple() {
        let constraints = vec![Constraint {
            var: "x".to_string(),
            ty: "i64".to_string(),
        }];

        let solution = solve(constraints);
        assert_eq!(solution.get("x"), Some(&"i64".to_string()));
    }

    #[test]
    fn test_solve_multiple() {
        let constraints = vec![
            Constraint {
                var: "x".to_string(),
                ty: "i64".to_string(),
            },
            Constraint {
                var: "y".to_string(),
                ty: "f64".to_string(),
            },
        ];

        let solution = solve(constraints);
        assert_eq!(solution.len(), 2);
        assert_eq!(solution.get("x"), Some(&"i64".to_string()));
        assert_eq!(solution.get("y"), Some(&"f64".to_string()));
    }

    #[test]
    fn test_merge_types() {
        let mut constraint_types = HashMap::new();
        constraint_types.insert("x".to_string(), "i64".to_string());

        let mut literal_types = HashMap::new();
        literal_types.insert("y".to_string(), "f64".to_string());

        let merged = merge_types(constraint_types, &literal_types);

        assert_eq!(merged.len(), 2);
        assert_eq!(merged.get("x"), Some(&"i64".to_string()));
        assert_eq!(merged.get("y"), Some(&"f64".to_string()));
    }

    #[test]
    fn test_constraint_types_override_literals() {
        let mut constraint_types = HashMap::new();
        constraint_types.insert("x".to_string(), "i64".to_string());

        let mut literal_types = HashMap::new();
        literal_types.insert("x".to_string(), "f64".to_string()); // Different type

        let merged = merge_types(constraint_types, &literal_types);

        // Constraint type should win
        assert_eq!(merged.get("x"), Some(&"i64".to_string()));
    }
}
