use proc_macro::TokenStream;
use quote::{quote, ToTokens};
use std::collections::{HashMap, HashSet};
use syn::{parse_macro_input, ItemFn, Stmt, Expr, ExprLit, Lit, Type, BinOp, visit::Visit};

// Phase 2: Constraint-based type inference module
mod constraints;

// Phase 3: Flow-sensitive escape analysis module
mod escape_graph;

// Phase 6: User-friendly error messages and diagnostics
mod diagnostics;

// Phase 7: Generics & Associated Types support
mod generics;

fn infer_type_from_lit(lit: &Lit) -> Type {
    match lit {
        Lit::Int(_) => syn::parse_str("i64").unwrap(),
        Lit::Float(_) => syn::parse_str("f64").unwrap(),
        Lit::Str(_) => syn::parse_str("String").unwrap(),
        Lit::Bool(_) => syn::parse_str("bool").unwrap(),
        _ => syn::parse_str("()").unwrap(),
    }
}

#[proc_macro_attribute]
pub fn soft_rust(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(item as ItemFn);

    let mut inferred: HashMap<String, Type> = HashMap::new();
    let mut new_stmts: Vec<Stmt> = Vec::new();

    // Phase 3: Escape analysis - determine which variables escape and at what level
    let escape_analysis = escape_graph::analyze_escapes(&input.block);
    
    // Legacy escape detection (for backward compatibility during Phase 3 transition)
    struct ClosureIdentCollector {
        set: HashSet<String>,
    }
    impl<'ast> Visit<'ast> for ClosureIdentCollector {
        fn visit_expr_closure(&mut self, i: &'ast syn::ExprClosure) {
            struct PathCollector<'a> { set: &'a mut HashSet<String> }
            impl<'ast, 'a> Visit<'ast> for PathCollector<'a> {
                fn visit_expr_path(&mut self, p: &'ast syn::ExprPath) {
                    if p.path.segments.len() == 1 {
                        self.set.insert(p.path.segments.first().unwrap().ident.to_string());
                    }
                    syn::visit::visit_expr_path(self, p);
                }
            }
            let mut pc = PathCollector { set: &mut self.set };
            syn::visit::visit_expr(&mut pc, &*i.body);
            syn::visit::visit_expr_closure(self, i);
        }
    }
    let mut coll = ClosureIdentCollector { set: HashSet::new() };
    syn::visit::visit_block(&mut coll, &input.block);
    // Use escape analysis if available, otherwise fall back to legacy detection
    let escapes = if !escape_analysis.escape_levels.is_empty() {
        escape_analysis.escape_levels
            .iter()
            .filter(|(_, level)| level.needs_rc())
            .map(|(name, _)| name.clone())
            .collect()
    } else {
        coll.set
    };

    // second pre-pass: collect mutated identifiers (assigned to after declaration)
    let mut mutated: HashSet<String> = HashSet::new();
    for stmt in input.block.stmts.iter() {
        if let Stmt::Expr(expr, _) = stmt {
            if let Expr::Assign(a) = expr {
                if let Expr::Path(p) = &*a.left {
                    if p.path.segments.len() == 1 {
                        mutated.insert(p.path.segments.first().unwrap().ident.to_string());
                    }
            // final pass: rewrite closures so captured `Rc`/`RefCell` vars are accessed correctly
                }
            }
        }
        // skip Local initializers — assignment statements are handled above
    }

    // Pre-collection phase: collect all expressions for constraint analysis
    let mut all_constraint_candidates: Vec<(String, Expr)> = Vec::new();
    for stmt in input.block.stmts.iter() {
        if let Stmt::Expr(expr, _) = stmt {
            if let Expr::Assign(assign) = expr {
                if let Expr::Path(left_path) = &*assign.left {
                    if left_path.path.segments.len() == 1 {
                        let ident = left_path.path.segments.first().unwrap().ident.to_string();
                        all_constraint_candidates.push((ident, (*assign.right).clone()));
                    }
                }
            }
        }
    }

    // Phase 2: Collect and solve type constraints from method calls (before processing statements)
    let constraint_refs: Vec<(String, &Expr)> = all_constraint_candidates
        .iter()
        .map(|(name, expr)| (name.clone(), expr))
        .collect();
    
    let constraints = constraints::collect_constraints(&input, &constraint_refs);
    let constraint_solution = constraints::solve(constraints);
    let mut constraint_type_map: HashMap<String, String> = HashMap::new();
    for (var, ty_str) in constraint_solution {
        constraint_type_map.insert(var, ty_str);
    }

    for stmt in input.block.stmts.into_iter() {
        // normalize expr (syn v2 uses `Stmt::Expr(expr, Option<;>)`)
        match &stmt {
            Stmt::Expr(expr, _) => {
                // handle simple assignments: ident = rhs
                if let Expr::Assign(assign) = expr {
                    // left must be a single-segment path
                    if let Expr::Path(left_path) = &*assign.left {
                        if left_path.path.segments.len() == 1 {
                            let ident = left_path.path.segments.first().unwrap().ident.clone();

                            // Case: array RHS (homogeneous -> Vec<T>, else -> Vec<SoftValue>)
                            if let Expr::Array(arr) = &*assign.right {
                                // collect element types when possible
                                let mut elem_tys: Vec<Option<Type>> = Vec::new();
                                for e in arr.elems.iter() {
                                    match e {
                                        Expr::Lit(ExprLit { lit, .. }) => elem_tys.push(Some(infer_type_from_lit(lit))),
                                        Expr::Path(p) if p.path.segments.len() == 1 => {
                                            let name = p.path.segments.first().unwrap().ident.to_string();
                                            elem_tys.push(inferred.get(&name).cloned());
                                        }
                                        _ => elem_tys.push(None),
                                    }
                                }

                                // determine if all element types are known and identical
                                let mut homogeneous = true;
                                let mut first_ty: Option<Type> = None;
                                for t in elem_tys.iter() {
                                    match (first_ty.as_ref(), t) {
                                        (None, Some(tt)) => first_ty = Some(tt.clone()),
                                        (Some(ft), Some(tt)) => {
                                            if ft.to_token_stream().to_string() != tt.to_token_stream().to_string() {
                                                homogeneous = false;
                                                break;
                                            }
                                        }
                                        _ => { homogeneous = false; break; }
                                    }
                                }

                                if homogeneous {
                                    let elem_ty = first_ty.unwrap_or(syn::parse_str::<Type>("()").unwrap());
                                    let elems_vec: Vec<_> = arr.elems.iter().collect();
                                    // Phase 3: Use escape level analysis for three-tier wrapping
                                    let escape_level = escape_analysis.escape_levels.get(&ident.to_string())
                                        .copied()
                                        .unwrap_or_else(|| {
                                            // Fallback to legacy detection for backward compatibility
                                            if mutated.contains(&ident.to_string()) {
                                                escape_graph::EscapeLevel::FullEscape
                                            } else if escapes.contains(&ident.to_string()) {
                                                escape_graph::EscapeLevel::ConditionalEscape
                                            } else {
                                                escape_graph::EscapeLevel::NoEscape
                                            }
                                        });
                                    let generated: Stmt = match escape_level {
                                        escape_graph::EscapeLevel::FullEscape => {
                                            syn::parse2(quote! {
                                                let #ident: std::rc::Rc<std::cell::RefCell<Vec<#elem_ty>>> = std::rc::Rc::new(std::cell::RefCell::new(vec![#(#elems_vec),*]));
                                            }).unwrap()
                                        }
                                        escape_graph::EscapeLevel::ConditionalEscape => {
                                            syn::parse2(quote! {
                                                let #ident: std::rc::Rc<Vec<#elem_ty>> = std::rc::Rc::new(vec![#(#elems_vec),*]);
                                            }).unwrap()
                                        }
                                        escape_graph::EscapeLevel::NoEscape => {
                                            syn::parse2(quote! {
                                                let #ident: Vec<#elem_ty> = vec![#(#elems_vec),*];
                                            }).unwrap()
                                        }
                                    };
                                    let vec_ty_src = format!("Vec<{}>", elem_ty.to_token_stream());
                                    let vec_ty = syn::parse_str::<Type>(&vec_ty_src).unwrap_or(syn::parse_str("Vec<()>").unwrap());
                                    // Phase 3: Store type based on escape level
                                    let stored_ty = match escape_level {
                                        escape_graph::EscapeLevel::FullEscape => {
                                            syn::parse_str::<Type>(&format!("std::rc::Rc<std::cell::RefCell<{}>>", vec_ty.to_token_stream())).unwrap()
                                        }
                                        escape_graph::EscapeLevel::ConditionalEscape => {
                                            syn::parse_str::<Type>(&format!("std::rc::Rc<{}>", vec_ty.to_token_stream())).unwrap()
                                        }
                                        escape_graph::EscapeLevel::NoEscape => { vec_ty }
                                    };
                                    inferred.insert(ident.to_string(), stored_ty);
                                    new_stmts.push(generated);
                                    continue;
                                } else {
                                    let elems_vec: Vec<_> = arr.elems.iter().collect();
                                    // Phase 3: Determine escape level for heterogeneous arrays
                                    let escape_level = escape_analysis.escape_levels.get(&ident.to_string())
                                        .copied()
                                        .unwrap_or_else(|| {
                                            if mutated.contains(&ident.to_string()) {
                                                escape_graph::EscapeLevel::FullEscape
                                            } else if escapes.contains(&ident.to_string()) {
                                                escape_graph::EscapeLevel::ConditionalEscape
                                            } else {
                                                escape_graph::EscapeLevel::NoEscape
                                            }
                                        });
                                    let generated: Stmt = match escape_level {
                                        escape_graph::EscapeLevel::FullEscape => {
                                            syn::parse2(quote! {
                                                let #ident: std::rc::Rc<Vec<soft_rust_runtime::SoftValue>> = std::rc::Rc::new(vec![#(soft_rust_runtime::SoftValue::from(#elems_vec)),*]);
                                            }).unwrap()
                                        }
                                        escape_graph::EscapeLevel::ConditionalEscape => {
                                            syn::parse2(quote! {
                                                let #ident: std::rc::Rc<Vec<soft_rust_runtime::SoftValue>> = std::rc::Rc::new(vec![#(soft_rust_runtime::SoftValue::from(#elems_vec)),*]);
                                            }).unwrap()
                                        }
                                        escape_graph::EscapeLevel::NoEscape => {
                                            syn::parse2(quote! {
                                                let #ident: Vec<soft_rust_runtime::SoftValue> = vec![#(soft_rust_runtime::SoftValue::from(#elems_vec)),*];
                                            }).unwrap()
                                        }
                                    };
                                    // Phase 3: Store type based on escape level
                                    let stored_ty = match escape_level {
                                        escape_graph::EscapeLevel::FullEscape | escape_graph::EscapeLevel::ConditionalEscape => {
                                            syn::parse_str::<Type>("std::rc::Rc<Vec<soft_rust_runtime::SoftValue>>").unwrap()
                                        }
                                        escape_graph::EscapeLevel::NoEscape => {
                                            syn::parse_str::<Type>("Vec<soft_rust_runtime::SoftValue>").unwrap()
                                        }
                                    };
                                    inferred.insert(ident.to_string(), stored_ty);
                                    new_stmts.push(generated);
                                    continue;
                                }
                            }

                            // Case: binary add RHS where operands are literals or inferred idents
                            if let Expr::Binary(bin) = &*assign.right {
                                if matches!(bin.op, BinOp::Add(_)) {
                                    // determine types of left and right
                                    let left_ty = match &*bin.left {
                                        Expr::Lit(ExprLit { lit, .. }) => Some(infer_type_from_lit(lit)),
                                        Expr::Path(p) if p.path.segments.len() == 1 => inferred.get(&p.path.segments.first().unwrap().ident.to_string()).cloned(),
                                        _ => None,
                                    };
                                    let right_ty = match &*bin.right {
                                        Expr::Lit(ExprLit { lit, .. }) => Some(infer_type_from_lit(lit)),
                                        Expr::Path(p) if p.path.segments.len() == 1 => inferred.get(&p.path.segments.first().unwrap().ident.to_string()).cloned(),
                                        _ => None,
                                    };

                                    if let (Some(lt), Some(rt)) = (left_ty, right_ty) {
                                        // prefer f64 > String > i64
                                        let result_ty = if lt.to_token_stream().to_string().contains("f64") || rt.to_token_stream().to_string().contains("f64") {
                                            syn::parse_str::<Type>("f64").unwrap()
                                        } else if lt.to_token_stream().to_string().contains("String") || rt.to_token_stream().to_string().contains("String") {
                                            syn::parse_str::<Type>("String").unwrap()
                                        } else {
                                            syn::parse_str::<Type>("i64").unwrap()
                                        };

                                        let left_expr = &bin.left;
                                        let right_expr = &bin.right;
                                        let lt_s = lt.to_token_stream().to_string();
                                        let rt_s = rt.to_token_stream().to_string();
                                        let left_is_rc_refcell = lt_s.contains("RefCell") && lt_s.contains("Rc");
                                        let right_is_rc_refcell = rt_s.contains("RefCell") && rt_s.contains("Rc");
                                        let left_is_rc = lt_s.contains("Rc") && !lt_s.contains("RefCell");
                                        let right_is_rc = rt_s.contains("Rc") && !rt_s.contains("RefCell");
                                        let left_is_refcell = lt_s.contains("RefCell") && !lt_s.contains("Rc");
                                        let right_is_refcell = rt_s.contains("RefCell") && !rt_s.contains("Rc");

                                        let left_base = if left_is_rc_refcell {
                                            quote! { *#left_expr.as_ref().borrow() }
                                        } else if left_is_rc {
                                            quote! { *#left_expr }
                                        } else if left_is_refcell {
                                            quote! { *#left_expr.borrow() }
                                        } else { quote! { #left_expr } };

                                        let right_base = if right_is_rc_refcell {
                                            quote! { *#right_expr.as_ref().borrow() }
                                        } else if right_is_rc {
                                            quote! { *#right_expr }
                                        } else if right_is_refcell {
                                            quote! { *#right_expr.borrow() }
                                        } else { quote! { #right_expr } };

                                        let left_cast = if result_ty.to_token_stream().to_string().contains("f64") && lt_s.contains("i64") { quote! {(#left_base as f64)} } else { left_base };
                                        let right_cast = if result_ty.to_token_stream().to_string().contains("f64") && rt_s.contains("i64") { quote! {(#right_base as f64)} } else { right_base };

                                        // Phase 3: Determine escape level for binary operations
                                        let escape_level = escape_analysis.escape_levels.get(&ident.to_string())
                                            .copied()
                                            .unwrap_or_else(|| {
                                                if mutated.contains(&ident.to_string()) {
                                                    escape_graph::EscapeLevel::FullEscape
                                                } else if escapes.contains(&ident.to_string()) {
                                                    escape_graph::EscapeLevel::ConditionalEscape
                                                } else {
                                                    escape_graph::EscapeLevel::NoEscape
                                                }
                                            });

                                        let generated: Stmt = match escape_level {
                                            escape_graph::EscapeLevel::FullEscape => {
                                                syn::parse2(quote! {
                                                    let #ident: std::rc::Rc<std::cell::RefCell<#result_ty>> = std::rc::Rc::new(std::cell::RefCell::new(#left_cast + #right_cast));
                                                }).unwrap()
                                            }
                                            escape_graph::EscapeLevel::ConditionalEscape => {
                                                syn::parse2(quote! {
                                                    let #ident: std::rc::Rc<#result_ty> = std::rc::Rc::new(#left_cast + #right_cast);
                                                }).unwrap()
                                            }
                                            escape_graph::EscapeLevel::NoEscape => {
                                                syn::parse2(quote! {
                                                    let #ident: #result_ty = #left_cast + #right_cast;
                                                }).unwrap()
                                            }
                                        };

                                        // Phase 3: Store type based on escape level
                                        let stored_ty = match escape_level {
                                            escape_graph::EscapeLevel::FullEscape => {
                                                syn::parse_str::<Type>(&format!("std::rc::Rc<std::cell::RefCell<{}>>", result_ty.to_token_stream())).unwrap_or(result_ty.clone())
                                            }
                                            escape_graph::EscapeLevel::ConditionalEscape => {
                                                syn::parse_str::<Type>(&format!("std::rc::Rc<{}>", result_ty.to_token_stream())).unwrap_or(result_ty.clone())
                                            }
                                            escape_graph::EscapeLevel::NoEscape => { result_ty.clone() }
                                        };

                                        inferred.insert(ident.to_string(), stored_ty);
                                        new_stmts.push(generated);
                                        continue;
                                    }
                                }
                            }
                            // Case: simple literal RHS (with escape analysis optimization)
                            if let Expr::Lit(ExprLit { lit, .. }) = &*assign.right {
                                let lit_ty = infer_type_from_lit(lit);
                                
                                // Phase 5: Use escape analysis for simple literal bindings
                                let escape_level = escape_analysis.escape_levels.get(&ident.to_string())
                                    .copied()
                                    .unwrap_or_else(|| {
                                        if mutated.contains(&ident.to_string()) {
                                            escape_graph::EscapeLevel::FullEscape
                                        } else if escapes.contains(&ident.to_string()) {
                                            escape_graph::EscapeLevel::ConditionalEscape
                                        } else {
                                            escape_graph::EscapeLevel::NoEscape
                                        }
                                    });
                                
                                let expr_rhs = &assign.right;
                                let generated: Stmt = match escape_level {
                                    escape_graph::EscapeLevel::FullEscape => {
                                        syn::parse2(quote! {
                                            let #ident: std::rc::Rc<std::cell::RefCell<#lit_ty>> = std::rc::Rc::new(std::cell::RefCell::new(#expr_rhs));
                                        }).unwrap()
                                    }
                                    escape_graph::EscapeLevel::ConditionalEscape => {
                                        syn::parse2(quote! {
                                            let #ident: std::rc::Rc<#lit_ty> = std::rc::Rc::new(#expr_rhs);
                                        }).unwrap()
                                    }
                                    escape_graph::EscapeLevel::NoEscape => {
                                        syn::parse2(quote! {
                                            let #ident: #lit_ty = #expr_rhs;
                                        }).unwrap()
                                    }
                                };
                                
                                // Phase 5: Store type based on escape level
                                let stored_ty = match escape_level {
                                    escape_graph::EscapeLevel::FullEscape => {
                                        syn::parse_str::<Type>(&format!("std::rc::Rc<std::cell::RefCell<{}>>", lit_ty.to_token_stream())).unwrap_or(lit_ty.clone())
                                    }
                                    escape_graph::EscapeLevel::ConditionalEscape => {
                                        syn::parse_str::<Type>(&format!("std::rc::Rc<{}>", lit_ty.to_token_stream())).unwrap_or(lit_ty.clone())
                                    }
                                    escape_graph::EscapeLevel::NoEscape => { lit_ty }
                                };
                                
                                inferred.insert(ident.to_string(), stored_ty);
                                new_stmts.push(generated);
                                continue;
                            }
                        }
                    }
                }
            }
            _ => {}
        }

        // default: keep original statement
        new_stmts.push(stmt);
    }

    // Merge constraint-inferred types with literal-inferred types
    // Constraint types have priority (they're more specific)
    let mut literal_types_map: HashMap<String, String> = HashMap::new();
    for (var, ty) in inferred.iter() {
        literal_types_map.insert(var.clone(), ty.to_token_stream().to_string());
    }
    let merged_types = constraints::merge_types(constraint_type_map, &literal_types_map);
    
    // Update inferred types with merged results (constraint types override literals)
    for (var, ty_str) in merged_types {
        if let Ok(ty) = syn::parse_str::<Type>(&ty_str) {
            inferred.insert(var, ty);
        }
    }

    input.block.stmts = new_stmts;
    TokenStream::from(quote!(#input))
}
