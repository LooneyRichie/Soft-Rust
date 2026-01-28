use proc_macro::TokenStream;
use quote::quote;
use proc_macro2::{TokenStream as TokenStream2, Span};

// ============================================================================
// PHASE 1: DSL PARSER - Hand-written recursive descent parser
// Accepts: soft! { x = 1; y = 2.5; sum = x + y; items = [1, 2, 3]; }
// ============================================================================

// Phase 6: Structured error handling with helpful messages
#[derive(Debug, Clone)]
struct ParseError {
    code: &'static str,
    message: String,
    suggestion: Option<String>,
}

impl ParseError {
    fn unexpected_token(token: &str, context: &str) -> Self {
        ParseError {
            code: "E0002",
            message: format!("Unexpected token '{}' in {}", token, context),
            suggestion: match token {
                "[" => Some("Did you mean to start an array? Use `[elem1, elem2, ...]`".to_string()),
                "=" => Some("Did you mean to assign a variable? Use `var = value;`".to_string()),
                _ => None,
            },
        }
    }

    fn expected_token(expected: &str, got: Option<&DslToken>) -> Self {
        let got_str = match got {
            Some(t) => format!("{:?}", t),
            None => "end of input".to_string(),
        };
        ParseError {
            code: "E0001",
            message: format!("Expected '{}', but found '{}'", expected, got_str),
            suggestion: None,
        }
    }

    fn unclosed_delimiter(delim: &str) -> Self {
        ParseError {
            code: "E0003",
            message: format!("Unclosed '{}' delimiter", delim),
            suggestion: Some(format!("Make sure to close with '{}'", match delim {
                "{" => "}",
                "[" => "]",
                "(" => ")",
                _ => delim,
            })),
        }
    }

    fn format_message(&self) -> String {
        let mut msg = format!("error[{}]: {}", self.code, self.message);
        if let Some(suggestion) = &self.suggestion {
            msg.push_str(&format!("\n  hint: {}", suggestion));
        }
        msg
    }
}

/// DSL Token types
#[derive(Debug, Clone, PartialEq)]
enum DslToken {
    Ident(String),
    Integer(i64),
    Float(f64),
    String(String),
    Assign,           // =
    Colon,            // : (PHASE 4: Type annotation)
    Semicolon,         // ;
    LBrace,            // {
    RBrace,            // }
    LBracket,          // [
    RBracket,          // ]
    LParen,            // (
    RParen,            // )
    Pipe,              // |
    Plus,              // +
    Minus,             // -
    Star,              // *
    Slash,             // /
    Percent,           // %
    Dot,               // .
    Comma,             // ,
    True,
    False,
}

/// DSL Lexer - Tokenizes DSL input
struct Lexer {
    input: Vec<char>,
    pos: usize,
}

impl Lexer {
    fn new(input: &str) -> Self {
        Lexer {
            input: input.chars().collect(),
            pos: 0,
        }
    }

    fn current(&self) -> Option<char> {
        if self.pos < self.input.len() {
            Some(self.input[self.pos])
        } else {
            None
        }
    }

    fn peek(&self) -> Option<char> {
        if self.pos + 1 < self.input.len() {
            Some(self.input[self.pos + 1])
        } else {
            None
        }
    }

