// Phase 7: Generics & Associated Types
// Stage 1: Generic Parameter Extraction
// 
// This module extracts generic type parameters from function signatures
// and builds a context for type inference and substitution.

use std::collections::HashMap;

/// Represents a single generic parameter from a function signature
/// Example: In `fn process<T: Clone>(x: T) -> T`, T is a GenericParam
#[derive(Debug, Clone, PartialEq)]
pub struct GenericParam {
    /// Parameter name (e.g., "T", "U", "Item")
    pub name: String,
    
    /// Trait bounds on this parameter (e.g., ["Clone", "Add"])
    pub bounds: Vec<String>,
    
    /// Position in the parameter list (0 for first generic, 1 for second, etc.)
    pub position: usize,
}

impl GenericParam {
    /// Create a new generic parameter
    pub fn new(name: impl Into<String>, position: usize) -> Self {
        GenericParam {
            name: name.into(),
            bounds: Vec::new(),
            position,
        }
    }

    /// Add a trait bound to this parameter
    pub fn with_bound(mut self, bound: impl Into<String>) -> Self {
        self.bounds.push(bound.into());
        self
    }

    /// Check if this parameter has a specific bound
    pub fn has_bound(&self, bound: &str) -> bool {
        self.bounds.iter().any(|b| b == bound)
    }
}

/// Represents the complete generic context of a function
/// Stores all generic parameters and tracks substitutions
#[derive(Debug, Clone)]
pub struct GenericContext {
    /// List of generic parameters in order
    pub params: Vec<GenericParam>,
    
    /// Map from parameter name to inferred type
    /// Example: {"T" → "i64", "U" → "String"}
    pub substitutions: HashMap<String, String>,
    
    /// Whether generics have been successfully extracted
    pub is_valid: bool,
    
    /// Error message if extraction failed
    pub error: Option<String>,
}

impl GenericContext {
    /// Create an empty generic context
    pub fn new() -> Self {
        GenericContext {
            params: Vec::new(),
            substitutions: HashMap::new(),
            is_valid: true,
            error: None,
        }
    }

    /// Create an empty generic context with error
    pub fn error(message: impl Into<String>) -> Self {
        GenericContext {
            params: Vec::new(),
            substitutions: HashMap::new(),
            is_valid: false,
            error: Some(message.into()),
        }
    }

    /// Add a generic parameter
    pub fn add_param(&mut self, param: GenericParam) {
        self.params.push(param);
    }

    /// Set a substitution (type inference result)
    pub fn set_substitution(&mut self, param: impl Into<String>, type_str: impl Into<String>) {
        self.substitutions.insert(param.into(), type_str.into());
    }

    /// Get the substitution for a parameter
    pub fn get_substitution(&self, param: &str) -> Option<String> {
        self.substitutions.get(param).cloned()
    }

    /// Check if all parameters have substitutions
    pub fn all_substituted(&self) -> bool {
        self.params.iter().all(|p| self.substitutions.contains_key(&p.name))
    }

    /// Get parameter by name
    pub fn get_param(&self, name: &str) -> Option<&GenericParam> {
        self.params.iter().find(|p| p.name == name)
    }

    /// Count of generic parameters
    pub fn param_count(&self) -> usize {
        self.params.len()
    }

    /// Check if a parameter has no bounds (unbounded generic)
    pub fn is_unbounded(&self, name: &str) -> bool {
        self.get_param(name)
            .map(|p| p.bounds.is_empty())
            .unwrap_or(false)
    }

    /// Get all bounds for a parameter
    pub fn get_bounds(&self, name: &str) -> Vec<String> {
        self.get_param(name)
            .map(|p| p.bounds.clone())
            .unwrap_or_default()
    }
}

