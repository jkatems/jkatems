use std::borrow::Cow;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{Duration, Instant};

use jkatems::manifest::{DependencyRequirement, parse_manifest};
use jkatems::package::{
    DEFAULT_MANIFEST, PackageError, add_dependency, load_manifest, publish_package,
    resolve_manifest, write_lockfile,
};
use jkatems::toolchain::build_executable;
use jkatems::{
    CompileOptions, OptLevel, check_source, compile_source_to_llvm_ir,
    compile_source_to_llvm_ir_with_options, ir, tokenize_source, validate_source_path,
};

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
        "benchmark" => {
            let Some(path) = args.next() else {
                eprintln!("error: fichier .jk manquant");
                eprintln!("  usage: jkatems benchmark <fichier.jk> [runs]");
                return Err(ExitCode::from(2));
            };
            let runs = match args.next() {
                Some(value) => parse_runs(&value)?,
                None => 5,
            };
            ensure_no_extra_args(args)?;
            benchmark_file(PathBuf::from(path), runs)
        }
        "compare" => {
            let compare_args = args.collect::<Vec<_>>();
            compare_command(&compare_args)
        }
        "lsp" => {
            ensure_no_extra_args(args)?;
            let runtime = tokio::runtime::Runtime::new().map_err(|error| {
                eprintln!("error: runtime tokio impossible: {error}");
                ExitCode::from(1)
            })?;
            runtime.block_on(jkatems::lsp::run_lsp_server());
            Ok(())
        }
        "package" => {
            let Some(command) = args.next() else {
                eprintln!("error: sous-commande package manquante");
                print_package_usage();
                return Err(ExitCode::from(2));
            };

            match command.as_str() {
                "check" => {
                    let path = args.next().unwrap_or_else(|| DEFAULT_MANIFEST.to_string());
                    ensure_no_extra_args(args)?;
                    check_manifest(PathBuf::from(path))
                }
                "add" => {
                    let Some(name) = args.next() else {
                        eprintln!("error: nom de dependance manquant");
                        print_package_usage();
                        return Err(ExitCode::from(2));
                    };
                    let Some(requirement) = args.next() else {
                        eprintln!("error: version ou chemin de dependance manquant");
                        print_package_usage();
                        return Err(ExitCode::from(2));
                    };
                    let path = args.next().unwrap_or_else(|| DEFAULT_MANIFEST.to_string());
                    ensure_no_extra_args(args)?;
                    package_add(PathBuf::from(path), &name, &requirement)
                }
                "build" => {
                    let path = args.next().unwrap_or_else(|| DEFAULT_MANIFEST.to_string());
                    ensure_no_extra_args(args)?;
                    package_build(PathBuf::from(path))
                }
                "publish" => {
                    let path = args.next().unwrap_or_else(|| DEFAULT_MANIFEST.to_string());
                    ensure_no_extra_args(args)?;
                    package_publish(PathBuf::from(path))
                }
                other => {
                    eprintln!("error: sous-commande package inconnue `{other}`");
                    print_package_usage();
                    Err(ExitCode::from(2))
                }
            }
        }
        "-h" | "--help" | "help" => {
            print_help();
            Ok(())
        }
        "-V" | "--version" | "version" => {
            println!("Jkatems V1");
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

fn benchmark_file(path: PathBuf, runs: usize) -> Result<(), ExitCode> {
    if runs == 0 {
        eprintln!("error: runs doit etre superieur a 0");
        return Err(ExitCode::from(2));
    }
    let source = read_validated_source(&path)?;
    let stem = path_stem(&path);
    let base_path = PathBuf::from("target")
        .join("jkatems")
        .join(format!("{stem}_base"));
    let opt_path = PathBuf::from("target")
        .join("jkatems")
        .join(format!("{stem}_opt"));

    let base_output = match compile_source_to_llvm_ir_with_options(
        &source,
        CompileOptions {
            optimize: false,
            opt_level: OptLevel::None,
        },
    ) {
        Ok(output) => output,
        Err(diagnostics) => {
            print_diagnostics(&path, &diagnostics);
            return Err(ExitCode::from(1));
        }
    };
    let opt_output = match compile_source_to_llvm_ir(&source) {
        Ok(output) => output,
        Err(diagnostics) => {
            print_diagnostics(&path, &diagnostics);
            return Err(ExitCode::from(1));
        }
    };

    let base_artifacts = match build_executable(&path, &base_output.llvm_ir, Some(base_path)) {
        Ok(artifacts) => artifacts,
        Err(error) => {
            eprintln!("{}: error: build base impossible: {error}", path.display());
            return Err(ExitCode::from(1));
        }
    };
    let opt_artifacts = match build_executable(&path, &opt_output.llvm_ir, Some(opt_path)) {
        Ok(artifacts) => artifacts,
        Err(error) => {
            eprintln!(
                "{}: error: build optimise impossible: {error}",
                path.display()
            );
            return Err(ExitCode::from(1));
        }
    };

    let base = measure_executable(&base_artifacts.executable_path, runs)?;
    let opt = measure_executable(&opt_artifacts.executable_path, runs)?;
    println!("benchmark: {}", path.display());
    println!("runs: {runs}");
    println!("base_avg_ms: {:.3}", base.as_secs_f64() * 1000.0);
    println!("opt_avg_ms: {:.3}", opt.as_secs_f64() * 1000.0);
    if opt.as_nanos() > 0 {
        println!("speedup: {:.3}x", base.as_secs_f64() / opt.as_secs_f64());
    }
    let stats = &opt_output.optimization_stats;
    println!(
        "ir_stats: statements {} -> {}, ir_nodes {} -> {}, folds={}, dce={}, copy_elim={}, buffer_reuse={}, inlines={}, annotated_fuse_functions={}, fused_matmul_relu={}, fused_matmul_relu_softmax={}, fusion_count={}",
        stats.statements_before,
        stats.statements_after,
        stats.ir_nodes_before,
        stats.ir_nodes_after,
        stats.constant_folds,
        stats.dead_statements_removed,
        stats.copy_eliminations,
        stats.buffer_reuse_hints,
        stats.simple_inlines,
        stats.annotated_fuse_functions,
        stats.fused_matmul_relu,
        stats.fused_matmul_relu_softmax,
        stats.fusion_count
    );
    Ok(())
}

fn compare_command(args: &[String]) -> Result<(), ExitCode> {
    if args
        .iter()
        .any(|arg| matches!(arg.as_str(), "-h" | "--help" | "help"))
    {
        print_compare_help();
        return Ok(());
    }

    if args.len() > 5 {
        eprintln!("error: trop d'arguments pour compare");
        eprintln!(
            "  usage: jkatems compare [classic|numeric|ai|ai-opt|ai-size|all] [c|rust] [runs] [--opt=none|safe|ai|aggressive] [--size=small|medium|large|xlarge]"
        );
        eprintln!(
            "         jkatems compare <fichier.jk> [c|rust] [runs] [--opt=none|safe|ai|aggressive]"
        );
        return Err(ExitCode::from(2));
    }

    if let Some(path) = args.first()
        && path.ends_with(".jk")
    {
        let mut target = None;
        let mut runs = 3;
        let mut opt_level = OptLevel::Ai;
        for arg in &args[1..] {
            if arg.parse::<usize>().is_ok() {
                runs = parse_runs(arg)?;
            } else if let Some(parsed) = parse_opt_level_arg(arg)? {
                opt_level = parsed;
            } else if parse_compare_size_arg(arg)?.is_some() {
                eprintln!("error: --size est reserve aux suites compare, pas au mode fichier");
                return Err(ExitCode::from(2));
            } else if parse_compare_target_token(arg).is_some() && target.is_none() {
                target = Some(arg.as_str());
            } else {
                eprintln!("error: argument compare inconnu `{arg}`");
                eprintln!(
                    "  usage: jkatems compare <fichier.jk> [c|rust] [runs] [--opt=none|safe|ai|aggressive]"
                );
                return Err(ExitCode::from(2));
            }
        }
        return compare_file(PathBuf::from(path), target, runs, opt_level);
    }

    let mut suite = CompareSuite::All;
    let mut suite_seen = false;
    let mut target = None;
    let mut runs = 3;
    let mut runs_seen = false;
    let mut opt_level = OptLevel::Ai;
    let mut size_filter = None;

    for arg in args {
        if arg.parse::<usize>().is_ok() {
            if runs_seen {
                eprintln!("error: runs compare indique plusieurs fois");
                return Err(ExitCode::from(2));
            }
            runs = parse_runs(arg)?;
            runs_seen = true;
        } else if let Some(parsed) = parse_opt_level_arg(arg)? {
            opt_level = parsed;
        } else if let Some(parsed_size) = parse_compare_size_arg(arg)? {
            size_filter = Some(parsed_size);
        } else if let Some(parsed_suite) = parse_compare_suite_token(arg) {
            if suite_seen {
                eprintln!("error: suite compare indiquee plusieurs fois");
                return Err(ExitCode::from(2));
            }
            suite = parsed_suite;
            suite_seen = true;
        } else if parse_compare_target_token(arg).is_some() && target.is_none() {
            target = Some(arg.as_str());
        } else {
            eprintln!("error: argument compare inconnu `{arg}`");
            eprintln!(
                "  usage: jkatems compare [classic|numeric|ai|ai-opt|ai-size|all] [c|rust] [runs] [--opt=none|safe|ai|aggressive] [--size=small|medium|large|xlarge]"
            );
            return Err(ExitCode::from(2));
        }
    }

    compare_suite(suite, target, runs, opt_level, size_filter)
}

fn compare_file(
    path: PathBuf,
    target: Option<&str>,
    runs: usize,
    opt_level: OptLevel,
) -> Result<(), ExitCode> {
    if target.is_none() {
        let source = read_validated_source(&path)?;
        let stem = path_stem(&path);
        let generated_path = PathBuf::from("target")
            .join("jkatems")
            .join(format!("{stem}_compare_noopt_opt.jk"));
        let result = build_and_run_jkatems_optimized_pair(
            &source,
            &generated_path,
            &format!("{stem}_compare_file"),
            runs,
            opt_level,
            false,
        )?;
        println!("compare: {}", path.display());
        println!(
            "benchmark,size,no_opt_ms,opt_ms,gain_time%,no_opt_rss,opt_rss,gain_mem%,allocs_before,allocs_after,total_bytes_before,total_bytes_after,tensor_copies_before,tensor_copies_after,temporary_tensors_before,temporary_tensors_after,ir_nodes_before,ir_nodes_after,fusion_count"
        );
        print_jkatems_optimization_row(&stem, CompareSize::Custom, &result);
        return Ok(());
    }

    let source = read_validated_source(&path)?;
    let stem = path_stem(&path);
    let executable_path = PathBuf::from("target")
        .join("jkatems")
        .join(format!("{stem}_compare_jkatems"));
    let output = match compile_source_to_llvm_ir(&source) {
        Ok(output) => output,
        Err(diagnostics) => {
            print_diagnostics(&path, &diagnostics);
            return Err(ExitCode::from(1));
        }
    };
    let artifacts = match build_executable(&path, &output.llvm_ir, Some(executable_path)) {
        Ok(artifacts) => artifacts,
        Err(error) => {
            eprintln!(
                "{}: error: build Jkatems impossible: {error}",
                path.display()
            );
            return Err(ExitCode::from(1));
        }
    };
    let jkatems = run_measured(&artifacts.executable_path, runs)?;
    let targets = parse_compare_targets(target)?;

    println!("compare: {}", path.display());
    println!(
        "jkatems: avg_ms={:.3} rss_kb={} output_hash={}",
        jkatems.average.as_secs_f64() * 1000.0,
        jkatems.max_rss_kb,
        stable_output_hash(&jkatems.stdout)
    );
    for target in targets {
        let reference = build_and_run_reference(
            target,
            &stem,
            C_COMPARE_REFERENCE,
            RUST_COMPARE_REFERENCE,
            runs,
        )?;
        let ok = normalize_output(&jkatems.stdout) == normalize_output(&reference.stdout);
        println!(
            "{}: {} avg_ms={:.3} rss_kb={} output_hash={}",
            target.name(),
            if ok { "OK" } else { "DIFFERENT" },
            reference.average.as_secs_f64() * 1000.0,
            reference.max_rss_kb,
            stable_output_hash(&reference.stdout)
        );
        if !ok {
            println!(
                "--- jkatems ---\n{}",
                String::from_utf8_lossy(&jkatems.stdout)
            );
            println!(
                "--- {} ---\n{}",
                target.name(),
                String::from_utf8_lossy(&reference.stdout)
            );
            return Err(ExitCode::from(1));
        }
    }
    Ok(())
}

fn compare_suite(
    suite: CompareSuite,
    target: Option<&str>,
    runs: usize,
    opt_level: OptLevel,
    size_filter: Option<CompareSize>,
) -> Result<(), ExitCode> {
    let cases = benchmark_cases(suite, size_filter);
    if target.is_some() {
        return compare_suite_against_references(suite, &cases, target, runs, opt_level);
    }
    println!("compare_suite: {} runs={runs}", suite.name());
    println!(
        "benchmark,size,no_opt_ms,opt_ms,gain_time%,no_opt_rss,opt_rss,gain_mem%,allocs_before,allocs_after,total_bytes_before,total_bytes_after,tensor_copies_before,tensor_copies_after,temporary_tensors_before,temporary_tensors_after,ir_nodes_before,ir_nodes_after,fusion_count"
    );
    for case in cases
        .iter()
        .filter(|case| suite.includes(case.suite))
        .filter(|case| size_filter.is_none_or(|size| case.size == size))
    {
        let source_path = PathBuf::from("target").join("jkatems").join(format!(
            "compare_{}_{}_{}.jk",
            case.suite.name(),
            case.name,
            case.size.name()
        ));
        let result = build_and_run_jkatems_optimized_pair(
            case.jkatems_source.as_ref(),
            &source_path,
            &format!(
                "compare_{}_{}_{}",
                case.suite.name(),
                case.name,
                case.size.name()
            ),
            runs,
            opt_level,
            case.suite == CompareSuite::Classic,
        )?;
        print_jkatems_optimization_row(
            &format!("{}/{}", case.suite.name(), case.name),
            case.size,
            &result,
        );
    }
    Ok(())
}

fn compare_suite_against_references(
    suite: CompareSuite,
    cases: &[BenchmarkCase],
    target: Option<&str>,
    runs: usize,
    opt_level: OptLevel,
) -> Result<(), ExitCode> {
    let targets = parse_compare_targets(target)?;
    println!("compare_suite: {} runs={runs}", suite.name());
    println!("suite,benchmark,size,language,avg_ms,rss_kb,output_hash,status");
    let mut has_difference = false;

    for case in cases.iter().filter(|case| suite.includes(case.suite)) {
        let source_path = PathBuf::from("target").join("jkatems").join(format!(
            "compare_{}_{}_{}_reference.jk",
            case.suite.name(),
            case.name,
            case.size.name()
        ));
        let artifact_stem = format!(
            "compare_{}_{}_{}_reference",
            case.suite.name(),
            case.name,
            case.size.name()
        );
        let jkatems = build_and_run_jkatems_single(
            case.jkatems_source.as_ref(),
            &source_path,
            &artifact_stem,
            runs,
            opt_level,
        )?;
        print_language_compare_row(case, "jkatems", &jkatems, "OK");

        for target in &targets {
            let Some(reference_source) = case.reference_source(*target) else {
                print_language_compare_skip_row(case, target.name());
                continue;
            };
            let reference = build_and_run_reference(
                *target,
                &format!("{}_{}_{}", case.suite.name(), case.name, case.size.name()),
                reference_source,
                reference_source,
                runs,
            )?;
            let status = if normalize_output(&jkatems.stdout) == normalize_output(&reference.stdout)
            {
                "OK"
            } else {
                has_difference = true;
                "DIFFERENT"
            };
            print_language_compare_row(case, target.name(), &reference, status);
        }
    }

    if has_difference {
        return Err(ExitCode::from(1));
    }
    Ok(())
}

fn read_validated_source(path: &Path) -> Result<String, ExitCode> {
    if let Err(diagnostic) = validate_source_path(path) {
        eprintln!(
            "{}",
            diagnostic.render(Some(path.display().to_string().as_str()))
        );
        return Err(ExitCode::from(2));
    }
    fs::read_to_string(path).map_err(|error| {
        eprintln!("{}: error: lecture impossible: {error}", path.display());
        ExitCode::from(1)
    })
}

fn parse_runs(value: &str) -> Result<usize, ExitCode> {
    value.parse::<usize>().map_err(|_| {
        eprintln!("error: runs invalide `{value}`");
        ExitCode::from(2)
    })
}

fn path_stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or("program")
        .to_string()
}

