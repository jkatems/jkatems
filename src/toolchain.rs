use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildArtifacts {
    pub llvm_ir_path: PathBuf,
    pub bitcode_path: PathBuf,
    pub executable_path: PathBuf,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolchainError {
    message: String,
}

impl ToolchainError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ToolchainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

pub fn build_executable(
    source_path: &Path,
    llvm_ir: &str,
    output_path: Option<PathBuf>,
) -> Result<BuildArtifacts, ToolchainError> {
    let build_dir = PathBuf::from("target").join("jkatems");
    fs::create_dir_all(&build_dir).map_err(|error| {
        ToolchainError::new(format!(
            "{}: creation du dossier impossible: {error}",
            build_dir.display()
        ))
    })?;

    let stem = source_path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or("program");

    let llvm_ir_path = build_dir.join(format!("{stem}.ll"));
    let bitcode_path = build_dir.join(format!("{stem}.bc"));
    let executable_path = output_path.unwrap_or_else(|| build_dir.join(stem));
    let runtime_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("runtime")
        .join("jkatems_runtime.c");

    fs::write(&llvm_ir_path, llvm_ir).map_err(|error| {
        ToolchainError::new(format!(
            "{}: ecriture LLVM IR impossible: {error}",
            llvm_ir_path.display()
        ))
    })?;

    run_tool(
        "llvm-as",
        &[
            llvm_ir_path.as_os_str().to_os_string(),
            OsString::from("-o"),
            bitcode_path.as_os_str().to_os_string(),
        ],
    )?;

    run_tool(
        "clang",
        &[
            OsString::from("-Wno-override-module"),
            OsString::from("-fuse-ld=lld"),
            llvm_ir_path.as_os_str().to_os_string(),
            runtime_path.as_os_str().to_os_string(),
            OsString::from("-o"),
            executable_path.as_os_str().to_os_string(),
            OsString::from("-lm"),
        ],
    )?;

    Ok(BuildArtifacts {
        llvm_ir_path,
        bitcode_path,
        executable_path,
    })
}

fn run_tool(program: &str, args: &[OsString]) -> Result<(), ToolchainError> {
    let output = Command::new(program).args(args).output().map_err(|error| {
        ToolchainError::new(format!(
            "execution de `{}` impossible: {error}",
            render_command(program, args)
        ))
    })?;

    if output.status.success() {
        return Ok(());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let mut message = format!(
        "`{}` a echoue avec le statut {}",
        render_command(program, args),
        output.status
    );

    if !stdout.trim().is_empty() {
        message.push_str("\nstdout:\n");
        message.push_str(stdout.trim());
    }
    if !stderr.trim().is_empty() {
        message.push_str("\nstderr:\n");
        message.push_str(stderr.trim());
    }

    Err(ToolchainError::new(message))
}

fn render_command(program: &str, args: &[OsString]) -> String {
    let mut parts = Vec::with_capacity(args.len() + 1);
    parts.push(program.to_string());
    parts.extend(args.iter().map(|arg| arg.to_string_lossy().into_owned()));
    parts.join(" ")
}