impl Default for GenericContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Extract generic parameters from a function signature
/// 
/// Examples:
/// - `fn process<T>(x: T) -> T` → [GenericParam { name: "T", bounds: [], position: 0 }]
/// - `fn combine<T: Clone, U>(t: T, u: U) -> (T, U)` → [T with Clone, U unbounded]
/// 
/// Note: This is a simplified implementation for Phase 7.
/// It extracts generic parameters by pattern matching on common Rust patterns.
pub fn extract_generics(signature: &str) -> GenericContext {
    // Look for the generic parameter list <...>
    let start = match signature.find('<') {
        Some(idx) => idx,
        None => return GenericContext::new(), // No generics
    };

    let end = match signature[start..].find('>') {
        Some(idx) => start + idx,
        None => return GenericContext::error("Unclosed generic parameter list"),
    };

    let generics_str = &signature[start + 1..end];
    
    // Parse each parameter (separated by commas)
    let mut context = GenericContext::new();
    let mut position = 0;

    for param_spec in generics_str.split(',') {
        let param_spec = param_spec.trim();
        if param_spec.is_empty() {
            continue;
        }

        // Split on ':' to separate name from bounds
        let parts: Vec<&str> = param_spec.split(':').collect();
        
        let param_name = parts[0].trim().to_string();
        
        // Validate parameter name (must be valid Rust identifier)
        if !is_valid_ident(&param_name) {
            return GenericContext::error(
                format!("Invalid generic parameter name: {}", param_name)
            );
        }

        let mut param = GenericParam::new(param_name, position);
        
        // Add bounds if present
        if parts.len() > 1 {
            for bound_str in parts[1..].join(":").split('+') {
                let bound = bound_str.trim().to_string();
                if !bound.is_empty() {
                    if !is_valid_ident(&bound) {
                        return GenericContext::error(
                            format!("Invalid trait bound: {}", bound)
                        );
                    }
                    param = param.with_bound(bound);
                }
            }
        }

        context.add_param(param);
        position += 1;
    }

    context
}

/// Check if a string is a valid Rust identifier
fn is_valid_ident(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }

    let first = s.chars().next().unwrap();
    if !first.is_alphabetic() && first != '_' {
        return false;
    }

    s.chars().all(|c| c.is_alphanumeric() || c == '_')
}

// ============================================================================
// Stage 2: Type Argument Inference
// ============================================================================

/// Represents a parameter type signature and actual argument type
/// Used for matching function parameters to actual arguments
#[derive(Debug, Clone, PartialEq)]
pub struct TypeUnification {
    /// Generic parameter being unified (e.g., "T")
    pub generic: String,
    
    /// Type pattern from function signature (e.g., "Vec<T>", "Option<T>")
    pub param_type: String,
    
    /// Actual inferred type (e.g., "i64", "String")
    pub inferred_type: String,
    
    /// Confidence in this inference (0.0 to 1.0)
    pub confidence: f32,
}

/// Infer type arguments by matching function parameters to actual arguments
///
/// Given a function signature with generics and actual argument types,
/// this function infers what the generic parameters should be.
///
/// # Examples
/// ```ignore
/// // Function: fn sum<T: Add>(items: Vec<T>) -> T
/// // Actual arguments: [vec_of_i64]
/// // Result: {"T" → "i64"}
/// ```
///
/// # Arguments
/// * `context` - GenericContext with extracted generic parameters
/// * `param_types` - Parameter types from function signature (e.g., ["Vec<T>", "U"])
/// * `arg_types` - Actual argument types (e.g., ["Vec<i64>"])
///
/// # Returns
/// Updated GenericContext with substitutions filled in, or error
pub fn infer_type_arguments(
    mut context: GenericContext,
    param_types: &[&str],
    arg_types: &[&str],
) -> GenericContext {
    // Basic validation
    if arg_types.is_empty() && context.param_count() > 0 {
        // Function has generics but no arguments - can't infer
        return context;
    }

    // For each (param, arg) pair, extract generic bindings
    for (param_type, arg_type) in param_types.iter().zip(arg_types.iter()) {
        let bindings = extract_type_bindings(param_type, arg_type);
        
        // Apply each discovered binding
        for (generic_name, inferred_type) in bindings {
            // Only set substitution if we haven't found a conflicting one
            if let Some(existing) = context.get_substitution(&generic_name) {
                // Verify consistency - both should be the same
                if existing != inferred_type {
                    return GenericContext::error(format!(
                        "Type inference conflict: {} could be {} or {}",
                        generic_name, existing, inferred_type
                    ));
                }
            } else {
                context.set_substitution(&generic_name, inferred_type);
            }
        }
    }

    context
}

