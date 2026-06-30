pub mod ast;
pub mod diagnostic;
pub mod ir;
pub mod lexer;
pub mod llvm;
pub mod manifest;
pub mod parser;
pub mod semantic;
pub mod token;
pub mod toolchain;

use std::path::Path;

use diagnostic::{Diagnostic, DiagnosticBag};
use ir::lower_to_ir;
use lexer::Lexer;
use llvm::emit_llvm_ir;
use parser::Parser;
use semantic::SemanticAnalyzer;

pub struct CheckOutput {
    pub program: ast::Program,
    pub warnings: Vec<Diagnostic>,
}

pub struct LlvmOutput {
    pub program: ast::Program,
    pub ir: ir::IrModule,
    pub llvm_ir: String,
    pub warnings: Vec<Diagnostic>,
}

pub fn check_source(source: &str) -> Result<CheckOutput, Vec<Diagnostic>> {
    let tokens = Lexer::new(source).tokenize()?;
    let program = Parser::new(tokens).parse_program()?;

    let mut analyzer = SemanticAnalyzer::default();
    let warnings = analyzer.analyze(&program)?;

    Ok(CheckOutput { program, warnings })
}

pub fn compile_source_to_llvm_ir(source: &str) -> Result<LlvmOutput, Vec<Diagnostic>> {
    let check = check_source(source)?;
    let ir = lower_to_ir(&check.program)?;
    let llvm_ir = emit_llvm_ir(&ir);

    Ok(LlvmOutput {
        program: check.program,
        ir,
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
