use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use jkatems::manifest::parse_manifest;
use jkatems::toolchain::build_executable;
use jkatems::{check_source, compile_source_to_llvm_ir, tokenize_source, validate_source_path};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => code,
    }
}

fn run() -> Result<(), ExitCode> {
    let mut args = env::args().skip(1);
    let Some(first) = args.next() else {
        print_help();
        return Ok(());
    };

    match first.as_str() {
        "check" => {
            let Some(path) = args.next() else {
                eprintln!("error: fichier .jk manquant");
                eprintln!("  usage: jkatems check <fichier.jk>");
                return Err(ExitCode::from(2));
            };
            ensure_no_extra_args(args)?;
            check_file(PathBuf::from(path), OutputMode::Check)
        }
        "tokens" => {
            let Some(path) = args.next() else {
                eprintln!("error: fichier .jk manquant");
                eprintln!("  usage: jkatems tokens <fichier.jk>");
                return Err(ExitCode::from(2));
            };
            ensure_no_extra_args(args)?;
            check_file(PathBuf::from(path), OutputMode::Tokens)
        }
        "ast" => {
            let Some(path) = args.next() else {
                eprintln!("error: fichier .jk manquant");
                eprintln!("  usage: jkatems ast <fichier.jk>");
                return Err(ExitCode::from(2));
            };
            ensure_no_extra_args(args)?;
            check_file(PathBuf::from(path), OutputMode::Ast)
        }
        "llvm-ir" => {
            let Some(path) = args.next() else {
                eprintln!("error: fichier .jk manquant");
                eprintln!("  usage: jkatems llvm-ir <fichier.jk> [sortie.ll]");
                return Err(ExitCode::from(2));
            };
            let output_path = args.next().map(PathBuf::from);
            ensure_no_extra_args(args)?;
            emit_llvm_file(PathBuf::from(path), output_path)
        }
        "build" => {
            let Some(path) = args.next() else {
                eprintln!("error: fichier .jk manquant");
                eprintln!("  usage: jkatems build <fichier.jk> [sortie]");
                return Err(ExitCode::from(2));
            };
            let output_path = args.next().map(PathBuf::from);
            ensure_no_extra_args(args)?;
            build_file(PathBuf::from(path), output_path)
        }
        "package" => {
            let Some(command) = args.next() else {
                eprintln!("error: sous-commande package manquante");
                eprintln!("  usage: jkatems package check [jkatems.toml]");
                return Err(ExitCode::from(2));
            };

            match command.as_str() {
                "check" => {
                    let path = args.next().unwrap_or_else(|| "jkatems.toml".to_string());
                    ensure_no_extra_args(args)?;
                    check_manifest(PathBuf::from(path))
                }
                other => {
                    eprintln!("error: sous-commande package inconnue `{other}`");
                    eprintln!("  usage: jkatems package check [jkatems.toml]");
                    Err(ExitCode::from(2))
                }
            }
        }
        "-h" | "--help" | "help" => {
            print_help();
            Ok(())
        }
        path if path.ends_with(".jk") => {
            ensure_no_extra_args(args)?;
            check_file(PathBuf::from(path), OutputMode::Check)
        }
        other => {
            eprintln!("error: commande inconnue `{other}`");
            print_help();
            Err(ExitCode::from(2))
        }
    }
}

fn build_file(path: PathBuf, output_path: Option<PathBuf>) -> Result<(), ExitCode> {
    if let Err(diagnostic) = validate_source_path(&path) {
        eprintln!(
            "{}",
            diagnostic.render(Some(path.display().to_string().as_str()))
        );
        return Err(ExitCode::from(2));
    }

    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("{}: error: lecture impossible: {error}", path.display());
            return Err(ExitCode::from(1));
        }
    };

    match compile_source_to_llvm_ir(&source) {
        Ok(output) => {
            print_diagnostics(&path, &output.warnings);
            match build_executable(&path, &output.llvm_ir, output_path) {
                Ok(artifacts) => {
                    println!("OK: executable {}", artifacts.executable_path.display());
                    println!("LLVM IR: {}", artifacts.llvm_ir_path.display());
                    println!("Bitcode: {}", artifacts.bitcode_path.display());
                    Ok(())
                }
                Err(error) => {
                    eprintln!("{}: error: {error}", path.display());
                    Err(ExitCode::from(1))
                }
            }
        }
        Err(diagnostics) => {
            print_diagnostics(&path, &diagnostics);
            Err(ExitCode::from(1))
        }
    }
}