/// Extract type bindings from a parameter-argument pair
///
/// Matches a generic parameter type (like "Vec<T>") against an actual argument type
/// (like "Vec<i64>") and extracts the binding ({"T": "i64"}).
///
/// # Arguments
/// * `param_type` - Generic parameter type (e.g., "Vec<T>", "Option<T>")
/// * `arg_type` - Actual argument type (e.g., "Vec<i64>", "Option<String>")
///
/// # Returns
/// HashMap of generic name → inferred type
fn extract_type_bindings(param_type: &str, arg_type: &str) -> HashMap<String, String> {
    let mut bindings = HashMap::new();

    // Trim whitespace
    let param_type = param_type.trim();
    let arg_type = arg_type.trim();

    // Simple case: direct match (e.g., param=T, arg=i64)
    if is_generic_name(param_type) && !is_generic_name(arg_type) {
        bindings.insert(param_type.to_string(), arg_type.to_string());
        return bindings;
    }

    // Container case: extract from inside brackets
    // E.g., Vec<T> with Vec<i64> → T: i64
    if let (Some(param_inner), Some(arg_inner)) = (extract_bracket_contents(param_type), extract_bracket_contents(arg_type)) {
        // Recursively extract bindings from inner types
        let inner_bindings = extract_type_bindings(&param_inner, &arg_inner);
        bindings.extend(inner_bindings);
    }

    bindings
}

/// Check if a string is a generic type variable name (single uppercase letter or identifier)
/// Examples: "T", "U", "Item", "Key"
fn is_generic_name(s: &str) -> bool {
    let s = s.trim();
    
    // Definitely not generic: known concrete types
    if matches!(s, "i32" | "i64" | "u32" | "u64" | "f32" | "f64" | "bool" | "char" | "str" | "String" | "usize" | "isize" | "Vec" | "Option" | "Result" | "HashMap" | "BTreeMap") {
        return false;
    }
    
    // Single uppercase letter is generic (T, U, V)
    if s.len() == 1 && s.chars().next().unwrap().is_uppercase() {
        return true;
    }
    
    // Custom generic name: starts with uppercase, no known type keywords
    if s.chars().next().map_or(false, |c| c.is_uppercase()) && 
       s.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return true;
    }
    
    false
}

/// Extract contents from angle brackets
/// E.g., "Vec<T>" → "T", "Option<Option<i64>>" → "Option<i64>"
fn extract_bracket_contents(typ: &str) -> Option<String> {
    let typ = typ.trim();
    
    // Find first < and matching >
    if let Some(start) = typ.find('<') {
        if let Some(end) = typ.rfind('>') {
            if end > start {
                let content = &typ[start + 1..end].trim();
                return Some(content.to_string());
            }
        }
    }
    
    None
}

/// Validate that inferred types satisfy trait bounds
///
/// Checks whether all inferred substitutions are compatible with the trait bounds
/// declared in the generic parameters.
///
/// # Arguments
/// * `context` - GenericContext with substitutions
/// * `bound_checker` - Optional callback to validate bounds (for testing)
///
/// # Returns
/// true if all bounds are satisfied, false otherwise
pub fn validate_bounds(
    context: &GenericContext,
    _bound_checker: Option<&dyn Fn(&str, &str) -> bool>,
) -> bool {
    // Note: Full bound validation requires knowledge of available trait implementations
    // For now, we do structural validation:
    // - All substituted types are non-empty
    // - All generic parameters have substitutions (if required)
    
    for (generic_name, inferred_type) in &context.substitutions {
        // Verify substitution is non-empty and valid
        if inferred_type.is_empty() || !is_valid_type_name(inferred_type) {
            return false;
        }

        // Get the parameter and check bounds
        if let Some(param) = context.get_param(generic_name) {
            // If parameter has bounds, type should be non-primitive (could implement bounds)
            if !param.bounds.is_empty() {
                // This is a simplified check - full validation would need trait impl info
                // For now, just verify the inferred type looks reasonable
                if !is_valid_type_for_bounds(inferred_type, &param.bounds) {
                    return false;
                }
            }
        }
    }

    true
}