fn measure_executable(path: &Path, runs: usize) -> Result<Duration, ExitCode> {
    let mut total = Duration::ZERO;
    for _ in 0..runs {
        let start = Instant::now();
        let output = Command::new(path).output().map_err(|error| {
            eprintln!("{}: error: execution impossible: {error}", path.display());
            ExitCode::from(1)
        })?;
        let elapsed = start.elapsed();
        if !output.status.success() {
            eprintln!(
                "{}: error: execution echouee avec {}",
                path.display(),
                output.status
            );
            eprintln!("{}", String::from_utf8_lossy(&output.stderr));
            return Err(ExitCode::from(1));
        }
        total += elapsed;
    }
    Ok(total / runs as u32)
}

#[derive(Clone, Debug)]
struct RunMeasurement {
    stdout: Vec<u8>,
    average: Duration,
    max_rss_kb: u64,
}

fn run_measured(path: &Path, runs: usize) -> Result<RunMeasurement, ExitCode> {
    let mut total = Duration::ZERO;
    let mut max_rss_kb = 0;
    let mut last_stdout = Vec::new();
    for _ in 0..runs {
        let start = Instant::now();
        let output = if Path::new("/usr/bin/time").exists() {
            Command::new("/usr/bin/time")
                .args(["-f", "__JKTEMS_RSS_KB=%M"])
                .arg(path)
                .output()
        } else {
            Command::new(path).output()
        }
        .map_err(|error| {
            eprintln!("{}: error: execution impossible: {error}", path.display());
            ExitCode::from(1)
        })?;
        let elapsed = start.elapsed();
        if !output.status.success() {
            eprintln!(
                "{}: error: execution echouee avec {}",
                path.display(),
                output.status
            );
            eprintln!("{}", String::from_utf8_lossy(&output.stderr));
            return Err(ExitCode::from(1));
        }
        max_rss_kb = max_rss_kb.max(parse_time_rss_kb(&output.stderr));
        total += elapsed;
        last_stdout = output.stdout;
    }
    Ok(RunMeasurement {
        stdout: last_stdout,
        average: total / runs as u32,
        max_rss_kb,
    })
}

fn parse_time_rss_kb(stderr: &[u8]) -> u64 {
    String::from_utf8_lossy(stderr)
        .lines()
        .find_map(|line| line.strip_prefix("__JKTEMS_RSS_KB="))
        .and_then(|value| value.trim().parse::<u64>().ok())
        .unwrap_or(0)
}

#[derive(Clone, Copy)]
enum CompareTarget {
    C,
    Rust,
}