    fn advance(&mut self) {
        self.pos += 1;
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.current() {
            if c.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn read_number(&mut self) -> DslToken {
        let mut num = String::new();
        while let Some(c) = self.current() {
            if c.is_numeric() {
                num.push(c);
                self.advance();
            } else if c == '.' && self.peek().map_or(false, |p| p.is_numeric()) {
                num.push(c);
                self.advance();
                // Read decimal part
                while let Some(c) = self.current() {
                    if c.is_numeric() {
                        num.push(c);
                        self.advance();
                    } else {
                        break;
                    }
                }
                return DslToken::Float(num.parse().unwrap_or(0.0));
            } else {
                break;
            }
        }
        DslToken::Integer(num.parse().unwrap_or(0))
    }

    fn read_ident(&mut self) -> DslToken {
        let mut ident = String::new();
        while let Some(c) = self.current() {
            if c.is_alphanumeric() || c == '_' {
                ident.push(c);
                self.advance();
            } else {
                break;
            }
        }

        match ident.as_str() {
            "true" => DslToken::True,
            "false" => DslToken::False,
            _ => DslToken::Ident(ident),
        }
    }

    fn read_string(&mut self, quote: char) -> DslToken {
        self.advance(); // skip opening quote
        let mut s = String::new();
        while let Some(c) = self.current() {
            if c == quote {
                self.advance();
                break;
            }
            s.push(c);
            self.advance();
        }
        DslToken::String(s)
    }

    fn next_token(&mut self) -> Option<DslToken> {
        self.skip_whitespace();
        match self.current() {
            None => None,
            Some('=') => {
                self.advance();
                Some(DslToken::Assign)
            }
            Some(':') => {
                self.advance();
                Some(DslToken::Colon)
            }
            Some(';') => {
                self.advance();
                Some(DslToken::Semicolon)
            }
            Some('{') => {
                self.advance();
                Some(DslToken::LBrace)
            }
            Some('}') => {
                self.advance();
                Some(DslToken::RBrace)
            }
            Some('[') => {
                self.advance();
                Some(DslToken::LBracket)
            }
            Some(']') => {
                self.advance();
                Some(DslToken::RBracket)
            }
            Some('(') => {
                self.advance();
                Some(DslToken::LParen)
            }
            Some(')') => {
                self.advance();
                Some(DslToken::RParen)
            }
            Some('|') => {
                self.advance();
                Some(DslToken::Pipe)
            }
            Some('+') => {
                self.advance();
                Some(DslToken::Plus)
            }
            Some('-') => {
                self.advance();
                Some(DslToken::Minus)
            }
            Some('*') => {
                self.advance();
                Some(DslToken::Star)
            }
            Some('/') => {
                self.advance();
                Some(DslToken::Slash)
            }
            Some('%') => {
                self.advance();
                Some(DslToken::Percent)
            }
            Some('.') => {
                self.advance();
                Some(DslToken::Dot)
            }
            Some(',') => {
                self.advance();
                Some(DslToken::Comma)
            }
            Some('"') => Some(self.read_string('"')),
            Some('\'') => Some(self.read_string('\'')),
            Some(c) if c.is_numeric() => Some(self.read_number()),
            Some(c) if c.is_alphabetic() || c == '_' => Some(self.read_ident()),
            Some(_) => {
                self.advance();
                self.next_token()
            }
        }
    }

    fn tokenize(&mut self) -> Vec<DslToken> {
        let mut tokens = vec![];
        while let Some(token) = self.next_token() {
            tokens.push(token);
        }
        tokens
    }
}

/// DSL Type annotation - PHASE 4
#[derive(Debug, Clone, PartialEq)]
enum DslType {
    I64,
    F64,
    Bool,
    String,
    Vec(Box<DslType>),
}

impl DslType {
    /// Parse a type name
    fn from_ident(ident: &str) -> Option<Self> {
        match ident {
            "i64" => Some(DslType::I64),
            "f64" => Some(DslType::F64),
            "bool" => Some(DslType::Bool),
            "String" => Some(DslType::String),
            "Vec" => Some(DslType::Vec(Box::new(DslType::I64))), // Default inner type
            _ => None,
        }
    }

    /// PHASE 4: Infer type from an expression
    fn infer_from_expr(expr: &DslExpr) -> Self {
        match expr {
            DslExpr::Integer(_) => DslType::I64,
            DslExpr::Float(_) => DslType::F64,
            DslExpr::String(_) => DslType::String,
            DslExpr::Bool(_) => DslType::Bool,
            DslExpr::Array(elems) => {
                if elems.is_empty() {
                    // Empty array defaults to Vec<i64> but could be inferred from context
                    DslType::Vec(Box::new(DslType::I64))
                } else {
                    // Infer from first element, but validate all elements match
                    let elem_type = DslType::infer_from_expr(&elems[0]);
                    
                    // PHASE 4: Improved array type handling
                    // Check if all elements have compatible types
                    for elem in &elems[1..] {
                        let elem_inferred = DslType::infer_from_expr(elem);
                        // Allow mixed numeric types (i64 and f64) in arrays for now
                        if !Self::types_compatible_in_array(&elem_type, &elem_inferred) {
                            // If types don't match, use f64 as common type for numerics
                            if matches!((&elem_type, &elem_inferred), 
                                       (DslType::I64, DslType::F64) | (DslType::F64, DslType::I64)) {
                                return DslType::Vec(Box::new(DslType::F64));
                            }
                        }
                    }
                    
                    DslType::Vec(Box::new(elem_type))
                }
            }
            DslExpr::Ident(_) => DslType::I64, // Conservative default for identifiers
            DslExpr::BinOp { left, op: _, right } => {
                let left_type = DslType::infer_from_expr(left);
                let right_type = DslType::infer_from_expr(right);
                
                // PHASE 4: Smart type promotion for binary operations
                // Return the "wider" type: f64 > i64
                match (&left_type, &right_type) {
                    (DslType::F64, _) | (_, DslType::F64) => DslType::F64,
                    (DslType::I64, DslType::I64) => DslType::I64,
                    _ => DslType::I64,
                }
            }
            DslExpr::MethodCall { object, method: _ } => {
                // PHASE 4: Better handling of method calls
                // For now, return the object's type
                // In future phases, could track method return types
                DslType::infer_from_expr(object)
            }
        }
    }

    /// PHASE 4: Helper to check if types are compatible in array context
    fn types_compatible_in_array(t1: &DslType, t2: &DslType) -> bool {
        match (t1, t2) {
            // Same types always compatible
            (t1, t2) if t1 == t2 => true,
            // Numeric types can mix (will promote to f64)
            (DslType::I64, DslType::F64) | (DslType::F64, DslType::I64) => true,
            // Everything else is incompatible
            _ => false,
        }
    }

    /// PHASE 4: Check if an expression is compatible with this type
    /// Returns Ok(()) if compatible, Err with message if not
    fn validate_expr(&self, expr: &DslExpr) -> Result<(), String> {
        let inferred = DslType::infer_from_expr(expr);
        
        // Exact type match - always allowed
        if self == &inferred {
            return Ok(());
        }

        // PHASE 4: Coercion rules - numeric promotion
        match (self, &inferred) {
            // i64 -> f64 coercion allowed (safe numeric promotion)
            (DslType::F64, DslType::I64) => Ok(()),
            
            // Vec element type flexibility
            (DslType::Vec(inner_expected), DslType::Vec(inner_inferred)) => {
                if inner_expected == inner_inferred {
                    Ok(())
                } else {
                    Err(format!(
                        "Vector element type mismatch: expected Vec<{:?}>, got Vec<{:?}>",
                        inner_expected, inner_inferred
                    ))
                }
            }

            // Type mismatch - incompatible types
            _ => {
                Err(format!(
                    "Type mismatch: variable annotated as {:?}, but expression is {:?}",
                    self, inferred
                ))
            }
        }
    }

    /// PHASE 4: Check compatibility between two types for operations
    #[allow(dead_code)]
    fn is_compatible_with(&self, other: &DslType) -> bool {
        if self == other {
            return true;
        }
        // Allow i64 and f64 to mix in operations
        matches!(
            (self, other),
            (DslType::I64, DslType::F64) | (DslType::F64, DslType::I64)
        )
    }
}

/// DSL AST nodes
#[derive(Debug, Clone)]
enum DslExpr {
    Integer(i64),
    Float(f64),
    String(String),
    Bool(bool),
    Ident(String),
    BinOp {
        left: Box<DslExpr>,
        op: String,
        right: Box<DslExpr>,
    },
    Array(Vec<DslExpr>),
    MethodCall {
        object: Box<DslExpr>,
        method: String,
    },
}

#[derive(Debug, Clone)]
struct DslStatement {
    ident: String,
    annotation: Option<DslType>,  // PHASE 4: Optional type annotation
    expr: DslExpr,
}

#[derive(Debug, Clone)]
struct DslBlock {
    statements: Vec<DslStatement>,
}

/// DSL Parser - Parses tokens into AST
struct Parser {
    tokens: Vec<DslToken>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<DslToken>) -> Self {
        Parser { tokens, pos: 0 }
    }

    fn current(&self) -> Option<&DslToken> {
        self.tokens.get(self.pos)
    }

    #[allow(dead_code)]
    fn peek(&self) -> Option<&DslToken> {
        self.tokens.get(self.pos + 1)
    }

    fn advance(&mut self) {
        self.pos += 1;
    }

    fn expect(&mut self, expected: DslToken) -> Result<(), ParseError> {
        if self.current() == Some(&expected) {
            self.advance();
            Ok(())
        } else {
            let expected_str = match &expected {
                DslToken::Assign => "=",
                DslToken::Semicolon => ";",
                DslToken::LBrace => "{",
                DslToken::RBrace => "}",
                DslToken::LBracket => "[",
                DslToken::RBracket => "]",
                DslToken::LParen => "(",
                DslToken::RParen => ")",
                _ => "token",
            };
            Err(ParseError::expected_token(expected_str, self.current()))
        }
    }

    fn parse_primary(&mut self) -> Result<DslExpr, ParseError> {
        match self.current().cloned() {
            Some(DslToken::Integer(n)) => {
                self.advance();
                Ok(DslExpr::Integer(n))
            }
            Some(DslToken::Float(f)) => {
                self.advance();
                Ok(DslExpr::Float(f))
            }
            Some(DslToken::String(s)) => {
                self.advance();
                Ok(DslExpr::String(s))
            }
            Some(DslToken::True) => {
                self.advance();
                Ok(DslExpr::Bool(true))
            }
            Some(DslToken::False) => {
                self.advance();
                Ok(DslExpr::Bool(false))
            }
            Some(DslToken::Ident(name)) => {
                self.advance();
                Ok(DslExpr::Ident(name))
            }
            Some(DslToken::LBracket) => self.parse_array(),
            Some(DslToken::LParen) => {
                self.advance();
                let expr = self.parse_expr()?;
                self.expect(DslToken::RParen)?;
                Ok(expr)
            }
            Some(token) => Err(ParseError::unexpected_token(
                &format!("{:?}", token),
                "expression",
            )),
            None => Err(ParseError {
                code: "E0001",
                message: "Unexpected end of input".to_string(),
                suggestion: None,
            }),
        }
    }

    fn parse_postfix(&mut self) -> Result<DslExpr, ParseError> {
        let mut expr = self.parse_primary()?;

        loop {
            match self.current() {
                Some(DslToken::Dot) => {
                    self.advance();
                    if let Some(DslToken::Ident(method)) = self.current().cloned() {
                        self.advance();
                        self.expect(DslToken::LParen)?;
                        self.expect(DslToken::RParen)?;
                        expr = DslExpr::MethodCall {
                            object: Box::new(expr),
                            method,
                        };
                    } else {
                        return Err(ParseError {
                            code: "E0004",
                            message: "Expected method name after '.'".to_string(),
                            suggestion: Some("Method names must be valid identifiers".to_string()),
                        });
                    }
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    fn parse_term(&mut self) -> Result<DslExpr, ParseError> {
        let mut expr = self.parse_postfix()?;

        loop {
            match self.current() {
                Some(DslToken::Star) | Some(DslToken::Slash) | Some(DslToken::Percent) => {
                    let op = match self.current().unwrap() {
                        DslToken::Star => "*",
                        DslToken::Slash => "/",
                        DslToken::Percent => "%",
                        _ => unreachable!(),
                    };
                    self.advance();
                    let right = self.parse_postfix()?;
                    expr = DslExpr::BinOp {
                        left: Box::new(expr),
                        op: op.to_string(),
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    fn parse_expr(&mut self) -> Result<DslExpr, ParseError> {
        let mut expr = self.parse_term()?;

        loop {
            match self.current() {
                Some(DslToken::Plus) | Some(DslToken::Minus) => {
                    let op = match self.current().unwrap() {
                        DslToken::Plus => "+",
                        DslToken::Minus => "-",
                        _ => unreachable!(),
                    };
                    self.advance();
                    let right = self.parse_term()?;
                    expr = DslExpr::BinOp {
                        left: Box::new(expr),
                        op: op.to_string(),
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    fn parse_array(&mut self) -> Result<DslExpr, ParseError> {
        self.expect(DslToken::LBracket)?;
        let mut elements = vec![];

        while self.current() != Some(&DslToken::RBracket) {
            elements.push(self.parse_expr()?);
            if self.current() == Some(&DslToken::Comma) {
                self.advance();
            } else if self.current() != Some(&DslToken::RBracket) {
                return Err(ParseError {
                    code: "E0005",
                    message: "Expected ',' or ']' in array".to_string(),
                    suggestion: Some("Array elements must be separated by commas, e.g., [1, 2, 3]".to_string()),
                });
            }
        }

        self.expect(DslToken::RBracket)?;
        Ok(DslExpr::Array(elements))
    }

    fn parse_statement(&mut self) -> Result<DslStatement, ParseError> {
        let ident = match self.current().cloned() {
            Some(DslToken::Ident(n)) => n,
            _ => return Err(ParseError {
                code: "E0001",
                message: "Expected identifier at start of statement".to_string(),
                suggestion: Some("Variable names must start with a letter or underscore".to_string()),
            }),
        };
        self.advance();

        // PHASE 4: Parse optional type annotation `: Type`
        let annotation = if self.current() == Some(&DslToken::Colon) {
            self.advance();
            match self.current().cloned() {
                Some(DslToken::Ident(type_name)) => {
                    self.advance();
                    DslType::from_ident(&type_name)
                        .ok_or_else(|| ParseError {
                            code: "E0004",
                            message: format!("Unknown type: {}", type_name),
                            suggestion: Some("Valid types: i64, f64, bool, String, Vec".to_string()),
                        })?;
                    Some(DslType::from_ident(&type_name).unwrap())
                }
                _ => return Err(ParseError {
                    code: "E0001",
                    message: "Expected type name after ':'".to_string(),
                    suggestion: None,
                }),
            }
        } else {
            None
        };

        self.expect(DslToken::Assign)?;
        let expr = self.parse_expr()?;
        
        // Semicolon is optional (eat if present)
        if self.current() == Some(&DslToken::Semicolon) {
            self.advance();
        }

        Ok(DslStatement { ident, annotation, expr })
    }

    fn parse_block(&mut self) -> Result<DslBlock, ParseError> {
        self.expect(DslToken::LBrace)?;

        let mut statements = vec![];
        while self.current() != Some(&DslToken::RBrace) {
            statements.push(self.parse_statement()?);
            // Semicolon is optional (eat if present)
            if self.current() == Some(&DslToken::Semicolon) {
                self.advance();
            }
        }

        self.expect(DslToken::RBrace)?;
        Ok(DslBlock { statements })
    }
}

/// Transform DSL AST to Rust TokenStream
fn dsl_expr_to_tokens(expr: &DslExpr) -> TokenStream2 {
    match expr {
        DslExpr::Integer(n) => {
            let n = *n;
            quote! { #n }
        }
        DslExpr::Float(f) => {
            let f = *f;
            quote! { #f }
        }
        DslExpr::String(s) => quote! { #s.to_string() },
        DslExpr::Bool(b) => quote! { #b },
        DslExpr::Ident(name) => {
            let ident = syn::Ident::new(name, Span::call_site());
            quote! { #ident }
        }
        DslExpr::BinOp { left, op, right } => {
            let l = dsl_expr_to_tokens(left);
            let r = dsl_expr_to_tokens(right);
            match op.as_str() {
                "+" => quote! { (#l + #r) },
                "-" => quote! { (#l - #r) },
                "*" => quote! { (#l * #r) },
                "/" => quote! { (#l / #r) },
                "%" => quote! { (#l % #r) },
                _ => quote! { #l },
            }
        }
        DslExpr::Array(elements) => {
            let elems = elements.iter().map(dsl_expr_to_tokens);
            quote! { vec![#(#elems),*] }
        }
        DslExpr::MethodCall { object, method } => {
            let obj = dsl_expr_to_tokens(object);
            let method_ident = syn::Ident::new(method, Span::call_site());
            quote! { #obj.#method_ident() }
        }
    }
}

/// Main `soft!` macro - transforms DSL to Rust
#[proc_macro]
pub fn soft(input: TokenStream) -> TokenStream {
    let input_str = input.to_string();

    // Parse DSL
    let mut lexer = Lexer::new(&input_str);
    let tokens = lexer.tokenize();
    let mut parser = Parser::new(tokens);

    // If there are no tokens or first token isn't {, wrap the input in braces
    let block_result = if parser.tokens.is_empty() || parser.current() != Some(&DslToken::LBrace) {
        // Re-parse as if wrapped in braces
        let wrapped = format!("{{ {} }}", input_str);
        let mut lexer = Lexer::new(&wrapped);
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        parser.parse_block()
    } else {
        parser.parse_block()
    };

    match block_result {
        Ok(block) => {
            // PHASE 4: Validate types if annotations present
            let mut validation_errors = vec![];
            for stmt in &block.statements {
                if let Some(ref annotation) = stmt.annotation {
                    if let Err(msg) = annotation.validate_expr(&stmt.expr) {
                        validation_errors.push(format!(
                            "Variable '{}': {}",
                            stmt.ident, msg
                        ));
                    }
                }
            }

            // If there are validation errors, return compile_error
            if !validation_errors.is_empty() {
                let error_msg = format!("DSL Type Validation Errors:\n{}", validation_errors.join("\n"));
                return quote! {
                    compile_error!(#error_msg);
                }.into();
            }

            // Transform DSL block to Rust statements (without outer braces)
            let statements: Vec<_> = block
                .statements
                .iter()
                .map(|stmt| {
                    let ident = syn::Ident::new(&stmt.ident, Span::call_site());
                    let expr = dsl_expr_to_tokens(&stmt.expr);
                    
                    // PHASE 4: Generate type annotation if present
                    match &stmt.annotation {
                        Some(DslType::I64) => quote! { let #ident: i64 = #expr; },
                        Some(DslType::F64) => quote! { let #ident: f64 = #expr; },
                        Some(DslType::Bool) => quote! { let #ident: bool = #expr; },
                        Some(DslType::String) => quote! { let #ident: String = #expr; },
                        Some(DslType::Vec(_)) => quote! { let #ident: Vec<i64> = #expr; },
                        None => quote! { let #ident = #expr; },
                    }
                })
                .collect();

            // Return statements directly (not wrapped)
            let output = quote! {
                #(#statements)*
            };

            output.into()
        }
        Err(e) => {
            // Return compile error with diagnostics
            let formatted_error = e.format_message();
            quote! {
                compile_error!(#formatted_error);
            }
            .into()
        }
    }
}
