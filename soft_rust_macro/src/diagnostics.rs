/// Phase 6: Diagnostics Module
/// 
/// Provides user-friendly error messages for DSL parse errors, type mismatches,
/// and validation failures. Each error includes:
/// - Clear problem statement
/// - Location and context
/// - Actionable suggestions
/// - Related documentation links

use std::fmt;

/// Error severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Error => write!(f, "error"),
            Severity::Warning => write!(f, "warning"),
        }
    }
}

/// Parse errors (E0001-E0010)
#[derive(Debug, Clone)]
pub struct ParseError {
    pub code: &'static str,
    pub message: String,
    pub context: String,
    pub suggestion: Option<String>,
    pub note: Option<String>,
}

/// Type errors (E0100-E0110)
#[derive(Debug, Clone)]
pub struct TypeError {
    pub code: &'static str,
    pub variable: String,
    pub expected: String,
    pub got: String,
    pub suggestion: Option<String>,
}

/// Validation errors (E0200-E0210)
#[derive(Debug, Clone)]
pub struct ValidationError {
    pub code: &'static str,
    pub message: String,
    pub hint: Option<String>,
    pub fix: Option<String>,
}

/// All DSL errors
#[derive(Debug, Clone)]
pub enum DslError {
    Parse(ParseError),
    Type(TypeError),
    Validation(ValidationError),
}

impl DslError {
    /// Format error as compiler-like output
    pub fn format_message(&self) -> String {
        match self {
            DslError::Parse(err) => format_parse_error(err),
            DslError::Type(err) => format_type_error(err),
            DslError::Validation(err) => format_validation_error(err),
        }
    }

    /// Add context to error
    pub fn with_context(mut self, context: String) -> Self {
        match &mut self {
            DslError::Parse(err) => {
                err.context = context;
                self
            }
            _ => self,
        }
    }

    /// Add suggestion to error
    pub fn with_suggestion(mut self, suggestion: String) -> Self {
        match &mut self {
            DslError::Parse(err) => {
                err.suggestion = Some(suggestion);
                self
            }
            DslError::Type(err) => {
                err.suggestion = Some(suggestion);
                self
            }
            DslError::Validation(err) => {
                err.fix = Some(suggestion);
                self
            }
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            DslError::Parse(err) => err.code,
            DslError::Type(err) => err.code,
            DslError::Validation(err) => err.code,
        }
    }
}

// ============================================================================
// ERROR CONSTRUCTORS
// ============================================================================

pub fn unexpected_token(token: &str, context: &str) -> DslError {
    DslError::Parse(ParseError {
        code: "E0001",
        message: format!("Unexpected token in DSL: {}", token),
        context: context.to_string(),
        suggestion: None,
        note: None,
    })
}

pub fn expected_token(expected: &str, got: &str, context: &str) -> DslError {
    DslError::Parse(ParseError {
        code: "E0002",
        message: format!("Expected {} but got {}", expected, got),
        context: context.to_string(),
        suggestion: None,
        note: None,
    })
}

pub fn unclosed_delimiter(delimiter: &str) -> DslError {
    DslError::Parse(ParseError {
        code: "E0003",
        message: format!("Unclosed {} in DSL block", delimiter),
        context: "parsing expression".to_string(),
        suggestion: Some(format!("Add closing {}", match delimiter {
            "{" => "}",
            "[" => "]",
            "(" => ")",
            _ => delimiter,
        })),
        note: None,
    })
}

pub fn invalid_number(value: &str) -> DslError {
    DslError::Parse(ParseError {
        code: "E0004",
        message: format!("Invalid number format: {}", value),
        context: "parsing literal".to_string(),
        suggestion: None,
        note: Some("Numbers must be valid i64 or f64".to_string()),
    })
}

pub fn unterminated_string() -> DslError {
    DslError::Parse(ParseError {
        code: "E0005",
        message: "Unterminated string literal".to_string(),
        context: "parsing string".to_string(),
        suggestion: Some("Add closing quote: \"...\"".to_string()),
        note: None,
    })
}

pub fn type_mismatch(variable: &str, expected: &str, got: &str) -> DslError {
    DslError::Type(TypeError {
        code: "E0100",
        variable: variable.to_string(),
        expected: expected.to_string(),
        got: got.to_string(),
        suggestion: None,
    })
}

pub fn unknown_type(type_name: &str) -> DslError {
    DslError::Type(TypeError {
        code: "E0101",
        variable: "".to_string(),
        expected: "i64, f64, bool, String, or Vec".to_string(),
        got: type_name.to_string(),
        suggestion: Some(format!("Supported types: i64, f64, bool, String, Vec")),
    })
}