impl CompareTarget {
    fn name(self) -> &'static str {
        match self {
            Self::C => "c",
            Self::Rust => "rust",
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum CompareSuite {
    All,
    Classic,
    Numeric,
    Ai,
    AiOpt,
    AiSize,
}

impl CompareSuite {
    fn name(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Classic => "classic",
            Self::Numeric => "numeric",
            Self::Ai => "ai",
            Self::AiOpt => "ai-opt",
            Self::AiSize => "ai-size",
        }
    }

    fn includes(self, suite: Self) -> bool {
        if self == Self::All {
            suite != Self::AiSize
        } else {
            self == suite
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CompareSize {
    Micro,
    Small,
    Medium,
    Large,
    XLarge,
    Custom,
}

impl CompareSize {
    fn name(self) -> &'static str {
        match self {
            Self::Micro => "micro",
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
            Self::XLarge => "xlarge",
            Self::Custom => "custom",
        }
    }

    fn matrix_dim(self) -> Option<usize> {
        match self {
            Self::Small => Some(64),
            Self::Medium => Some(256),
            Self::Large => Some(512),
            Self::XLarge => Some(1024),
            Self::Micro | Self::Custom => None,
        }
    }
}

fn parse_compare_suite_token(value: &str) -> Option<CompareSuite> {
    match value {
        "all" => Some(CompareSuite::All),
        "classic" => Some(CompareSuite::Classic),
        "numeric" | "numerique" => Some(CompareSuite::Numeric),
        "ai" => Some(CompareSuite::Ai),
        "ai-opt" | "ai_opt" | "ia-opt" | "ia_opt" => Some(CompareSuite::AiOpt),
        "ai-size" | "ai_size" | "ia-size" | "ia_size" => Some(CompareSuite::AiSize),
        _ => None,
    }
}

fn parse_compare_target_token(value: &str) -> Option<CompareTarget> {
    match value {
        "c" | "C" => Some(CompareTarget::C),
        "rust" | "rs" | "Rust" => Some(CompareTarget::Rust),
        _ => None,
    }
}

fn parse_compare_targets(target: Option<&str>) -> Result<Vec<CompareTarget>, ExitCode> {
    match target {
        None => Ok(vec![CompareTarget::C, CompareTarget::Rust]),
        Some("c") | Some("C") => Ok(vec![CompareTarget::C]),
        Some("rust") | Some("rs") | Some("Rust") => Ok(vec![CompareTarget::Rust]),
        Some(other) => {
            eprintln!("error: cible compare inconnue `{other}`");
            eprintln!("  usage: jkatems compare <fichier.jk>|suite [c|rust] [runs]");
            Err(ExitCode::from(2))
        }
    }
}

fn parse_opt_level_arg(value: &str) -> Result<Option<OptLevel>, ExitCode> {
    let Some(raw) = value.strip_prefix("--opt=") else {
        return Ok(None);
    };
    let level = match raw {
        "none" => OptLevel::None,
        "safe" => OptLevel::Safe,
        "ai" => OptLevel::Ai,
        "aggressive" => OptLevel::Aggressive,
        other => {
            eprintln!("error: niveau d'optimisation inconnu `{other}`");
            eprintln!("  valeurs acceptees: --opt=none, --opt=safe, --opt=ai, --opt=aggressive");
            return Err(ExitCode::from(2));
        }
    };
    Ok(Some(level))
}

fn parse_compare_size_arg(value: &str) -> Result<Option<CompareSize>, ExitCode> {
    let Some(raw) = value.strip_prefix("--size=") else {
        return Ok(None);
    };
    let size = match raw {
        "micro" => CompareSize::Micro,
        "small" => CompareSize::Small,
        "medium" => CompareSize::Medium,
        "large" => CompareSize::Large,
        "xlarge" => CompareSize::XLarge,
        other => {
            eprintln!("error: taille compare inconnue `{other}`");
            eprintln!(
                "  valeurs acceptees: --size=micro, --size=small, --size=medium, --size=large, --size=xlarge"
            );
            return Err(ExitCode::from(2));
        }
    };
    Ok(Some(size))
}

struct BenchmarkCase {
    suite: CompareSuite,
    name: &'static str,
    size: CompareSize,
    jkatems_source: Cow<'static, str>,
    c_source: Option<Cow<'static, str>>,
    rust_source: Option<Cow<'static, str>>,
}

impl BenchmarkCase {
    fn borrowed(
        suite: CompareSuite,
        name: &'static str,
        jkatems_source: &'static str,
        c_source: Option<&'static str>,
        rust_source: Option<&'static str>,
    ) -> Self {
        Self {
            suite,
            name,
            size: CompareSize::Micro,
            jkatems_source: Cow::Borrowed(jkatems_source),
            c_source: c_source.map(Cow::Borrowed),
            rust_source: rust_source.map(Cow::Borrowed),
        }
    }

    fn reference_source(&self, target: CompareTarget) -> Option<&str> {
        match target {
            CompareTarget::C => self.c_source.as_deref(),
            CompareTarget::Rust => self.rust_source.as_deref(),
        }
    }
}

#[derive(Clone, Debug)]
struct JkatemsCompareRun {
    no_opt: RunMeasurement,
    opt: RunMeasurement,
    before: FineMetrics,
    after: FineMetrics,
    fusion_count: usize,
}

#[derive(Clone, Debug, Default)]
struct FineMetrics {
    allocation_sites: usize,
    total_bytes_allocated: u64,
    tensor_copies: usize,
    temporary_tensors: usize,
    ir_nodes: usize,
}

fn build_and_run_jkatems_optimized_pair(
    source: &str,
    source_path: &Path,
    artifact_stem: &str,
    runs: usize,
    opt_level: OptLevel,
    force_no_opt: bool,
) -> Result<JkatemsCompareRun, ExitCode> {
    let build_dir = PathBuf::from("target").join("jkatems");
    fs::create_dir_all(&build_dir).map_err(|error| {
        eprintln!(
            "{}: error: creation impossible: {error}",
            build_dir.display()
        );
        ExitCode::from(1)
    })?;
    fs::write(source_path, source).map_err(|error| {
        eprintln!(
            "{}: error: ecriture impossible: {error}",
            source_path.display()
        );
        ExitCode::from(1)
    })?;

    let no_opt_output = match compile_source_to_llvm_ir_with_options(
        source,
        CompileOptions {
            optimize: false,
            opt_level: OptLevel::None,
        },
    ) {
        Ok(output) => output,
        Err(diagnostics) => {
            print_diagnostics(source_path, &diagnostics);
            return Err(ExitCode::from(1));
        }
    };
    let effective_opt_level = if force_no_opt {
        OptLevel::None
    } else {
        opt_level
    };
    let opt_output = match compile_source_to_llvm_ir_with_options(
        source,
        CompileOptions {
            optimize: effective_opt_level != OptLevel::None,
            opt_level: effective_opt_level,
        },
    ) {
        Ok(output) => output,
        Err(diagnostics) => {
            print_diagnostics(source_path, &diagnostics);
            return Err(ExitCode::from(1));
        }
    };

    let no_opt_executable_path = build_dir.join(format!("{artifact_stem}_jkatems_no_opt"));
    let opt_executable_path = build_dir.join(format!("{artifact_stem}_jkatems_opt"));
    let no_opt_artifacts = build_executable(
        source_path,
        &no_opt_output.llvm_ir,
        Some(no_opt_executable_path),
    )
    .map_err(|error| {
        eprintln!(
            "{}: error: build no-opt impossible: {error}",
            source_path.display()
        );
        ExitCode::from(1)
    })?;
    let opt_artifacts =
        build_executable(source_path, &opt_output.llvm_ir, Some(opt_executable_path)).map_err(
            |error| {
                eprintln!(
                    "{}: error: build opt impossible: {error}",
                    source_path.display()
                );
                ExitCode::from(1)
            },
        )?;

    let no_opt = run_measured(&no_opt_artifacts.executable_path, runs)?;
    let opt = run_measured(&opt_artifacts.executable_path, runs)?;
    if normalize_output(&no_opt.stdout) != normalize_output(&opt.stdout) {
        println!(
            "--- jkatems no-opt ---\n{}",
            String::from_utf8_lossy(&no_opt.stdout)
        );
        println!(
            "--- jkatems opt ---\n{}",
            String::from_utf8_lossy(&opt.stdout)
        );
        return Err(ExitCode::from(1));
    }

    let before = collect_fine_metrics(&no_opt_output.ir, &no_opt_output.llvm_ir);
    let after = collect_fine_metrics(&opt_output.ir, &opt_output.llvm_ir);
    let fusion_count = opt_output.optimization_stats.fusion_count;
    if should_reject_optimization(&before, &after, fusion_count, effective_opt_level) {
        return Ok(JkatemsCompareRun {
            no_opt: no_opt.clone(),
            opt: no_opt,
            before: before.clone(),
            after: before,
            fusion_count: 0,
        });
    }

    Ok(JkatemsCompareRun {
        no_opt,
        opt,
        before,
        after,
        fusion_count,
    })
}

fn build_and_run_jkatems_single(
    source: &str,
    source_path: &Path,
    artifact_stem: &str,
    runs: usize,
    opt_level: OptLevel,
) -> Result<RunMeasurement, ExitCode> {
    let build_dir = PathBuf::from("target").join("jkatems");
    fs::create_dir_all(&build_dir).map_err(|error| {
        eprintln!(
            "{}: error: creation impossible: {error}",
            build_dir.display()
        );
        ExitCode::from(1)
    })?;
    fs::write(source_path, source).map_err(|error| {
        eprintln!(
            "{}: error: ecriture impossible: {error}",
            source_path.display()
        );
        ExitCode::from(1)
    })?;

    let output = match compile_source_to_llvm_ir_with_options(
        source,
        CompileOptions {
            optimize: opt_level != OptLevel::None,
            opt_level,
        },
    ) {
        Ok(output) => output,
        Err(diagnostics) => {
            print_diagnostics(source_path, &diagnostics);
            return Err(ExitCode::from(1));
        }
    };
    let executable_path = build_dir.join(format!("{artifact_stem}_jkatems"));
    let artifacts =
        build_executable(source_path, &output.llvm_ir, Some(executable_path)).map_err(|error| {
            eprintln!(
                "{}: error: build Jkatems impossible: {error}",
                source_path.display()
            );
            ExitCode::from(1)
        })?;
    run_measured(&artifacts.executable_path, runs)
}

fn should_reject_optimization(
    before: &FineMetrics,
    after: &FineMetrics,
    fusion_count: usize,
    opt_level: OptLevel,
) -> bool {
    match opt_level {
        OptLevel::None => true,
        OptLevel::Aggressive => false,
        OptLevel::Safe | OptLevel::Ai => {
            fusion_count == 0
                || after.ir_nodes >= before.ir_nodes
                || after.allocation_sites >= before.allocation_sites
                || after.temporary_tensors >= before.temporary_tensors
        }
    }
}

fn print_jkatems_optimization_row(benchmark: &str, size: CompareSize, result: &JkatemsCompareRun) {
    let no_opt_ms = result.no_opt.average.as_secs_f64() * 1000.0;
    let opt_ms = result.opt.average.as_secs_f64() * 1000.0;
    let gain_time = percent_gain(no_opt_ms, opt_ms);
    let no_opt_rss = result.no_opt.max_rss_kb;
    let opt_rss = result.opt.max_rss_kb;
    let gain_mem = percent_gain(no_opt_rss as f64, opt_rss as f64);
    println!(
        "{benchmark},{},{no_opt_ms:.3},{opt_ms:.3},{gain_time:.2},{no_opt_rss},{opt_rss},{gain_mem:.2},{},{},{},{},{},{},{},{},{},{},{}",
        size.name(),
        result.before.allocation_sites,
        result.after.allocation_sites,
        result.before.total_bytes_allocated,
        result.after.total_bytes_allocated,
        result.before.tensor_copies,
        result.after.tensor_copies,
        result.before.temporary_tensors,
        result.after.temporary_tensors,
        result.before.ir_nodes,
        result.after.ir_nodes,
        result.fusion_count
    );
}

fn print_language_compare_row(
    case: &BenchmarkCase,
    language: &str,
    measurement: &RunMeasurement,
    status: &str,
) {
    println!(
        "{},{},{},{},{:.3},{},{},{}",
        case.suite.name(),
        case.name,
        case.size.name(),
        language,
        measurement.average.as_secs_f64() * 1000.0,
        measurement.max_rss_kb,
        stable_output_hash(&measurement.stdout),
        status
    );
}

fn print_language_compare_skip_row(case: &BenchmarkCase, language: &str) {
    println!(
        "{},{},{},{},0.000,0,0,SKIP",
        case.suite.name(),
        case.name,
        case.size.name(),
        language
    );
}

fn percent_gain(before: f64, after: f64) -> f64 {
    if before <= 0.0 {
        0.0
    } else {
        ((before - after) / before) * 100.0
    }
}

fn count_runtime_alloc_sites(llvm_ir: &str) -> usize {
    [
        "call ptr @jkt_tensor_alloc(",
        "call ptr @jkt_tensor_alloc_in_arena(",
        "call ptr @jkt_tensor_desc_alloc(",
        "call ptr @jkt_tensor_i64_array_alloc(",
        "call ptr @jkt_object_alloc(",
    ]
    .iter()
    .map(|needle| llvm_ir.matches(needle).count())
    .sum()
}

fn collect_fine_metrics(module: &ir::IrModule, llvm_ir: &str) -> FineMetrics {
    let mut metrics = FineMetrics {
        allocation_sites: count_runtime_alloc_sites(llvm_ir),
        tensor_copies: llvm_ir.matches("call void @jkt_tensor_copy(").count(),
        ..FineMetrics::default()
    };
    for function in &module.functions {
        metrics.ir_nodes += 1;
        collect_body_metrics(&function.body, &mut metrics);
    }
    metrics
}

fn collect_body_metrics(body: &[ir::IrStmt], metrics: &mut FineMetrics) {
    for stmt in body {
        collect_stmt_metrics(stmt, metrics);
    }
}

fn collect_stmt_metrics(stmt: &ir::IrStmt, metrics: &mut FineMetrics) {
    metrics.ir_nodes += 1;
    match stmt {
        ir::IrStmt::Let { value, .. }
        | ir::IrStmt::Assign { value, .. }
        | ir::IrStmt::Expr(value) => collect_expr_metrics(value, metrics),
        ir::IrStmt::FieldAssign { object, value, .. } => {
            collect_expr_metrics(object, metrics);
            collect_expr_metrics(value, metrics);
        }
        ir::IrStmt::If {
            condition,
            then_body,
            else_body,
        } => {
            collect_expr_metrics(condition, metrics);
            collect_body_metrics(then_body, metrics);
            collect_body_metrics(else_body, metrics);
        }
        ir::IrStmt::While { condition, body } => {
            collect_expr_metrics(condition, metrics);
            collect_body_metrics(body, metrics);
        }
        ir::IrStmt::For {
            initializer,
            condition,
            update,
            body,
        } => {
            collect_stmt_metrics(initializer, metrics);
            collect_expr_metrics(condition, metrics);
            collect_stmt_metrics(update, metrics);
            collect_body_metrics(body, metrics);
        }
        ir::IrStmt::Return(Some(expr)) => collect_expr_metrics(expr, metrics),
        ir::IrStmt::Try {
            body, catch_body, ..
        } => {
            collect_body_metrics(body, metrics);
            collect_body_metrics(catch_body, metrics);
        }
        ir::IrStmt::Profile { body } => collect_body_metrics(body, metrics),
        ir::IrStmt::Break | ir::IrStmt::Continue | ir::IrStmt::Return(None) => {}
    }
}

fn collect_expr_metrics(expr: &ir::IrExpr, metrics: &mut FineMetrics) {
    metrics.ir_nodes += 1;
    match &expr.kind {
        ir::IrExprKind::TensorLiteral { info, values, .. } => {
            metrics.temporary_tensors += 1;
            metrics.total_bytes_allocated += tensor_static_bytes(info).unwrap_or(0);
            for value in values {
                collect_expr_metrics(value, metrics);
            }
        }
        ir::IrExprKind::TensorOp { args, .. } => {
            metrics.temporary_tensors += 1;
            if let Some(info) = &expr.tensor {
                metrics.total_bytes_allocated += tensor_static_bytes(info).unwrap_or(0);
            }
            for arg in args {
                collect_expr_metrics(arg, metrics);
            }
        }
        ir::IrExprKind::Unary { expr, .. }
        | ir::IrExprKind::Cast { value: expr }
        | ir::IrExprKind::Read { prompt: expr } => {
            collect_expr_metrics(expr, metrics);
        }
        ir::IrExprKind::Binary { left, right, .. } => {
            collect_expr_metrics(left, metrics);
            collect_expr_metrics(right, metrics);
        }
        ir::IrExprKind::Call { args, .. } | ir::IrExprKind::DynamicCall { args, .. } => {
            for arg in args {
                collect_expr_metrics(arg, metrics);
            }
        }
        ir::IrExprKind::ObjectConstruct {
            fields, init_args, ..
        } => {
            for (_, value) in fields {
                collect_expr_metrics(value, metrics);
            }
            for arg in init_args {
                collect_expr_metrics(arg, metrics);
            }
        }
        ir::IrExprKind::LoadModel { fields, path, .. } => {
            for (_, value) in fields {
                collect_expr_metrics(value, metrics);
            }
            collect_expr_metrics(path, metrics);
        }
        ir::IrExprKind::SaveModel { object, path } => {
            collect_expr_metrics(object, metrics);
            collect_expr_metrics(path, metrics);
        }
        ir::IrExprKind::ObjectField { object, .. } | ir::IrExprKind::Print { value: object } => {
            collect_expr_metrics(object, metrics);
        }
        ir::IrExprKind::Integer(_)
        | ir::IrExprKind::Float(_)
        | ir::IrExprKind::Bool(_)
        | ir::IrExprKind::String(_)
        | ir::IrExprKind::Variable(_) => {}
    }
}

fn tensor_static_bytes(info: &ir::TensorInfo) -> Option<u64> {
    let mut elements = 1u64;
    for dimension in &info.shape {
        match dimension {
            ir::TensorShapeDim::Static(value) => {
                elements = elements.checked_mul(u64::try_from(*value).ok()?)?;
            }
            ir::TensorShapeDim::Dynamic(_) => return None,
        }
    }
    elements.checked_mul(tensor_element_byte_size(info.element) as u64)
}

fn tensor_element_byte_size(element: ir::TensorElement) -> usize {
    match element {
        ir::TensorElement::Int4 | ir::TensorElement::Int8 | ir::TensorElement::UInt8 => 1,
        ir::TensorElement::Int16 | ir::TensorElement::UInt16 => 2,
        ir::TensorElement::Int32
        | ir::TensorElement::UInt32
        | ir::TensorElement::Float4
        | ir::TensorElement::Float8
        | ir::TensorElement::Float16
        | ir::TensorElement::Float32 => 4,
        ir::TensorElement::Int64 | ir::TensorElement::UInt64 | ir::TensorElement::Float64 => 8,
    }
}

fn build_and_run_reference(
    target: CompareTarget,
    stem: &str,
    c_source: &str,
    rust_source: &str,
    runs: usize,
) -> Result<RunMeasurement, ExitCode> {
    let build_dir = PathBuf::from("target").join("jkatems");
    if let Err(error) = fs::create_dir_all(&build_dir) {
        eprintln!(
            "{}: error: creation impossible: {error}",
            build_dir.display()
        );
        return Err(ExitCode::from(1));
    }
    match target {
        CompareTarget::C => {
            let source_path = build_dir.join(format!("{stem}_compare_ref.c"));
            let executable_path = build_dir.join(format!("{stem}_compare_ref_c"));
            fs::write(&source_path, c_source).map_err(|error| {
                eprintln!(
                    "{}: error: ecriture impossible: {error}",
                    source_path.display()
                );
                ExitCode::from(1)
            })?;
            run_status(
                "clang",
                &[
                    source_path.to_string_lossy().as_ref(),
                    "-O2",
                    "-o",
                    executable_path.to_string_lossy().as_ref(),
                    "-lm",
                ],
            )?;
            run_measured(&executable_path, runs)
        }
        CompareTarget::Rust => {
            let source_path = build_dir.join(format!("{stem}_compare_ref.rs"));
            let executable_path = build_dir.join(format!("{stem}_compare_ref_rust"));
            fs::write(&source_path, rust_source).map_err(|error| {
                eprintln!(
                    "{}: error: ecriture impossible: {error}",
                    source_path.display()
                );
                ExitCode::from(1)
            })?;
            run_status(
                "rustc",
                &[
                    source_path.to_string_lossy().as_ref(),
                    "-O",
                    "--crate-name",
                    "jkatems_compare_ref",
                    "-o",
                    executable_path.to_string_lossy().as_ref(),
                ],
            )?;
            run_measured(&executable_path, runs)
        }
    }
}

fn run_status(program: &str, args: &[&str]) -> Result<(), ExitCode> {
    let output = Command::new(program).args(args).output().map_err(|error| {
        eprintln!("error: execution de `{program}` impossible: {error}");
        ExitCode::from(1)
    })?;
    if output.status.success() {
        return Ok(());
    }
    eprintln!("error: `{program}` a echoue avec {}", output.status);
    if !output.stderr.is_empty() {
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
    }
    Err(ExitCode::from(1))
}

fn normalize_output(output: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(output)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToString::to_string)
        .collect()
}

fn stable_output_hash(output: &[u8]) -> u64 {
    output.iter().fold(1469598103934665603u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(1099511628211)
    })
}

fn benchmark_cases(
    suite_filter: CompareSuite,
    size_filter: Option<CompareSize>,
) -> Vec<BenchmarkCase> {
    let mut cases = vec![
        BenchmarkCase::borrowed(
            CompareSuite::Classic,
            "sort",
            JK_CLASSIC_SORT,
            Some(C_CLASSIC_SORT),
            Some(RS_CLASSIC_SORT),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::Classic,
            "search",
            JK_CLASSIC_SEARCH,
            Some(C_CLASSIC_SEARCH),
            Some(RS_CLASSIC_SEARCH),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::Classic,
            "loops",
            JK_CLASSIC_LOOPS,
            Some(C_CLASSIC_LOOPS),
            Some(RS_CLASSIC_LOOPS),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::Classic,
            "recursion",
            JK_CLASSIC_RECURSION,
            Some(C_CLASSIC_RECURSION),
            Some(RS_CLASSIC_RECURSION),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::Classic,
            "allocations",
            JK_CLASSIC_ALLOCATIONS,
            Some(C_CLASSIC_ALLOCATIONS),
            Some(RS_CLASSIC_ALLOCATIONS),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::Numeric,
            "vector_sum",
            JK_NUMERIC_VECTOR_SUM,
            Some(C_NUMERIC_VECTOR_SUM),
            Some(RS_NUMERIC_VECTOR_SUM),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::Numeric,
            "dot_product",
            JK_NUMERIC_DOT_PRODUCT,
            Some(C_NUMERIC_DOT_PRODUCT),
            Some(RS_NUMERIC_DOT_PRODUCT),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::Numeric,
            "matmul",
            JK_NUMERIC_MATMUL,
            Some(C_NUMERIC_MATMUL),
            Some(RS_NUMERIC_MATMUL),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::Numeric,
            "relu",
            JK_NUMERIC_RELU,
            Some(C_NUMERIC_RELU),
            Some(RS_NUMERIC_RELU),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::Numeric,
            "softmax",
            JK_NUMERIC_SOFTMAX,
            Some(C_NUMERIC_SOFTMAX),
            Some(RS_NUMERIC_SOFTMAX),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::Ai,
            "linear_regression",
            JK_AI_LINEAR_REGRESSION,
            Some(C_AI_LINEAR_REGRESSION),
            Some(RS_AI_LINEAR_REGRESSION),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::Ai,
            "perceptron",
            JK_AI_PERCEPTRON,
            Some(C_AI_PERCEPTRON),
            Some(RS_AI_PERCEPTRON),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::Ai,
            "mlp_simple",
            JK_AI_MLP_SIMPLE,
            Some(C_AI_MLP_SIMPLE),
            Some(RS_AI_MLP_SIMPLE),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::Ai,
            "saved_weights_inference",
            JK_AI_SAVED_WEIGHTS,
            Some(C_AI_SAVED_WEIGHTS),
            Some(RS_AI_SAVED_WEIGHTS),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::AiOpt,
            "fused_mlp_loop",
            JK_AI_OPT_FUSED_MLP_LOOP,
            Some(C_AI_OPT_FUSED_MLP_LOOP),
            Some(RS_AI_OPT_FUSED_MLP_LOOP),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::AiOpt,
            "softmax_loop",
            JK_AI_OPT_SOFTMAX_LOOP,
            Some(C_AI_OPT_SOFTMAX_LOOP),
            Some(RS_AI_OPT_SOFTMAX_LOOP),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::AiOpt,
            "mlp_softmax_fusion",
            JK_AI_OPT_MLP_SOFTMAX_FUSION,
            Some(C_AI_OPT_MLP_SOFTMAX_FUSION),
            Some(RS_AI_OPT_MLP_SOFTMAX_FUSION),
        ),
        BenchmarkCase::borrowed(
            CompareSuite::AiOpt,
            "cached_model_loop",
            JK_AI_OPT_CACHED_MODEL_LOOP,
            Some(C_AI_OPT_CACHED_MODEL_LOOP),
            Some(RS_AI_OPT_CACHED_MODEL_LOOP),
        ),
    ];
    if suite_filter.includes(CompareSuite::AiSize) {
        for size in [
            CompareSize::Small,
            CompareSize::Medium,
            CompareSize::Large,
            CompareSize::XLarge,
        ] {
            if size_filter.is_none_or(|expected| expected == size) {
                cases.push(generated_size_benchmark(size));
            }
        }
    }
    cases
}

fn generated_size_benchmark(size: CompareSize) -> BenchmarkCase {
    let dim = size.matrix_dim().unwrap_or(64);
    BenchmarkCase {
        suite: CompareSuite::AiSize,
        name: "matmul_relu_matrix",
        size,
        jkatems_source: Cow::Owned(format_size_matmul_relu_source(dim)),
        c_source: Some(Cow::Owned(format_size_matmul_relu_c_source(dim))),
        rust_source: Some(Cow::Owned(format_size_matmul_relu_rust_source(dim))),
    }
}

fn format_size_matmul_relu_source(dim: usize) -> String {
    let values = repeated_i32_values(dim * dim);
    format!(
        "\
fun main() -> Int32 {{
    a: Tensor<Int32, shape=[{dim}, {dim}]> = tensor({values})
    b: Tensor<Int32, shape=[{dim}, {dim}]> = tensor({values})
    out: Tensor<Int32, shape=[{dim}, {dim}]> = relu(matmul(a, b))
    return 0
}}
"
    )
}