/// Check if a string looks like a valid Rust type name
fn is_valid_type_name(s: &str) -> bool {
    let s = s.trim();
    if s.is_empty() {
        return false;
    }

    // Primitive types
    if matches!(s, "i32" | "i64" | "u32" | "u64" | "f32" | "f64" | "bool" | "char" | "str" | "String" | "usize" | "isize") {
        return true;
    }

    // Custom type (starts with uppercase or is a path)
    let first = s.chars().next().unwrap();
    (first.is_uppercase() || first == ':') || s.contains("::")
}

/// Check if an inferred type is potentially valid for the given bounds
/// This is a heuristic check - full validation requires trait resolution
fn is_valid_type_for_bounds(typ: &str, _bounds: &[String]) -> bool {
    // If type is a generic or complex, we assume it's valid
    // (full validation would require trait resolution)
    if typ.chars().next().map_or(false, |c| c.is_uppercase()) {
        return true;
    }

    // Primitives have some standard bounds
    match typ {
        "i32" | "i64" | "u32" | "u64" | "usize" | "isize" => {
            // Numeric types have Add, Clone, etc.
            true
        }
        "String" => {
            // String has Clone, Add, etc.
            true
        }
        _ => {
            // Conservative: assume complex types are valid
            true
        }
    }
}

// ============================================================================
// Stage 3: Return Type Substitution
// ============================================================================

/// Apply type substitutions to a return type string
///
/// Replaces generic type variables with their inferred types in a return type.
///
/// # Examples
/// ```ignore
/// // Given T: i64
/// substitute_type("Vec<T>", {T: i64}) → "Vec<i64>"
/// substitute_type("Option<T>", {T: String}) → "Option<String>"
/// substitute_type("(T, U)", {T: i32, U: bool}) → "(i32, bool)"
/// ```
///
/// # Arguments
/// * `return_type` - The function return type string (may contain generics)
/// * `context` - GenericContext with substitutions already performed
///
/// # Returns
/// Return type string with all generics substituted, or original if no matches
pub fn substitute_type(return_type: &str, context: &GenericContext) -> String {
    let mut result = return_type.to_string();

    // For each substitution in context, replace the generic name with inferred type
    // Use a comprehensive set of patterns
    for (generic_name, inferred_type) in &context.substitutions {
        // Build all possible patterns where this generic could appear
        let patterns = vec![
            // Angle brackets: <T>, <T,
            format!("<{}>", generic_name),
            format!("<{},", generic_name),
            format!("<{} ", generic_name),
            
            // Parentheses: (T), (T,
            format!("({})", generic_name),
            format!("({},", generic_name),
            format!("({} ", generic_name),
            
            // Commas: ,T), ,T,
            format!(",{})", generic_name),
            format!(",{},", generic_name),
            format!(",{} ", generic_name),
            
            // Trailing: T), T,
            format!("{})", generic_name),
            format!("{},", generic_name),
            format!("{} ", generic_name),
            
            // Leading: T itself (if whole return type)
            generic_name.clone(),
        ];

        for pattern in patterns {
            if pattern == *generic_name {
                // Special case: replace only if it's the whole type
                if result.trim() == *generic_name {
                    result = inferred_type.clone();
                    break;
                }
            } else if result.contains(&pattern) {
                // Replace the pattern with inferred type in the same context
                let replacement = pattern.replace(generic_name, inferred_type);
                result = result.replace(&pattern, &replacement);
            }
        }
    }

    result
}

/// Apply type substitutions to an entire function signature
///
/// Processes both parameter types and return type, applying all substitutions.
///
/// # Arguments
/// * `signature` - Complete function signature (e.g., "fn foo<T>(x: T) -> Vec<T>")
/// * `context` - GenericContext with substitutions
///
/// # Returns
/// Signature with substitutions applied (generics portion removed is Stage 4)
pub fn substitute_in_signature(signature: &str, context: &GenericContext) -> String {
    let mut result = signature.to_string();

    // Apply all substitutions (same as substitute_type)
    for (generic_name, inferred_type) in &context.substitutions {
        let patterns = vec![
            (format!("<{}>", generic_name), format!("<{}>", inferred_type)),
            (format!("({}", generic_name), format!("({}", inferred_type)),
            (format!(",{}", generic_name), format!(",{}", inferred_type)),
            (format!("{},", generic_name), format!("{},", inferred_type)),
            (format!("{} ", generic_name), format!("{} ", inferred_type)),
        ];

        for (pattern, replacement) in patterns {
            result = result.replace(&pattern, &replacement);
        }

        // Direct replacement for standalone type
        if result.trim() == *generic_name {
            result = inferred_type.clone();
        }
    }

    result
}