pub fn invalid_identifier(ident: &str) -> DslError {
    DslError::Validation(ValidationError {
        code: "E0200",
        message: format!("Invalid variable name: {}", ident),
        hint: Some("Variable names must start with a letter or underscore".to_string()),
        fix: None,
    })
}

pub fn duplicate_binding(name: &str) -> DslError {
    DslError::Validation(ValidationError {
        code: "E0201",
        message: format!("Duplicate variable binding: {}", name),
        hint: Some("Each variable can only be defined once per block".to_string()),
        fix: Some(format!("Use a different name, or reassign: {} = new_value;", name)),
    })
}

pub fn closure_not_supported() -> DslError {
    DslError::Parse(ParseError {
        code: "E0001",
        message: "Closures not yet supported in DSL".to_string(),
        context: "parsing closure".to_string(),
        suggestion: Some("Closures will be supported in Phase 7".to_string()),
        note: Some("For now, use method calls instead".to_string()),
    })
}

// ============================================================================
// ERROR FORMATTING
// ============================================================================

fn format_parse_error(err: &ParseError) -> String {
    let mut output = format!("error[{}]: {}\n", err.code, err.message);
    output.push_str(&format!("  context: {}\n", err.context));
    
    if let Some(ref suggestion) = err.suggestion {
        output.push_str(&format!("  help: {}\n", suggestion));
    }
    if let Some(ref note) = err.note {
        output.push_str(&format!("  note: {}\n", note));
    }
    
    output
}

fn format_type_error(err: &TypeError) -> String {
    let mut output = format!("error[{}]: Type mismatch\n", err.code);
    
    if !err.variable.is_empty() {
        output.push_str(&format!("  variable: {}\n", err.variable));
    }
    output.push_str(&format!("  expected: {}\n", err.expected));
    output.push_str(&format!("  got: {}\n", err.got));
    
    if let Some(ref suggestion) = err.suggestion {
        output.push_str(&format!("  help: {}\n", suggestion));
    }
    
    output
}

fn format_validation_error(err: &ValidationError) -> String {
    let mut output = format!("error[{}]: {}\n", err.code, err.message);
    
    if let Some(ref hint) = err.hint {
        output.push_str(&format!("  hint: {}\n", hint));
    }
    if let Some(ref fix) = err.fix {
        output.push_str(&format!("  fix: {}\n", fix));
    }
    
    output
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_error_formatting() {
        let err = unexpected_token("||", "in assignment")
            .with_suggestion("Use a method call instead".to_string());
        
        let msg = err.format_message();
        assert!(msg.contains("E0001"));
        assert!(msg.contains("Unexpected token"));
        assert!(msg.contains("||"));
    }

    #[test]
    fn test_type_error_formatting() {
        let err = type_mismatch("x", "i64", "f64");
        let msg = err.format_message();
        assert!(msg.contains("E0100"));
        assert!(msg.contains("Type mismatch"));
    }

    #[test]
    fn test_closure_error_has_suggestion() {
        let err = closure_not_supported();
        let msg = err.format_message();
        assert!(msg.contains("Phase 7"));
        assert!(msg.contains("method call"));
    }

    #[test]
    fn test_error_with_context() {
        let err = unexpected_token("|", "after assignment")
            .with_context("parsing expression".to_string());
        
        let msg = err.format_message();
        assert!(msg.contains("parsing expression"));
    }

    #[test]
    fn test_unknown_type_suggestion() {
        let err = unknown_type("HashMap");
        let msg = err.format_message();
        assert!(msg.contains("HashMap"));
        assert!(msg.contains("i64"));
        assert!(msg.contains("Vec"));
    }

    #[test]
    fn test_duplicate_binding_has_fix() {
        let err = duplicate_binding("x");
        let msg = err.format_message();
        assert!(msg.contains("x"));
        assert!(msg.contains("fix:"));
    }

    #[test]
    fn test_error_code_accessor() {
        assert_eq!(unexpected_token("x", "").code(), "E0001");
        assert_eq!(type_mismatch("x", "", "").code(), "E0100");
        assert_eq!(invalid_identifier("1x").code(), "E0200");
    }

    #[test]
    fn test_error_chain() {
        let err = unexpected_token("||", "assignment")
            .with_suggestion("Use method instead".to_string());
        
        let msg = err.format_message();
        assert!(msg.contains("Unexpected"));
        assert!(msg.contains("||"));
        assert!(msg.contains("method"));
    }
}