fn repeated_i32_values(count: usize) -> String {
    let mut values = String::with_capacity(count.saturating_mul(3));
    for index in 0..count {
        if index > 0 {
            values.push_str(", ");
        }
        values.push('1');
    }
    values
}

fn format_size_matmul_relu_c_source(dim: usize) -> String {
    format!(
        r#"#include <stdlib.h>
int main(void) {{
    int *a = malloc(sizeof(int) * {dim} * {dim});
    int *b = malloc(sizeof(int) * {dim} * {dim});
    int *out = malloc(sizeof(int) * {dim} * {dim});
    if (!a || !b || !out) return 2;
    for (int i = 0; i < {dim} * {dim}; i++) {{
        a[i] = 1;
        b[i] = 1;
        out[i] = 0;
    }}
    for (int row = 0; row < {dim}; row++) {{
        for (int col = 0; col < {dim}; col++) {{
            int acc = 0;
            for (int k = 0; k < {dim}; k++) {{
                acc += a[row * {dim} + k] * b[k * {dim} + col];
            }}
            out[row * {dim} + col] = acc > 0 ? acc : 0;
        }}
    }}
    free(a);
    free(b);
    free(out);
    return 0;
}}
"#
    )
}

fn format_size_matmul_relu_rust_source(dim: usize) -> String {
    format!(
        r#"fn main() {{
    let mut a = vec![1i32; {dim} * {dim}];
    let mut b = vec![1i32; {dim} * {dim}];
    let mut out = vec![0i32; {dim} * {dim}];
    a = std::hint::black_box(a);
    b = std::hint::black_box(b);
    for row in 0..{dim} {{
        for col in 0..{dim} {{
            let mut acc = 0i32;
            for k in 0..{dim} {{
                acc += a[row * {dim} + k] * b[k * {dim} + col];
            }}
            out[row * {dim} + col] = if acc > 0 {{ acc }} else {{ 0 }};
        }}
    }}
    std::hint::black_box(out);
}}
"#
    )
}