fn emit_llvm_file(path: PathBuf, output_path: Option<PathBuf>) -> Result<(), ExitCode> {
    if let Err(diagnostic) = validate_source_path(&path) {
        eprintln!(
            "{}",
            diagnostic.render(Some(path.display().to_string().as_str()))
        );
        return Err(ExitCode::from(2));
    }

    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("{}: error: lecture impossible: {error}", path.display());
            return Err(ExitCode::from(1));
        }
    };

    match compile_source_to_llvm_ir(&source) {
        Ok(output) => {
            print_diagnostics(&path, &output.warnings);
            if let Some(output_path) = output_path {
                if let Err(error) = fs::write(&output_path, output.llvm_ir) {
                    eprintln!(
                        "{}: error: ecriture impossible: {error}",
                        output_path.display()
                    );
                    return Err(ExitCode::from(1));
                }
                println!("OK: LLVM IR ecrit dans {}", output_path.display());
            } else {
                print!("{}", output.llvm_ir);
            }
            Ok(())
        }
        Err(diagnostics) => {
            print_diagnostics(&path, &diagnostics);
            Err(ExitCode::from(1))
        }
    }
}

fn check_manifest(path: PathBuf) -> Result<(), ExitCode> {
    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("{}: error: lecture impossible: {error}", path.display());
            return Err(ExitCode::from(1));
        }
    };

    match parse_manifest(&source) {
        Ok(manifest) => {
            println!(
                "OK: paquet {} {} valide, backend llvm-ir, source {}",
                manifest.package.name, manifest.package.version, manifest.package.source
            );
            if !manifest.dependencies.is_empty() {
                println!("dependances locales: {}", manifest.dependencies.len());
            }
            Ok(())
        }
        Err(diagnostics) => {
            print_diagnostics(&path, &diagnostics);
            Err(ExitCode::from(1))
        }
    }
}

fn ensure_no_extra_args(mut args: impl Iterator<Item = String>) -> Result<(), ExitCode> {
    if let Some(extra) = args.next() {
        eprintln!("error: argument inattendu `{extra}`");
        return Err(ExitCode::from(2));
    }
    Ok(())
}

fn check_file(path: PathBuf, mode: OutputMode) -> Result<(), ExitCode> {
    if let Err(diagnostic) = validate_source_path(&path) {
        eprintln!(
            "{}",
            diagnostic.render(Some(path.display().to_string().as_str()))
        );
        return Err(ExitCode::from(2));
    }

    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("{}: error: lecture impossible: {error}", path.display());
            return Err(ExitCode::from(1));
        }
    };

    match mode {
        OutputMode::Tokens => print_tokens(&path, &source),
        OutputMode::Ast => print_ast(&path, &source),
        OutputMode::Check => check_only(&path, &source),
    }
}

fn print_tokens(path: &Path, source: &str) -> Result<(), ExitCode> {
    match tokenize_source(source) {
        Ok(tokens) => {
            for token in tokens {
                println!(
                    "{:>4}:{:<4} {:?}",
                    token.span.line, token.span.column, token.kind
                );
            }
            Ok(())
        }
        Err(diagnostics) => {
            print_diagnostics(path, &diagnostics);
            Err(ExitCode::from(1))
        }
    }
}

fn print_ast(path: &Path, source: &str) -> Result<(), ExitCode> {
    match check_source(source) {
        Ok(output) => {
            print_diagnostics(path, &output.warnings);
            println!("{:#?}", output.program);
            Ok(())
        }
        Err(diagnostics) => {
            print_diagnostics(path, &diagnostics);
            Err(ExitCode::from(1))
        }
    }
}

fn check_only(path: &Path, source: &str) -> Result<(), ExitCode> {
    match check_source(source) {
        Ok(output) => {
            print_diagnostics(path, &output.warnings);
            println!(
                "OK: {} est valide pour le compilateur Jkatems V0",
                path.display()
            );
            Ok(())
        }
        Err(diagnostics) => {
            print_diagnostics(path, &diagnostics);
            Err(ExitCode::from(1))
        }
    }
}

fn print_diagnostics(path: &Path, diagnostics: &[jkatems::diagnostic::Diagnostic]) {
    let file_name = path.display().to_string();
    for diagnostic in diagnostics {
        eprintln!("{}", diagnostic.render(Some(&file_name)));
    }
}

fn print_help() {
    println!(
        "Jkatems V0\n\
         \n\
         Usage:\n\
           jkatems check <fichier.jk>   Verifie lexer, parser et semantique V0\n\
           jkatems tokens <fichier.jk>  Affiche les tokens\n\
           jkatems ast <fichier.jk>     Affiche l'AST apres validation\n\
           jkatems llvm-ir <fichier.jk> [sortie.ll]\n\
           jkatems build <fichier.jk> [sortie]\n\
           jkatems package check [jkatems.toml]\n\
           jkatems <fichier.jk>         Alias de check\n"
    );
}

#[derive(Clone, Copy)]
enum OutputMode {
    Check,
    Tokens,
    Ast,
}
