pub mod analysis;
pub mod ast;
pub mod diagnostic;
pub mod ir;
pub mod lexer;
pub mod llvm;
pub mod lsp;
pub mod manifest;
pub mod optimizer;
pub mod package;
pub mod parser;
pub mod semantic;
pub mod token;
pub mod toolchain;

use std::path::Path;

use diagnostic::{Diagnostic, DiagnosticBag};
use ir::lower_to_ir;
use lexer::Lexer;
use llvm::emit_llvm_ir;
use optimizer::{OptimizationStats, optimize_ir};
use parser::Parser;
use semantic::SemanticAnalyzer;

pub struct CheckOutput {
    pub program: ast::Program,
    pub warnings: Vec<Diagnostic>,
}

pub struct LlvmOutput {
    pub program: ast::Program,
    pub ir: ir::IrModule,
    pub optimization_stats: OptimizationStats,
    pub llvm_ir: String,
    pub warnings: Vec<Diagnostic>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum OptLevel {
    None,
    Safe,
    #[default]
    Ai,
    Aggressive,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompileOptions {
    pub optimize: bool,
    pub opt_level: OptLevel,
}

impl Default for CompileOptions {
    fn default() -> Self {
        Self {
            optimize: true,
            opt_level: OptLevel::Ai,
        }
    }
}

pub fn check_source(source: &str) -> Result<CheckOutput, Vec<Diagnostic>> {
    let tokens = Lexer::new(source).tokenize()?;
    let program = Parser::new(tokens).parse_program()?;

    let mut analyzer = SemanticAnalyzer::default();
    let warnings = analyzer.analyze(&program)?;

    Ok(CheckOutput { program, warnings })
}

pub fn compile_source_to_llvm_ir(source: &str) -> Result<LlvmOutput, Vec<Diagnostic>> {
    compile_source_to_llvm_ir_with_options(source, CompileOptions::default())
}

pub fn compile_source_to_llvm_ir_with_options(
    source: &str,
    options: CompileOptions,
) -> Result<LlvmOutput, Vec<Diagnostic>> {
    let check = check_source(source)?;
    let lowered_ir = lower_to_ir(&check.program)?;
    let (ir, optimization_stats) = if options.optimize && options.opt_level != OptLevel::None {
        optimize_ir(lowered_ir, options.opt_level)
    } else {
        (
            lowered_ir,
            OptimizationStats {
                functions_before: 0,
                functions_after: 0,
                statements_before: 0,
                statements_after: 0,
                ir_nodes_before: 0,
                ir_nodes_after: 0,
                ..OptimizationStats::default()
            },
        )
    };
    let llvm_ir = emit_llvm_ir(&ir);

    Ok(LlvmOutput {
        program: check.program,
        ir,
        optimization_stats,
        llvm_ir,
        warnings: check.warnings,
    })
}

pub fn tokenize_source(source: &str) -> Result<Vec<token::Token>, Vec<Diagnostic>> {
    Lexer::new(source).tokenize()
}

pub fn validate_source_path(path: &Path) -> Result<(), Diagnostic> {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("jk") => Ok(()),
        _ => {
            let mut bag = DiagnosticBag::new();
            bag.error(
                None,
                "extension de fichier invalide",
                Some("les sources Jkatems doivent utiliser l'extension .jk"),
            );
            Err(bag.into_vec().remove(0))
        }
    }
}