const JK_CLASSIC_SORT: &str = r#"
fun main() -> Int32 {
    a: Int32 = 8
    b: Int32 = 3
    c: Int32 = 7
    d: Int32 = 1
    tmp: Int32 = 0
    if a > b {
        tmp = a
        a = b
        b = tmp
    }
    if c > d {
        tmp = c
        c = d
        d = tmp
    }
    if a > c {
        tmp = a
        a = c
        c = tmp
    }
    if b > d {
        tmp = b
        b = d
        d = tmp
    }
    if b > c {
        tmp = b
        b = c
        c = tmp
    }
    print(a)
    print(b)
    print(c)
    print(d)
    return 0
}
"#;

#[allow(dead_code)]
const C_CLASSIC_SORT: &str = r#"#include <stdio.h>
int main(void){int a=8,b=3,c=7,d=1,t=0;if(a>b){t=a;a=b;b=t;}if(c>d){t=c;c=d;d=t;}if(a>c){t=a;a=c;c=t;}if(b>d){t=b;b=d;d=t;}if(b>c){t=b;b=c;c=t;}printf("%d\n%d\n%d\n%d\n",a,b,c,d);return 0;}
"#;

#[allow(dead_code)]
const RS_CLASSIC_SORT: &str = r#"fn main(){let(mut a,mut b,mut c,mut d)=(8,3,7,1);let mut t;if a>b{t=a;a=b;b=t;}if c>d{t=c;c=d;d=t;}if a>c{t=a;a=c;c=t;}if b>d{t=b;b=d;d=t;}if b>c{t=b;b=c;c=t;}println!("{a}\n{b}\n{c}\n{d}");}
"#;

