use crate::ast::*;
use crate::diagnostic::{Diagnostic, Severity, Span};
use crate::lexer::Lexer;
use crate::parser::Parser;
use crate::semantic::SemanticAnalyzer;

#[derive(Clone, Debug)]
pub struct SourceAnalysis {
    pub diagnostics: Vec<Diagnostic>,
    pub symbols: Vec<AnalysisSymbol>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnalysisSymbol {
    pub name: String,
    pub kind: SymbolKind,
    pub span: Span,
    pub detail: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SymbolKind {
    Function,
    Variable,
    Constant,
    Parameter,
    Model,
    Class,
    Type,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompletionItem {
    pub label: String,
    pub detail: String,
}

const KEYWORDS: &[&str] = &[
    "module", "import", "const", "fun", "class", "model", "return", "if", "else", "for", "while",
    "break", "continue", "try", "catch", "profile", "true", "false",
];

const BUILTINS: &[(&str, &str)] = &[
    ("print", "fun print(value) -> Void"),
    ("read", "fun read(prompt: String) -> inferred"),
    ("tensor", "fun tensor(...) -> Tensor"),
    ("sparse_tensor", "fun sparse_tensor(...) -> SparseTensor"),
    ("sparse_coo", "fun sparse_coo(...) -> SparseTensor"),
    ("sparse_csr", "fun sparse_csr(...) -> SparseTensor"),
    ("matmul", "fun matmul(a: Tensor, b: Tensor) -> Tensor"),
    ("relu", "fun relu(x: Tensor) -> Tensor"),
    ("softmax", "fun softmax(x: Tensor) -> Tensor"),
    (
        "to_sparse_coo",
        "fun to_sparse_coo(x: Tensor) -> SparseTensor",
    ),
    (
        "to_sparse_csr",
        "fun to_sparse_csr(x: Tensor) -> SparseTensor",
    ),
    ("to_dense", "fun to_dense(x: SparseTensor) -> Tensor"),
    ("save_model", "fun save_model(model, path: String) -> Void"),
    ("load_model", "fun load_model(path: String) -> Model"),
];

pub fn analyze_source(source: &str) -> SourceAnalysis {
    let tokens = match Lexer::new(source).tokenize() {
        Ok(tokens) => tokens,
        Err(diagnostics) => {
            return SourceAnalysis {
                diagnostics,
                symbols: Vec::new(),
            };
        }
    };

    let program = match Parser::new(tokens).parse_program() {
        Ok(program) => program,
        Err(diagnostics) => {
            return SourceAnalysis {
                diagnostics,
                symbols: Vec::new(),
            };
        }
    };

    let mut diagnostics = match SemanticAnalyzer::default().analyze(&program) {
        Ok(warnings) => warnings,
        Err(diagnostics) => diagnostics,
    };
    diagnostics.sort_by_key(|diagnostic| {
        diagnostic
            .span
            .map(|span| (span.start, severity_rank(diagnostic.severity)))
            .unwrap_or((usize::MAX, severity_rank(diagnostic.severity)))
    });

    SourceAnalysis {
        symbols: collect_symbols(&program),
        diagnostics,
    }
}

pub fn hover_at(source: &str, offset: usize) -> Option<String> {
    let analysis = analyze_source(source);
    let word = word_at(source, offset)?;
    analysis
        .symbols
        .iter()
        .rev()
        .find(|symbol| symbol.name == word && symbol.span.start <= offset)
        .map(|symbol| symbol.detail.clone())
        .or_else(|| builtin_detail(word))
}

pub fn definition_at(source: &str, offset: usize) -> Option<AnalysisSymbol> {
    let analysis = analyze_source(source);
    let word = word_at(source, offset)?;
    analysis
        .symbols
        .into_iter()
        .rev()
        .find(|symbol| symbol.name == word && symbol.span.start <= offset)
}

pub fn completions_at(source: &str, offset: usize) -> Vec<CompletionItem> {
    let analysis = analyze_source(source);
    let mut items = KEYWORDS
        .iter()
        .map(|keyword| CompletionItem {
            label: (*keyword).to_string(),
            detail: "mot-cle Jkatems".to_string(),
        })
        .collect::<Vec<_>>();
    items.extend(BUILTINS.iter().map(|(label, detail)| CompletionItem {
        label: (*label).to_string(),
        detail: (*detail).to_string(),
    }));
    items.extend(
        analysis
            .symbols
            .iter()
            .filter(|symbol| symbol.span.start <= offset)
            .map(|symbol| CompletionItem {
                label: symbol.name.clone(),
                detail: symbol.detail.clone(),
            }),
    );
    items.sort_by(|left, right| left.label.cmp(&right.label));
    items.dedup_by(|left, right| left.label == right.label);
    items
}

pub fn offset_at_position(source: &str, line: u32, character: u32) -> usize {
    let target_line = line as usize;
    let target_character = character as usize;
    let mut current_line = 0usize;
    let mut current_character = 0usize;

    for (offset, ch) in source.char_indices() {
        if current_line == target_line && current_character == target_character {
            return offset;
        }
        if ch == '\n' {
            current_line += 1;
            current_character = 0;
            if current_line > target_line {
                return offset;
            }
        } else {
            current_character += 1;
        }
    }
    source.len()
}

fn collect_symbols(program: &Program) -> Vec<AnalysisSymbol> {
    let mut symbols = Vec::new();
    for item in &program.items {
        match item {
            Item::Declaration(Declaration::Const(decl)) => push_value_symbol(
                &mut symbols,
                &decl.name,
                SymbolKind::Constant,
                &decl.ty,
                decl.span,
            ),
            Item::Declaration(Declaration::Var(decl)) => push_value_symbol(
                &mut symbols,
                &decl.name,
                SymbolKind::Variable,
                &decl.ty,
                decl.span,
            ),
            Item::Declaration(Declaration::Function(function)) => {
                push_function_symbol(&mut symbols, function, None);
            }
            Item::Declaration(Declaration::Model(model)) => {
                symbols.push(AnalysisSymbol {
                    name: model.name.clone(),
                    kind: SymbolKind::Model,
                    span: model.span,
                    detail: format!("model {}", model.name),
                });
                for member in &model.members {
                    match member {
                        ModelMember::Var(field) => push_value_symbol(
                            &mut symbols,
                            &field.name,
                            SymbolKind::Variable,
                            &field.ty,
                            field.span,
                        ),
                        ModelMember::Function(function) => {
                            push_function_symbol(&mut symbols, function, Some(&model.name));
                        }
                    }
                }
            }
            Item::Declaration(Declaration::Class(class)) => {
                symbols.push(AnalysisSymbol {
                    name: class.name.clone(),
                    kind: SymbolKind::Class,
                    span: class.span,
                    detail: class
                        .parent
                        .as_ref()
                        .map(|parent| format!("class {} : {}", class.name, parent))
                        .unwrap_or_else(|| format!("class {}", class.name)),
                });
                for member in &class.members {
                    match member {
                        ClassMember::Const(constant) => push_value_symbol(
                            &mut symbols,
                            &constant.name,
                            SymbolKind::Constant,
                            &constant.ty,
                            constant.span,
                        ),
                        ClassMember::Var(field) => push_value_symbol(
                            &mut symbols,
                            &field.name,
                            SymbolKind::Variable,
                            &field.ty,
                            field.span,
                        ),
                        ClassMember::Function(function) => {
                            push_function_symbol(&mut symbols, function, Some(&class.name));
                        }
                    }
                }
            }
            Item::Statement(statement) => collect_statement_symbols(statement, &mut symbols),
            Item::Module(_) | Item::Import(_) => {}
        }
    }
    symbols
}

fn collect_statement_symbols(statement: &Statement, symbols: &mut Vec<AnalysisSymbol>) {
    match statement {
        Statement::Const(decl) => push_value_symbol(
            symbols,
            &decl.name,
            SymbolKind::Constant,
            &decl.ty,
            decl.span,
        ),
        Statement::Var(decl) => push_value_symbol(
            symbols,
            &decl.name,
            SymbolKind::Variable,
            &decl.ty,
            decl.span,
        ),
        Statement::If {
            then_branch,
            else_branch,
            ..
        } => {
            collect_block_symbols(then_branch, symbols);
            if let Some(else_branch) = else_branch {
                collect_block_symbols(else_branch, symbols);
            }
        }
        Statement::For {
            initializer, body, ..
        } => {
            push_value_symbol(
                symbols,
                &initializer.name,
                SymbolKind::Variable,
                &initializer.ty,
                initializer.span,
            );
            collect_block_symbols(body, symbols);
        }
        Statement::While { body, .. }
        | Statement::Try { body, .. }
        | Statement::Profile { body, .. } => collect_block_symbols(body, symbols),
        Statement::Assignment(_)
        | Statement::Break { .. }
        | Statement::Continue { .. }
        | Statement::Return { .. }
        | Statement::Expr(_) => {}
    }
}

fn collect_block_symbols(block: &Block, symbols: &mut Vec<AnalysisSymbol>) {
    for statement in &block.statements {
        collect_statement_symbols(statement, symbols);
    }
}

fn push_function_symbol(
    symbols: &mut Vec<AnalysisSymbol>,
    function: &FunctionDecl,
    owner: Option<&str>,
) {
    let qualified_name = owner
        .map(|owner| format!("{owner}.{}", function.name))
        .unwrap_or_else(|| function.name.clone());
    let params = function
        .params
        .iter()
        .map(|param| format!("{}: {}", param.name, param.ty))
        .collect::<Vec<_>>()
        .join(", ");
    symbols.push(AnalysisSymbol {
        name: qualified_name,
        kind: SymbolKind::Function,
        span: function.span,
        detail: format!(
            "fun {}({}) -> {}",
            function.name, params, function.return_type
        ),
    });
    for param in &function.params {
        push_value_symbol(
            symbols,
            &param.name,
            SymbolKind::Parameter,
            &param.ty,
            param.span,
        );
    }
    collect_block_symbols(&function.body, symbols);
}

fn push_value_symbol(
    symbols: &mut Vec<AnalysisSymbol>,
    name: &str,
    kind: SymbolKind,
    ty: &TypeRef,
    span: Span,
) {
    symbols.push(AnalysisSymbol {
        name: name.to_string(),
        kind,
        span,
        detail: format!("{name}: {ty}"),
    });
}

fn word_at(source: &str, offset: usize) -> Option<&str> {
    let offset = offset.min(source.len());
    let start = source[..offset]
        .char_indices()
        .rev()
        .find(|(_, ch)| !is_ident_char(*ch))
        .map(|(index, ch)| index + ch.len_utf8())
        .unwrap_or(0);
    let end = source[offset..]
        .char_indices()
        .find(|(_, ch)| !is_ident_char(*ch))
        .map(|(index, _)| offset + index)
        .unwrap_or(source.len());
    if start >= end {
        None
    } else {
        Some(&source[start..end])
    }
}

fn is_ident_char(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphanumeric()
}

fn builtin_detail(name: &str) -> Option<String> {
    BUILTINS
        .iter()
        .find(|(builtin, _)| *builtin == name)
        .map(|(_, detail)| (*detail).to_string())
}

fn severity_rank(severity: Severity) -> usize {
    match severity {
        Severity::Error => 0,
        Severity::Warning => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analysis_reports_semantic_diagnostics_and_symbols() {
        let analysis = analyze_source(
            r#"
            fun add(x: Int32) -> Int32 {
                y: Int32 = x
                return missing
            }
            "#,
        );

        assert!(
            analysis
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("non declare"))
        );
        assert!(analysis.symbols.iter().any(|symbol| symbol.name == "add"));
        assert!(analysis.symbols.iter().any(|symbol| symbol.name == "x"));
        assert!(analysis.symbols.iter().any(|symbol| symbol.name == "y"));
    }

    #[test]
    fn hover_returns_variable_type() {
        let source = "fun main() -> Int32 {\n    value: Tensor<Int32, shape=[1, 2]> = tensor(1, 2)\n    return 0\n}";
        let offset = source.find("value").expect("value should exist");

        assert_eq!(
            hover_at(source, offset).as_deref(),
            Some("value: Tensor<Int32, shape=[1, 2]>")
        );
    }
}
