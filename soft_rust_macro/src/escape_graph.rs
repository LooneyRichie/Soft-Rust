/// Flow-Sensitive Escape Analysis
/// 
/// Determines whether bindings escape their defining scope and at what level.
/// This enables optimization: non-escaping bindings don't need Rc wrapping.

use std::collections::{HashMap, HashSet};
use syn::{Block, Stmt, Expr, LocalInit, Pat};

/// Represents how a binding escapes (or doesn't) its scope
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[allow(dead_code)]
pub enum EscapeLevel {
    /// Variable never leaves its local scope (safe to use direct binding)
    NoEscape = 0,
    
    /// Variable captured in closure, but closure doesn't escape scope
    /// (safe to use Rc without RefCell)
    ConditionalEscape = 1,
    
    /// Variable captured in closure that's stored/returned/persists
    /// (needs full Rc<RefCell<T>> for mutation)
    FullEscape = 2,
}

impl EscapeLevel {
    /// Returns true if this level requires Rc wrapping
    #[allow(dead_code)]
    pub fn needs_rc(&self) -> bool {
        *self != EscapeLevel::NoEscape
    }
    
    /// Returns true if this level requires RefCell (interior mutability)
    #[allow(dead_code)]
    pub fn needs_refcell(&self) -> bool {
        *self == EscapeLevel::FullEscape
    }
}

/// Result of analyzing escapes in a block
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct EscapeAnalysisResult {
    /// Map: binding_name -> escape_level
    pub escape_levels: HashMap<String, EscapeLevel>,
    
    /// Map: binding_name -> set of closures that capture it
    pub capture_graph: HashMap<String, HashSet<String>>,
    
    /// Map: closure_name -> whether it's stored/returned
    pub stored_closures: HashSet<String>,
}

impl EscapeAnalysisResult {
    /// Get escape level for a binding, defaults to NoEscape if not found
    #[allow(dead_code)]
    pub fn get_level(&self, name: &str) -> EscapeLevel {
        self.escape_levels.get(name).copied().unwrap_or(EscapeLevel::NoEscape)
    }
    
    /// Returns true if binding needs Rc wrapping
    #[allow(dead_code)]
    pub fn needs_rc(&self, name: &str) -> bool {
        self.get_level(name).needs_rc()
    }
    
    /// Returns true if binding needs RefCell wrapping
    #[allow(dead_code)]
    pub fn needs_refcell(&self, name: &str) -> bool {
        self.get_level(name).needs_refcell()
    }
}

/// Analyzes a block to determine escape levels for all bindings
#[allow(dead_code)]
pub fn analyze_escapes(block: &Block) -> EscapeAnalysisResult {
    let mut analyzer = EscapeAnalyzer::new();
    analyzer.visit_block(block);
    analyzer.compute_escape_levels()
}

/// Internal analyzer that performs the three-pass algorithm
struct EscapeAnalyzer {
    /// Bindings defined in this scope
    bindings: HashSet<String>,
    
    /// Map: binding -> closures that capture it
    capture_graph: HashMap<String, HashSet<String>>,
    
    /// Closures defined in this scope
    closures: HashSet<String>,
    
    /// Map: closure_name -> is_stored (at top level, not in conditional)
    stored_closures: HashSet<String>,
    
    /// Map: closure_name -> defined_in_conditional
    conditional_closures: HashSet<String>,
    
    /// Counter for generating unique closure names
    closure_counter: usize,
    
    /// Track whether we're inside a conditional block
    in_conditional: bool,
}

impl EscapeAnalyzer {
    fn new() -> Self {
        Self {
            bindings: HashSet::new(),
            capture_graph: HashMap::new(),
            closures: HashSet::new(),
            stored_closures: HashSet::new(),
            conditional_closures: HashSet::new(),
            closure_counter: 0,
            in_conditional: false,
        }
    }
    
    fn fresh_closure_name(&mut self) -> String {
        let name = format!("__closure_{}", self.closure_counter);
        self.closure_counter += 1;
        name
    }
    
    /// Visit block and collect bindings and escapes
    fn visit_block(&mut self, block: &Block) {
        for stmt in &block.stmts {
            self.visit_stmt(stmt);
        }
    }
    