const JK_CLASSIC_SEARCH: &str = r#"
fun main() -> Int32 {
    i: Int32 = 0
    one: Int32 = 1
    found: Bool = false
    while i < 128 {
        if i == 73 { found = true }
        i = i + one
    }
    print(found)
    return 0
}
"#;

#[allow(dead_code)]
const C_CLASSIC_SEARCH: &str = r#"#include <stdio.h>
int main(void){int found=0;for(int i=0;i<128;i++){if(i==73)found=1;}puts(found?"true":"false");return 0;}
"#;

#[allow(dead_code)]
const RS_CLASSIC_SEARCH: &str = r#"fn main(){let mut found=false;for i in 0..128{if i==73{found=true;}}println!("{}", if found{"true"}else{"false"});}
"#;

const JK_CLASSIC_LOOPS: &str = r#"
fun main() -> Int32 {
    total: Int32 = 0
    one: Int32 = 1
    for (i: Int32 = 0; i < 1000; i = i + one) {
        total = total + i
    }
    print(total)
    return 0
}
"#;

#[allow(dead_code)]
const C_CLASSIC_LOOPS: &str = r#"#include <stdio.h>
int main(void){int total=0;for(int i=0;i<1000;i++)total+=i;printf("%d\n",total);return 0;}
"#;

#[allow(dead_code)]
const RS_CLASSIC_LOOPS: &str = r#"fn main(){let mut total=0i32;for i in 0..1000{total+=i;}println!("{total}");}
"#;

const JK_CLASSIC_RECURSION: &str = r#"
fun fact(n: Int32) -> Int32 {
    one: Int32 = 1
    if n <= one { return one }
    return n * fact(n - one)
}
fun main() -> Int32 {
    ten: Int32 = 10
    print(fact(ten))
    return 0
}
"#;

#[allow(dead_code)]
const C_CLASSIC_RECURSION: &str = r#"#include <stdio.h>
int fact(int n){return n<=1?1:n*fact(n-1);}int main(void){printf("%d\n",fact(10));return 0;}
"#;

#[allow(dead_code)]
const RS_CLASSIC_RECURSION: &str = r#"fn fact(n:i32)->i32{if n<=1{1}else{n*fact(n-1)}}fn main(){println!("{}",fact(10));}
"#;

const JK_CLASSIC_ALLOCATIONS: &str = r#"
class Boxed () { value: Int32 = 7 }
fun main() -> Int32 {
    total: Int32 = 0
    item1: Boxed = Boxed()
    total = total + item1.value
    item2: Boxed = Boxed()
    total = total + item2.value
    item3: Boxed = Boxed()
    total = total + item3.value
    item4: Boxed = Boxed()
    total = total + item4.value
    item5: Boxed = Boxed()
    total = total + item5.value
    item6: Boxed = Boxed()
    total = total + item6.value
    item7: Boxed = Boxed()
    total = total + item7.value
    item8: Boxed = Boxed()
    total = total + item8.value
    item9: Boxed = Boxed()
    total = total + item9.value
    item10: Boxed = Boxed()
    total = total + item10.value
    item11: Boxed = Boxed()
    total = total + item11.value
    item12: Boxed = Boxed()
    total = total + item12.value
    item13: Boxed = Boxed()
    total = total + item13.value
    item14: Boxed = Boxed()
    total = total + item14.value
    item15: Boxed = Boxed()
    total = total + item15.value
    item16: Boxed = Boxed()
    total = total + item16.value
    item17: Boxed = Boxed()
    total = total + item17.value
    item18: Boxed = Boxed()
    total = total + item18.value
    item19: Boxed = Boxed()
    total = total + item19.value
    item20: Boxed = Boxed()
    total = total + item20.value
    print(total)
    return 0
}
"#;

#[allow(dead_code)]
const C_CLASSIC_ALLOCATIONS: &str = r#"#include <stdio.h>
#include <stdlib.h>
typedef struct{int value;}Boxed;int main(void){int total=0;for(int i=0;i<20;i++){Boxed* item=(Boxed*)malloc(sizeof(Boxed));item->value=7;total+=item->value;free(item);}printf("%d\n",total);return 0;}
"#;

#[allow(dead_code)]
const RS_CLASSIC_ALLOCATIONS: &str = r#"struct Boxed{value:i32}fn main(){let mut total=0;for _ in 0..20{let item=Box::new(Boxed{value:7});total+=item.value;}println!("{total}");}
"#;

const JK_NUMERIC_VECTOR_SUM: &str = r#"
fun main() -> Int32 {
    total: Int32 = 0
    one: Int32 = 1
    for (i: Int32 = 1; i <= 128; i = i + one) { total = total + i }
    print(total)
    return 0
}
"#;

#[allow(dead_code)]
const C_NUMERIC_VECTOR_SUM: &str = r#"#include <stdio.h>
int main(void){int total=0;for(int i=1;i<=128;i++)total+=i;printf("%d\n",total);return 0;}
"#;

#[allow(dead_code)]
const RS_NUMERIC_VECTOR_SUM: &str = r#"fn main(){let mut total=0;for i in 1..=128{total+=i;}println!("{total}");}
"#;

const JK_NUMERIC_DOT_PRODUCT: &str = r#"
fun main() -> Int32 {
    total: Int32 = 0
    one: Int32 = 1
    for (i: Int32 = 1; i <= 32; i = i + one) { total = total + (i * (i + one)) }
    print(total)
    return 0
}
"#;

#[allow(dead_code)]
const C_NUMERIC_DOT_PRODUCT: &str = r#"#include <stdio.h>
int main(void){int total=0;for(int i=1;i<=32;i++)total+=i*(i+1);printf("%d\n",total);return 0;}
"#;

#[allow(dead_code)]
const RS_NUMERIC_DOT_PRODUCT: &str = r#"fn main(){let mut total=0;for i in 1..=32{total+=i*(i+1);}println!("{total}");}
"#;

const JK_NUMERIC_MATMUL: &str = r#"
fun main() -> Int32 {
    a: Tensor<Int32, shape=[1, 2]> = tensor(5, 6)
    b: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
    out: Tensor<Int32, shape=[1, 2]> = matmul(a, b)
    print(out)
    return 0
}
"#;

#[allow(dead_code)]
const C_NUMERIC_MATMUL: &str = C_COMPARE_REFERENCE;
#[allow(dead_code)]
const RS_NUMERIC_MATMUL: &str = RUST_COMPARE_REFERENCE;

const JK_NUMERIC_RELU: &str = r#"
fun main() -> Int32 {
    x: Tensor<Int32, shape=[2, 2]> = tensor(-1, 2, -3, 4)
    y: Tensor<Int32, shape=[2, 2]> = relu(x)
    print(y)
    return 0
}
"#;

#[allow(dead_code)]
const C_NUMERIC_RELU: &str = r#"#include <stdio.h>
int main(void){int x[4]={-1,2,-3,4};puts("Tensor<Int32, shape=[2, 2]>");for(int i=0;i<4;i++)printf("%d\n",x[i]>0?x[i]:0);return 0;}
"#;

#[allow(dead_code)]
const RS_NUMERIC_RELU: &str = r#"fn main(){let x=[-1,2,-3,4];println!("Tensor<Int32, shape=[2, 2]>");for v in x{println!("{}", if v>0{v}else{0});}}
"#;

const JK_NUMERIC_SOFTMAX: &str = r#"
fun main() -> Int32 {
    x: Tensor<Float64, shape=[1, 2]> = tensor(0.0, 0.0)
    y: Tensor<Float64, shape=[1, 2]> = softmax(x)
    print(y)
    return 0
}
"#;

#[allow(dead_code)]
const C_NUMERIC_SOFTMAX: &str = r#"#include <stdio.h>
int main(void){puts("Tensor<Float64, shape=[1, 2]>");printf("%f\n%f\n",0.5,0.5);return 0;}
"#;

#[allow(dead_code)]
const RS_NUMERIC_SOFTMAX: &str = r#"fn main(){println!("Tensor<Float64, shape=[1, 2]>");println!("{:.6}",0.5f64);println!("{:.6}",0.5f64);}
"#;

const JK_AI_LINEAR_REGRESSION: &str = r#"
fun main() -> Int32 {
    x: Float64 = 3.0
    w: Float64 = 2.0
    b: Float64 = 1.0
    y: Float64 = (w * x) + b
    print(y)
    return 0
}
"#;

#[allow(dead_code)]
const C_AI_LINEAR_REGRESSION: &str = r#"#include <stdio.h>
int main(void){double y=2.0*3.0+1.0;printf("%f\n",y);return 0;}
"#;

#[allow(dead_code)]
const RS_AI_LINEAR_REGRESSION: &str = r#"fn main(){let y=2.0f64*3.0+1.0;println!("{:.6}",y);}
"#;

const JK_AI_PERCEPTRON: &str = r#"
fun main() -> Int32 {
    x1: Float64 = 2.0
    x2: Float64 = 1.0
    w1: Float64 = 1.0
    w2: Float64 = -1.0
    score: Float64 = (x1 * w1) + (x2 * w2)
    print(score > 0.0)
    return 0
}
"#;

#[allow(dead_code)]
const C_AI_PERCEPTRON: &str = r#"#include <stdio.h>
int main(void){double score=2.0*1.0+1.0*(-1.0);puts(score>0.0?"true":"false");return 0;}
"#;