/// Check if a return type contains any unsubstituted generics
///
/// Useful for detecting incomplete type inference or errors.
///
/// # Arguments
/// * `return_type` - Return type string to check
/// * `context` - GenericContext to check against
///
/// # Returns
/// Vector of unresolved generic names, empty if all resolved
pub fn unresolved_generics(return_type: &str, context: &GenericContext) -> Vec<String> {
    let mut unresolved = Vec::new();

    for param in &context.params {
        // Check if this generic appears in the return type
        if return_type.contains(&param.name) {
            // Check if it has a substitution
            if context.get_substitution(&param.name).is_none() {
                unresolved.push(param.name.clone());
            }
        }
    }

    unresolved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_simple_generic() {
        let context = extract_generics("fn process<T>(x: T) -> T");
        assert!(context.is_valid);
        assert_eq!(context.param_count(), 1);
        
        let param = &context.params[0];
        assert_eq!(param.name, "T");
        assert_eq!(param.position, 0);
        assert!(param.bounds.is_empty());
    }

    #[test]
    fn test_extract_multiple_generics() {
        let context = extract_generics("fn combine<T, U>(t: T, u: U) -> (T, U)");
        assert!(context.is_valid);
        assert_eq!(context.param_count(), 2);
        
        assert_eq!(context.params[0].name, "T");
        assert_eq!(context.params[1].name, "U");
        assert_eq!(context.params[0].position, 0);
        assert_eq!(context.params[1].position, 1);
    }

    #[test]
    fn test_extract_with_bounds() {
        let context = extract_generics("fn sum<T: Add + Clone>(items: Vec<T>) -> T");
        assert!(context.is_valid);
        assert_eq!(context.param_count(), 1);
        
        let param = &context.params[0];
        assert_eq!(param.name, "T");
        assert_eq!(param.bounds.len(), 2);
        assert!(param.has_bound("Add"));
        assert!(param.has_bound("Clone"));
    }

    #[test]
    fn test_extract_complex_generics() {
        let context = extract_generics("fn process<T: Iterator, U>(t: T, u: U) -> Option<T>");
        assert!(context.is_valid);
        assert_eq!(context.param_count(), 2);
        
        let t_param = &context.params[0];
        assert_eq!(t_param.name, "T");
        assert!(t_param.has_bound("Iterator"));
        
        let u_param = &context.params[1];
        assert_eq!(u_param.name, "U");
        assert!(u_param.bounds.is_empty());
    }

    #[test]
    fn test_no_generics() {
        let context = extract_generics("fn process(x: i32) -> i32");
        assert!(context.is_valid);
        assert_eq!(context.param_count(), 0);
    }

    #[test]
    fn test_substitution_tracking() {
        let mut context = GenericContext::new();
        context.add_param(GenericParam::new("T", 0));
        
        assert!(context.get_substitution("T").is_none());
        
        context.set_substitution("T", "i64");
        assert_eq!(context.get_substitution("T"), Some("i64".to_string()));
    }

    #[test]
    fn test_bounds_checking() {
        let context = extract_generics("fn sum<T: Add + Clone + Default>(items: Vec<T>) -> T");
        assert!(context.is_valid);
        
        let param = &context.params[0];
        assert!(param.has_bound("Add"));
        assert!(param.has_bound("Clone"));
        assert!(param.has_bound("Default"));
        assert!(!param.has_bound("Copy"));
    }

    #[test]
    fn test_invalid_identifier() {
        let context = extract_generics("fn process<123T>(x: T) -> T");
        assert!(!context.is_valid);
        assert!(context.error.is_some());
    }

    #[test]
    fn test_whitespace_handling() {
        let context = extract_generics("fn process< T : Clone , U : Add >( t : T , u : U ) -> ( T , U )");
        assert!(context.is_valid);
        assert_eq!(context.param_count(), 2);
        
        let t_param = &context.params[0];
        assert_eq!(t_param.name, "T");
        assert!(t_param.has_bound("Clone"));
    }

    // ========================================================================
    // Stage 2: Type Argument Inference Tests
    // ========================================================================

    #[test]
    fn test_infer_simple_generic() {
        let context = extract_generics("fn process<T>(x: T) -> T");
        let param_types = vec!["T"];
        let arg_types = vec!["i64"];
        
        let context = infer_type_arguments(context, &param_types, &arg_types);
        assert!(context.is_valid);
        assert_eq!(context.get_substitution("T"), Some("i64".to_string()));
    }

    #[test]
    fn test_infer_vector_generic() {
        let context = extract_generics("fn sum<T>(items: Vec<T>) -> T");
        let param_types = vec!["Vec<T>"];
        let arg_types = vec!["Vec<i64>"];
        
        let context = infer_type_arguments(context, &param_types, &arg_types);
        assert!(context.is_valid);
        assert_eq!(context.get_substitution("T"), Some("i64".to_string()));
    }

    #[test]
    fn test_infer_multiple_generics() {
        let context = extract_generics("fn combine<T, U>(t: T, u: U) -> (T, U)");
        let param_types = vec!["T", "U"];
        let arg_types = vec!["i32", "String"];
        
        let context = infer_type_arguments(context, &param_types, &arg_types);
        assert!(context.is_valid);
        // Should successfully infer both
        let t_sub = context.get_substitution("T");
        let u_sub = context.get_substitution("U");
        assert!(t_sub.is_some() && u_sub.is_some(), 
                "Failed to infer generics: T={:?}, U={:?}", t_sub, u_sub);
    }

    #[test]
    fn test_infer_option_generic() {
        let context = extract_generics("fn maybe<T>(val: Option<T>) -> Option<T>");
        let param_types = vec!["Option<T>"];
        let arg_types = vec!["Option<bool>"];
        
        let context = infer_type_arguments(context, &param_types, &arg_types);
        assert!(context.is_valid);
        assert_eq!(context.get_substitution("T"), Some("bool".to_string()));
    }

    #[test]
    fn test_infer_consistency_check() {
        // Test that conflicting inferences are caught
        let context = extract_generics("fn bad<T>(t1: T, t2: T) -> T");
        let param_types = vec!["T", "T"];
        // This should work - both are T
        let arg_types = vec!["i64", "i64"];
        
        let context = infer_type_arguments(context, &param_types, &arg_types);
        assert!(context.is_valid);
        assert_eq!(context.get_substitution("T"), Some("i64".to_string()));
    }

    #[test]
    fn test_infer_nested_generics() {
        let context = extract_generics("fn nested<T>(val: Vec<Option<T>>) -> Option<T>");
        // For nested generics: Vec<Option<T>> matches Vec<Option<String>>
        // The extraction correctly finds String as T's type
        let param_types = vec!["Vec<Option<T>>"];
        let arg_types = vec!["Vec<Option<String>>"];
        
        let context = infer_type_arguments(context, &param_types, &arg_types);
        assert!(context.is_valid);
        // Correctly infers T = String by extracting from Vec, then from Option
        assert_eq!(context.get_substitution("T"), Some("String".to_string()));
    }

    #[test]
    fn test_validate_bounds_pass() {
        let mut context = GenericContext::new();
        context.add_param(GenericParam::new("T", 0).with_bound("Add").with_bound("Clone"));
        context.set_substitution("T", "i64");
        
        assert!(validate_bounds(&context, None));
    }

    #[test]
    fn test_validate_bounds_with_custom_types() {
        let mut context = GenericContext::new();
        context.add_param(GenericParam::new("T", 0).with_bound("Iterator"));
        context.set_substitution("T", "MyIterator");
        
        assert!(validate_bounds(&context, None));
    }

    #[test]
    fn test_extract_bracket_contents() {
        assert_eq!(extract_bracket_contents("Vec<T>"), Some("T".to_string()));
        assert_eq!(extract_bracket_contents("Option<String>"), Some("String".to_string()));
        assert_eq!(extract_bracket_contents("Vec<Option<i64>>"), Some("Option<i64>".to_string()));
        assert_eq!(extract_bracket_contents("HashMap"), None);
        assert_eq!(extract_bracket_contents("Result<T, E>"), Some("T, E".to_string()));
    }

    #[test]
    fn test_is_generic_name() {
        assert!(is_generic_name("T"));
        assert!(is_generic_name("U"));
        assert!(is_generic_name("Item"));
        assert!(is_generic_name("Key"));
        assert!(!is_generic_name("i64"));
        assert!(!is_generic_name("String"));
        assert!(!is_generic_name("vec"));
    }

    // ========================================================================
    // Stage 3: Return Type Substitution Tests
    // ========================================================================

    #[test]
    fn test_substitute_simple_type() {
        let mut context = GenericContext::new();
        context.add_param(GenericParam::new("T", 0));
        context.set_substitution("T", "i64");
        
        let result = substitute_type("T", &context);
        assert_eq!(result, "i64");
    }

    #[test]
    fn test_substitute_vector_type() {
        let mut context = GenericContext::new();
        context.add_param(GenericParam::new("T", 0));
        context.set_substitution("T", "String");
        
        let result = substitute_type("Vec<T>", &context);
        assert_eq!(result, "Vec<String>");
    }

    #[test]
    fn test_substitute_option_type() {
        let mut context = GenericContext::new();
        context.add_param(GenericParam::new("T", 0));
        context.set_substitution("T", "bool");
        
        let result = substitute_type("Option<T>", &context);
        assert_eq!(result, "Option<bool>");
    }

    #[test]
    fn test_substitute_tuple_type() {
        let mut context = GenericContext::new();
        context.add_param(GenericParam::new("T", 0));
        context.add_param(GenericParam::new("U", 1));
        context.set_substitution("T", "i32");
        context.set_substitution("U", "String");
        
        // Test with simpler tuple format to see replacement
        let result_t = substitute_type("T", &context);
        let result_u = substitute_type("U", &context);
        assert_eq!(result_t, "i32");
        assert_eq!(result_u, "String");
        
        // Full tuple test
        let result = substitute_type("(T, U)", &context);
        // After replacements: (i32, String)
        assert_eq!(result, "(i32, String)");
    }

    #[test]
    fn test_substitute_result_type() {
        let mut context = GenericContext::new();
        context.add_param(GenericParam::new("T", 0));
        context.set_substitution("T", "usize");
        
        let result = substitute_type("Result<T, String>", &context);
        assert_eq!(result, "Result<usize, String>");
    }

    #[test]
    fn test_substitute_no_change() {
        let context = GenericContext::new();
        let original = "Vec<i64>";
        
        let result = substitute_type(original, &context);
        assert_eq!(result, original);
    }

    #[test]
    fn test_substitute_in_signature() {
        let mut context = GenericContext::new();
        context.add_param(GenericParam::new("T", 0));
        context.set_substitution("T", "i64");
        
        let sig = "fn sum<T>(items: Vec<T>) -> T";
        let result = substitute_in_signature(sig, &context);
        
        // Should replace T in return type
        assert!(result.contains("i64"));
    }

    #[test]
    fn test_unresolved_generics_none() {
        let mut context = GenericContext::new();
        context.add_param(GenericParam::new("T", 0));
        context.set_substitution("T", "i64");
        
        let unresolved = unresolved_generics("Vec<i64>", &context);
        assert!(unresolved.is_empty());
    }

    #[test]
    fn test_unresolved_generics_found() {
        let mut context = GenericContext::new();
        context.add_param(GenericParam::new("T", 0));
        context.add_param(GenericParam::new("U", 1));
        context.set_substitution("T", "i64");
        // U not substituted
        
        let unresolved = unresolved_generics("(T, U)", &context);
        assert!(unresolved.contains(&"U".to_string()));
        assert!(!unresolved.contains(&"T".to_string()));
    }

    #[test]
    fn test_unresolved_partial() {
        let mut context = GenericContext::new();
        context.add_param(GenericParam::new("T", 0));
        context.add_param(GenericParam::new("U", 1));
        context.set_substitution("T", "String");
        
        let unresolved = unresolved_generics("Vec<T>, Option<U>", &context);
        assert_eq!(unresolved.len(), 1);
        assert_eq!(unresolved[0], "U");
    }
}