    /// Visit statement and look for bindings and escapes
    #[allow(dead_code)]
    fn visit_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            // Local binding: let x = ... or let c = || { ... }
            Stmt::Local(local) => {
                if let Some(LocalInit { expr, .. }) = &local.init {
                    // Check if this is a closure binding
                    if matches!(&**expr, Expr::Closure(_)) {
                        // This closure is stored in a binding
                        let closure_name = self.fresh_closure_name();
                        self.closures.insert(closure_name.clone());
                        
                        // Only mark as fully stored if NOT in conditional
                        if !self.in_conditional {
                            self.stored_closures.insert(closure_name.clone());
                        } else {
                            self.conditional_closures.insert(closure_name.clone());
                        }
                        
                        if let Expr::Closure(closure) = &**expr {
                            self.visit_closure_body(&closure.body, &closure_name);
                        }
                    } else {
                        // Regular binding
                        if let Pat::Ident(pat_ident) = &local.pat {
                            self.bindings.insert(pat_ident.ident.to_string());
                        }
                        // Check if init expression contains closures
                        self.visit_expr(expr);
                    }
                } else if let Pat::Ident(pat_ident) = &local.pat {
                    // Binding without init
                    self.bindings.insert(pat_ident.ident.to_string());
                }
            }
            
            // Expression statement (could be assignment or closure definition)
            Stmt::Expr(expr, _) => {
                self.visit_expr(expr);
            }
            