#[allow(dead_code)]
const RS_AI_PERCEPTRON: &str = r#"fn main(){let score=2.0f64*1.0+1.0*(-1.0);println!("{}", if score>0.0{"true"}else{"false"});}
"#;

const JK_AI_MLP_SIMPLE: &str = r#"
fun main() -> Int32 {
    x: Tensor<Int32, shape=[1, 2]> = tensor(5, 6)
    w: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
    hidden: Tensor<Int32, shape=[1, 2]> = relu(matmul(x, w))
    print(hidden)
    return 0
}
"#;

#[allow(dead_code)]
const C_AI_MLP_SIMPLE: &str = C_COMPARE_REFERENCE;
#[allow(dead_code)]
const RS_AI_MLP_SIMPLE: &str = RUST_COMPARE_REFERENCE;

const JK_AI_SAVED_WEIGHTS: &str = r#"
model Linear {
    weights: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
    fun apply(x: Tensor<Int32, shape=[1, 2]>) -> Tensor<Int32, shape=[1, 2]> {
        return matmul(x, self.weights)
    }
}
fun main() -> Int32 {
    layer: Linear = Linear()
    save_model(layer, "target/jkatems/compare_ai_saved_weights.jkm")
    loaded: Linear = load_model("target/jkatems/compare_ai_saved_weights.jkm")
    x: Tensor<Int32, shape=[1, 2]> = tensor(5, 6)
    out: Tensor<Int32, shape=[1, 2]> = loaded.apply(x)
    print(out)
    return 0
}
"#;

#[allow(dead_code)]
const C_AI_SAVED_WEIGHTS: &str = C_COMPARE_REFERENCE;
#[allow(dead_code)]
const RS_AI_SAVED_WEIGHTS: &str = RUST_COMPARE_REFERENCE;

const JK_AI_OPT_FUSED_MLP_LOOP: &str = r#"
fun main() -> Int32 {
    x: Tensor<Int32, shape=[1, 2]> = tensor(5, 6)
    w: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
    out: Tensor<Int32, shape=[1, 2]> = tensor(0, 0)
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    out = relu(matmul(x, w))
    print(out)
    return 0
}
"#;

#[allow(dead_code)]
const C_AI_OPT_FUSED_MLP_LOOP: &str = r#"#include <stdio.h>
int main(void) {
    volatile int a[2] = {5, 6};
    volatile int b[4] = {1, 2, 3, 4};
    int out[2] = {0, 0};
    volatile int repeat = 30;
    for (int iter = 0; iter < repeat; iter++) {
        out[0] = 0;
        out[1] = 0;
        for (int col = 0; col < 2; col++) {
            for (int k = 0; k < 2; k++) {
                out[col] += a[k] * b[k * 2 + col];
            }
            if (out[col] < 0) out[col] = 0;
        }
    }
    puts("Tensor<Int32, shape=[1, 2]>");
    printf("%d\n%d\n", out[0], out[1]);
    return 0;
}
"#;

#[allow(dead_code)]
const RS_AI_OPT_FUSED_MLP_LOOP: &str = r#"fn main() {
    let a = std::hint::black_box([5i32, 6i32]);
    let b = std::hint::black_box([1i32, 2i32, 3i32, 4i32]);
    let mut out = [0i32, 0i32];
    let repeat = std::hint::black_box(30);
    for _ in 0..repeat {
        out = [0, 0];
        for col in 0..2 {
            for k in 0..2 {
                out[col] += a[k] * b[k * 2 + col];
            }
            if out[col] < 0 {
                out[col] = 0;
            }
        }
    }
    println!("Tensor<Int32, shape=[1, 2]>");
    println!("{}", out[0]);
    println!("{}", out[1]);
}
"#;

const JK_AI_OPT_SOFTMAX_LOOP: &str = r#"
fun main() -> Int32 {
    x: Tensor<Float64, shape=[1, 2]> = tensor(0.0, 0.0)
    out: Tensor<Float64, shape=[1, 2]> = tensor(0.0, 0.0)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    out = softmax(x)
    print(out)
    return 0
}
"#;

#[allow(dead_code)]
const C_AI_OPT_SOFTMAX_LOOP: &str = r#"#include <math.h>
#include <stdio.h>
int main(void) {
    volatile double x[2] = {0.0, 0.0};
    double out[2] = {0.0, 0.0};
    volatile int repeat = 30;
    for (int iter = 0; iter < repeat; iter++) {
        double max = x[0] > x[1] ? x[0] : x[1];
        double e0 = exp(x[0] - max);
        double e1 = exp(x[1] - max);
        double sum = e0 + e1;
        out[0] = e0 / sum;
        out[1] = e1 / sum;
    }
    puts("Tensor<Float64, shape=[1, 2]>");
    printf("%f\n%f\n", out[0], out[1]);
    return 0;
}
"#;

#[allow(dead_code)]
const RS_AI_OPT_SOFTMAX_LOOP: &str = r#"fn main() {
    let x = std::hint::black_box([0.0f64, 0.0f64]);
    let mut out = [0.0f64, 0.0f64];
    let repeat = std::hint::black_box(30);
    for _ in 0..repeat {
        let max = x[0].max(x[1]);
        let e0 = (x[0] - max).exp();
        let e1 = (x[1] - max).exp();
        let sum = e0 + e1;
        out[0] = e0 / sum;
        out[1] = e1 / sum;
    }
    println!("Tensor<Float64, shape=[1, 2]>");
    println!("{:.6}", out[0]);
    println!("{:.6}", out[1]);
}
"#;

const JK_AI_OPT_MLP_SOFTMAX_FUSION: &str = r#"
fun main() -> Int32 {
    x: Tensor<Float64, shape=[1, 2]> = tensor(5.0, 6.0)
    w: Tensor<Float64, shape=[2, 2]> = tensor(1.0, 2.0, 3.0, 4.0)
    out: Tensor<Float64, shape=[1, 2]> = softmax(relu(matmul(x, w)))
    print(out)
    return 0
}
"#;

#[allow(dead_code)]
const C_AI_OPT_MLP_SOFTMAX_FUSION: &str = r#"#include <math.h>
#include <stdio.h>
int main(void) {
    double x[2] = {5.0, 6.0};
    double w[4] = {1.0, 2.0, 3.0, 4.0};
    double hidden[2] = {0.0, 0.0};
    for (int col = 0; col < 2; col++) {
        for (int k = 0; k < 2; k++) {
            hidden[col] += x[k] * w[k * 2 + col];
        }
        if (hidden[col] < 0.0) hidden[col] = 0.0;
    }
    double max = hidden[0] > hidden[1] ? hidden[0] : hidden[1];
    double e0 = exp(hidden[0] - max);
    double e1 = exp(hidden[1] - max);
    double sum = e0 + e1;
    puts("Tensor<Float64, shape=[1, 2]>");
    printf("%f\n%f\n", e0 / sum, e1 / sum);
    return 0;
}
"#;

#[allow(dead_code)]
const RS_AI_OPT_MLP_SOFTMAX_FUSION: &str = r#"fn main() {
    let x = [5.0f64, 6.0f64];
    let w = [1.0f64, 2.0f64, 3.0f64, 4.0f64];
    let mut hidden = [0.0f64, 0.0f64];
    for col in 0..2 {
        for k in 0..2 {
            hidden[col] += x[k] * w[k * 2 + col];
        }
        if hidden[col] < 0.0 {
            hidden[col] = 0.0;
        }
    }
    let max = hidden[0].max(hidden[1]);
    let e0 = (hidden[0] - max).exp();
    let e1 = (hidden[1] - max).exp();
    let sum = e0 + e1;
    println!("Tensor<Float64, shape=[1, 2]>");
    println!("{:.6}", e0 / sum);
    println!("{:.6}", e1 / sum);
}
"#;

const JK_AI_OPT_CACHED_MODEL_LOOP: &str = r#"
model Linear {
    weights: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
    fun apply(x: Tensor<Int32, shape=[1, 2]>) -> Tensor<Int32, shape=[1, 2]> {
        return relu(matmul(x, self.weights))
    }
}
fun main() -> Int32 {
    layer: Linear = Linear()
    save_model(layer, "target/jkatems/compare_ai_opt_cached_model.jkm")
    loaded: Linear = load_model("target/jkatems/compare_ai_opt_cached_model.jkm")
    x: Tensor<Int32, shape=[1, 2]> = tensor(5, 6)
    out: Tensor<Int32, shape=[1, 2]> = tensor(0, 0)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    out = loaded.apply(x)
    print(out)
    return 0
}
"#;

#[allow(dead_code)]
const C_AI_OPT_CACHED_MODEL_LOOP: &str = C_AI_OPT_FUSED_MLP_LOOP;
#[allow(dead_code)]
const RS_AI_OPT_CACHED_MODEL_LOOP: &str = RS_AI_OPT_FUSED_MLP_LOOP;

#[allow(dead_code)]
const C_COMPARE_REFERENCE: &str = r#"#include <stdio.h>
int main(void) {
    int a[2] = {5, 6};
    int b[4] = {1, 2, 3, 4};
    int out[2] = {0, 0};
    for (int col = 0; col < 2; col++) {
        for (int k = 0; k < 2; k++) {
            out[col] += a[k] * b[k * 2 + col];
        }
        if (out[col] < 0) out[col] = 0;
    }
    puts("Tensor<Int32, shape=[1, 2]>");
    printf("%d\n%d\n", out[0], out[1]);
    return 0;
}
"#;

const RUST_COMPARE_REFERENCE: &str = r#"fn main() {
    let a = [5i32, 6i32];
    let b = [1i32, 2i32, 3i32, 4i32];
    let mut out = [0i32, 0i32];
    for col in 0..2 {
        for k in 0..2 {
            out[col] += a[k] * b[k * 2 + col];
        }
        if out[col] < 0 {
            out[col] = 0;
        }
    }
    println!("Tensor<Int32, shape=[1, 2]>");
    println!("{}", out[0]);
    println!("{}", out[1]);
}
"#;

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
                println!("dependances: {}", manifest.dependencies.len());
                for dependency in &manifest.dependencies {
                    match &dependency.requirement {
                        DependencyRequirement::Path(path) => {
                            println!("  {} path {}", dependency.name, path);
                        }
                        DependencyRequirement::Version(version) => {
                            println!("  {} version {}", dependency.name, version);
                        }
                    }
                }
            }
            Ok(())
        }
        Err(diagnostics) => {
            print_diagnostics(&path, &diagnostics);
            Err(ExitCode::from(1))
        }
    }
}