            // Other statements (empty, macro, etc.)
            _ => {}
        }
    }
    
    /// Visit expression and look for closures, stored values, returns
    #[allow(dead_code)]
    fn visit_expr(&mut self, expr: &Expr) {
        match expr {
            // Closure definition: || { ... }
            Expr::Closure(closure) => {
                let closure_name = self.fresh_closure_name();
                self.closures.insert(closure_name.clone());
                
                // Record captured variables (those referenced in closure)
                self.visit_closure_body(&closure.body, &closure_name);
            }
            
            // Assignment to binding: x = closure
            // This marks the closure as "stored"
            Expr::Assign(assign) => {
                if let Expr::Closure(closure) = &*assign.right {
                    let closure_name = self.fresh_closure_name();
                    self.closures.insert(closure_name.clone());
                    self.stored_closures.insert(closure_name.clone());
                    self.visit_closure_body(&closure.body, &closure_name);
                } else {
                    self.visit_expr(&assign.right);
                }
                self.visit_expr(&assign.left);
            }
            
            // If statement: can contain conditional escapes
            Expr::If(if_expr) => {
                self.visit_expr(&if_expr.cond);
                let was_conditional = self.in_conditional;
                self.in_conditional = true;
                self.visit_block(&if_expr.then_branch);
                if let Some((_, else_branch)) = &if_expr.else_branch {
                    self.visit_expr(else_branch);
                }
                self.in_conditional = was_conditional;
            }
            
            // While loop
            Expr::While(while_expr) => {
                self.visit_expr(&while_expr.cond);
                let was_conditional = self.in_conditional;
                self.in_conditional = true;
                self.visit_block(&while_expr.body);
                self.in_conditional = was_conditional;
            }
            
            // For loop
            Expr::ForLoop(for_loop) => {
                if let Pat::Ident(pat_ident) = for_loop.pat.as_ref() {
                    self.bindings.insert(pat_ident.ident.to_string());
                }
                self.visit_expr(&for_loop.expr);
                let was_conditional = self.in_conditional;
                self.in_conditional = true;
                self.visit_block(&for_loop.body);
                self.in_conditional = was_conditional;
            }
            
            // Loop
            Expr::Loop(loop_expr) => {
                let was_conditional = self.in_conditional;
                self.in_conditional = true;
                self.visit_block(&loop_expr.body);
                self.in_conditional = was_conditional;
            }
            
            // Block
            Expr::Block(block_expr) => {
                self.visit_block(&block_expr.block);
            }
            
            // Binary operations: recurse on both sides
            Expr::Binary(binary) => {
                self.visit_expr(&binary.left);
                self.visit_expr(&binary.right);
            }
            
            // Unary operations
            Expr::Unary(unary) => {
                self.visit_expr(&unary.expr);
            }
            
            // Method calls: recurse on receiver and args
            Expr::MethodCall(method_call) => {
                self.visit_expr(&method_call.receiver);
                for arg in &method_call.args {
                    self.visit_expr(arg);
                }
            }
            
            // Function calls: recurse on args
            Expr::Call(call) => {
                self.visit_expr(&call.func);
                for arg in &call.args {
                    self.visit_expr(arg);
                }
            }
            
            // Other expressions: just traverse children
            Expr::Return(ret) => {
                if let Some(expr) = &ret.expr {
                    self.visit_expr(expr);
                }
            }
            
            Expr::Match(match_expr) => {
                self.visit_expr(&match_expr.expr);
                for arm in &match_expr.arms {
                    self.visit_expr(&arm.body);
                }
            }
            
            // Default: no special handling needed
            _ => {}
        }
    }
    
    /// Visit closure body and record what it captures
    fn visit_closure_body(&mut self, body: &Expr, closure_name: &str) {
        // For now, do a simple conservative analysis:
        // Assume closure captures any binding mentioned in its body
        self.collect_referenced_bindings(body, closure_name);
    }
    
    /// Collect all bindings referenced in an expression
    fn collect_referenced_bindings(&mut self, expr: &Expr, closure_name: &str) {
        match expr {
            // Direct path reference: x, obj.field, etc.
            Expr::Path(path) => {
                if let Some(segment) = path.path.segments.last() {
                    let name = segment.ident.to_string();
                    if self.bindings.contains(&name) {
                        self.capture_graph
                            .entry(name)
                            .or_insert_with(HashSet::new)
                            .insert(closure_name.to_string());
                    }
                }
            }
            
            // Recurse on sub-expressions
            Expr::Binary(binary) => {
                self.collect_referenced_bindings(&binary.left, closure_name);
                self.collect_referenced_bindings(&binary.right, closure_name);
            }
            
            Expr::Unary(unary) => {
                self.collect_referenced_bindings(&unary.expr, closure_name);
            }
            
            Expr::MethodCall(method_call) => {
                self.collect_referenced_bindings(&method_call.receiver, closure_name);
                for arg in &method_call.args {
                    self.collect_referenced_bindings(arg, closure_name);
                }
            }
            
            Expr::Call(call) => {
                for arg in &call.args {
                    self.collect_referenced_bindings(arg, closure_name);
                }
            }
            
            Expr::Block(block_expr) => {
                for stmt in &block_expr.block.stmts {
                    if let Stmt::Expr(e, _) = stmt {
                        self.collect_referenced_bindings(e, closure_name);
                    }
                }
            }
            
            Expr::If(if_expr) => {
                self.collect_referenced_bindings(&if_expr.cond, closure_name);
                for stmt in &if_expr.then_branch.stmts {
                    if let Stmt::Expr(e, _) = stmt {
                        self.collect_referenced_bindings(e, closure_name);
                    }
                }
                if let Some((_, else_expr)) = &if_expr.else_branch {
                    self.collect_referenced_bindings(else_expr, closure_name);
                }
            }
            
            _ => {}
        }
    }
    
    /// Compute final escape levels after analysis
    fn compute_escape_levels(self) -> EscapeAnalysisResult {
        let mut escape_levels = HashMap::new();
        
        // For each binding, determine its escape level
        for binding in &self.bindings {
            let level = if let Some(capture_set) = self.capture_graph.get(binding) {
                // This binding is captured in at least one closure
                // Check escape level of capturing closures
                let has_fully_stored = capture_set
                    .iter()
                    .any(|closure_name| self.stored_closures.contains(closure_name));
                
                let has_conditional = capture_set
                    .iter()
                    .any(|closure_name| self.conditional_closures.contains(closure_name));
                
                if has_fully_stored {
                    // At least one capturing closure is fully stored -> FullEscape
                    EscapeLevel::FullEscape
                } else if has_conditional {
                    // At least one capturing closure is conditional -> ConditionalEscape
                    EscapeLevel::ConditionalEscape
                } else {
                    // Captured but not in stored or conditional closure -> NoEscape
                    EscapeLevel::NoEscape
                }
            } else {
                // Not captured in any closure -> NoEscape
                EscapeLevel::NoEscape
            };
            
            escape_levels.insert(binding.clone(), level);
        }
        
        EscapeAnalysisResult {
            escape_levels,
            capture_graph: self.capture_graph,
            stored_closures: self.stored_closures,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    // Helper to create test cases
    fn parse_block(code: &str) -> Block {
        syn::parse_str::<syn::Block>(&format!("{{ {} }}", code))
            .expect("Failed to parse block")
    }
    
    #[test]
    fn test_no_escape() {
        let block = parse_block("let x = 1; let y = x + 2;");
        let result = analyze_escapes(&block);
        
        assert_eq!(result.get_level("x"), EscapeLevel::NoEscape);
        assert_eq!(result.get_level("y"), EscapeLevel::NoEscape);
    }
    
    #[test]
    fn test_conditional_escape() {
        // Closure is defined but not stored outside conditional
        let block = parse_block(
            "let x = 1; if true { let c = || { x }; } "
        );
        let result = analyze_escapes(&block);
        
        assert_eq!(result.get_level("x"), EscapeLevel::ConditionalEscape);
    }
    
    #[test]
    fn test_full_escape() {
        // Closure is stored in a binding
        let block = parse_block("let x = 1; let c = || { x };");
        let result = analyze_escapes(&block);
        
        assert_eq!(result.get_level("x"), EscapeLevel::FullEscape);
    }
}