fn package_add(path: PathBuf, name: &str, requirement: &str) -> Result<(), ExitCode> {
    add_dependency(&path, name, requirement).map_err(print_package_error)?;
    println!(
        "OK: dependance `{name}` = \"{requirement}\" ajoutee dans {}",
        path.display()
    );
    Ok(())
}

fn package_build(path: PathBuf) -> Result<(), ExitCode> {
    let (manifest, _) = load_manifest(&path).map_err(print_package_error)?;
    let resolution = resolve_manifest(&path).map_err(print_package_error)?;
    let lock_path = write_lockfile(&path, &resolution).map_err(print_package_error)?;
    println!(
        "OK: resolution {} {} avec {} dependance(s)",
        resolution.root.name,
        resolution.root.version,
        resolution.dependencies.len()
    );
    println!("lockfile: {}", lock_path.display());
    for dependency in &resolution.dependencies {
        println!(
            "  {} {} {:?} {}",
            dependency.name,
            dependency.version,
            dependency.source,
            dependency.path.display()
        );
    }

    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let source_dir = base_dir.join(&manifest.package.source);
    let files = collect_jkatems_sources(&source_dir).map_err(|error| {
        eprintln!("{error}");
        ExitCode::from(1)
    })?;
    if files.is_empty() {
        println!(
            "warning: aucun fichier .jk trouve dans {}",
            source_dir.display()
        );
        return Ok(());
    }

    for file in files {
        let source = read_validated_source(&file)?;
        match compile_source_to_llvm_ir(&source) {
            Ok(output) => {
                if source.contains("fun main") {
                    let stem = path_stem(&file);
                    let executable_path = PathBuf::from("target")
                        .join("jkatems")
                        .join("package")
                        .join(&manifest.package.name)
                        .join(stem);
                    if let Some(parent) = executable_path.parent() {
                        fs::create_dir_all(parent).map_err(|error| {
                            eprintln!("{}: error: creation impossible: {error}", parent.display());
                            ExitCode::from(1)
                        })?;
                    }
                    build_executable(&file, &output.llvm_ir, Some(executable_path)).map_err(
                        |error| {
                            eprintln!("{}: error: build impossible: {error}", file.display());
                            ExitCode::from(1)
                        },
                    )?;
                    println!("build: {}", file.display());
                } else {
                    println!("check: {}", file.display());
                }
            }
            Err(diagnostics) => {
                print_diagnostics(&file, &diagnostics);
                return Err(ExitCode::from(1));
            }
        }
    }
    Ok(())
}

fn package_publish(path: PathBuf) -> Result<(), ExitCode> {
    let destination = publish_package(&path).map_err(print_package_error)?;
    println!("OK: paquet publie dans {}", destination.display());
    Ok(())
}

fn collect_jkatems_sources(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    collect_jkatems_sources_inner(dir, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect_jkatems_sources_inner(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    if !dir.exists() {
        return Err(format!("{}: source package introuvable", dir.display()));
    }
    for entry in fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))? {
        let entry = entry.map_err(|error| format!("{}: {error}", dir.display()))?;
        let path = entry.path();
        if path.is_dir() {
            let name = entry.file_name();
            if name == ".jkatems" || name == "target" {
                continue;
            }
            collect_jkatems_sources_inner(&path, files)?;
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("jk") {
            files.push(path);
        }
    }
    Ok(())
}

fn print_package_error(error: PackageError) -> ExitCode {
    match error {
        PackageError::Diagnostics(diagnostics) => {
            for diagnostic in diagnostics {
                eprintln!("{}", diagnostic.render(None));
            }
        }
        PackageError::Message(message) => eprintln!("error: {message}"),
    }
    ExitCode::from(1)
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
    match compile_source_to_llvm_ir(source) {
        Ok(output) => {
            print_diagnostics(path, &output.warnings);
            println!(
                "OK: {} est valide et compilable par Jkatems V1 (LLVM)",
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

fn print_package_usage() {
    eprintln!("  usage: jkatems package check [jkatems.toml]");
    eprintln!("         jkatems package add <nom> <version|chemin> [jkatems.toml]");
    eprintln!("         jkatems package build [jkatems.toml]");
    eprintln!("         jkatems package publish [jkatems.toml]");
}

fn print_help() {
    println!(
        r#"Jkatems V1

Usage:
  jkatems check <fichier.jk>
      Verifie lexer, parser, semantique, lowering et generation LLVM.
  jkatems tokens <fichier.jk>
      Affiche les tokens du fichier.
  jkatems ast <fichier.jk>
      Affiche l'AST apres validation.
  jkatems llvm-ir <fichier.jk> [sortie.ll]
      Genere le LLVM IR sans produire d'executable.
  jkatems build <fichier.jk> [sortie]
      Compile un programme .jk en executable natif via LLVM/clang/lld.
  jkatems benchmark <fichier.jk> [runs]
      Compile no-opt puis opt, execute les deux et affiche temps + stats IR.
  jkatems compare [classic|numeric|ai|ai-opt|ai-size|all] [c|rust] [runs] [--opt=none|safe|ai|aggressive] [--size=small|medium|large|xlarge]
      Compare Jkatems no-opt vs Jkatems optimise sur une suite integree.
  jkatems compare <fichier.jk> [c|rust] [runs] [--opt=none|safe|ai|aggressive]
      Compare un programme .jk: no-opt vs opt, ou Jkatems vs reference C/Rust si une cible est donnee.
  jkatems compare --help
      Affiche toutes les options et colonnes de la commande compare.
  jkatems lsp
      Demarre le serveur Language Server Protocol sur stdin/stdout pour VS Code.
  jkatems package check [jkatems.toml]
      Verifie le manifest local du paquet.
  jkatems package add <nom> <version|chemin> [jkatems.toml]
      Ajoute ou met a jour une dependance versionnee ou locale.
  jkatems package build [jkatems.toml]
      Resout les dependances, ecrit jkatems.lock, verifie/compile les sources du package.
  jkatems package publish [jkatems.toml]
      Publie le package dans le registry local .jkatems/registry.
  jkatems <fichier.jk>
      Alias de check.
  jkatems --help
      Affiche cette aide.
  jkatems --version
      Affiche la version V1 du compilateur.

Options compare rapides:
  --opt=none|safe|ai|aggressive    Niveau d'optimisation IR, ai par defaut.
  --size=small|medium|large|xlarge Taille IA pour la suite ai-size."#
    );
}

fn print_compare_help() {
    println!(
        r#"Jkatems compare

Usage:
  jkatems compare <fichier.jk> [runs] [--opt=none|safe|ai|aggressive]
  jkatems compare <fichier.jk> [c|rust] [runs]
  jkatems compare [classic|numeric|ai|ai-opt|ai-size|all] [c|rust] [runs] [--opt=none|safe|ai|aggressive]
  jkatems compare ai-size [runs] --size=small|medium|large|xlarge [--opt=ai]

Modes:
  <fichier.jk>
      Compile le programme deux fois et compare Jkatems no-opt contre Jkatems optimise.
      La colonne size vaut custom.
  <fichier.jk> c|rust
      Compile le programme Jkatems et compare sa sortie avec une reference C/Rust integree quand elle existe.
  classic
      Tri, recherche, boucles, recursion et allocations. Force no-opt pour eviter les faux gains scalaires.
  numeric
      Somme de vecteur, dot product, matmul, relu et softmax.
  ai
      Regression lineaire, perceptron, MLP simple et inference avec poids sauvegardes.
  ai-opt
      Charges IA orientees optimisation: fusion matmul+relu, softmax et poids charges une seule fois.
  ai-size
      Matmul+relu dense genere par taille: small=64x64, medium=256x256, large=512x512, xlarge=1024x1024.
      Cette suite n'est pas incluse dans all.
  all
      Lance classic, numeric, ai et ai-opt. Exclut ai-size.
  suite c|rust
      Compare chaque benchmark de la suite contre la reference C ou Rust correspondante.

Options:
  runs
      Nombre d'executions mesurees. Defaut: 3.
  --opt=none
      Desactive les optimisations IR.
  --opt=safe
      Garde uniquement les optimisations IA qui reduisent les noeuds IR, allocations et temporaires.
  --opt=ai
      Niveau par defaut, optimise seulement les motifs Tensor/IA utiles.
  --opt=aggressive
      Conserve les transformations meme si les garde-fous structurels echouent.
  --size=small|medium|large|xlarge
      Filtre/genere la taille pour ai-size. Reserve aux suites compare, pas au mode fichier.

Colonnes CSV no-opt vs opt:
  benchmark,size,no_opt_ms,opt_ms,gain_time%,no_opt_rss,opt_rss,gain_mem%,allocs_before,allocs_after,total_bytes_before,total_bytes_after,tensor_copies_before,tensor_copies_after,temporary_tensors_before,temporary_tensors_after,ir_nodes_before,ir_nodes_after,fusion_count

Colonnes CSV Jkatems vs C/Rust:
  suite,benchmark,size,language,avg_ms,rss_kb,output_hash,status

Exemples:
  jkatems compare examples/mon_programme.jk
  jkatems compare examples/mon_programme.jk 30 --opt=ai
  jkatems compare numeric c 30
  jkatems compare ai rust 30
  jkatems compare ai-opt 30 --opt=ai
  jkatems compare ai-size 1 --size=medium --opt=ai"#
    );
}

#[derive(Clone, Copy)]
enum OutputMode {
    Check,
    Tokens,
    Ast,
}
