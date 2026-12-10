//! `test run` support for riscv32.
//!
//! The host cannot execute riscv32 code, so each `; run:` command links the
//! compiled function with a small startup file and runs it under QEMU. The
//! `RV32_CC` and `RV32_QEMU` environment variables name the (space-separated)
//! commands to use.

use anyhow::{Context as _, bail};
use cranelift_codegen::Context;
use cranelift_codegen::data_value::DataValue;
use cranelift_codegen::ir::{self, types};
use cranelift_codegen::isa::TargetIsa;
use cranelift_reader::{TestFile, parse_run_command};
use std::fmt::Write as _;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{env, fs, process};

const START: &str = include_str!("rv32/start.S");

/// The external commands needed to run riscv32 code.
pub struct Toolchain {
    cc: Vec<String>,
    qemu: Vec<String>,
}

impl Toolchain {
    /// Returns `None` unless both `RV32_CC` and `RV32_QEMU` are set.
    pub fn from_env() -> Option<Self> {
        let words = |name| {
            let value = env::var(name).ok()?;
            let words: Vec<String> = value.split_whitespace().map(String::from).collect();
            (!words.is_empty()).then_some(words)
        };
        Some(Toolchain {
            cc: words("RV32_CC")?,
            qemu: words("RV32_QEMU")?,
        })
    }
}

/// Runs every `; run:` command in `testfile`.
pub fn run(testfile: &TestFile, isa: &dyn TargetIsa, toolchain: &Toolchain) -> anyhow::Result<()> {
    for (func, details) in &testfile.functions {
        for comment in &details.comments {
            let Some(command) = parse_run_command(comment.text, &func.signature)? else {
                continue;
            };
            command
                .run(|_, args| invoke(func, args, isa, toolchain).map_err(|e| format!("{e:?}")))
                .map_err(|s| anyhow::anyhow!("{s}"))?;
        }
    }
    Ok(())
}

fn invoke(
    func: &ir::Function,
    args: &[DataValue],
    isa: &dyn TargetIsa,
    toolchain: &Toolchain,
) -> anyhow::Result<Vec<DataValue>> {
    let returns = &func.signature.returns;
    if returns.len() > 2 || returns.iter().any(|r| r.value_type != types::I32) {
        bail!("only up to two i32 return values are supported on riscv32 yet");
    }

    let asm = assembly(func, args, isa)?;

    // Keep the files next to the current executable, under `target/`: unlike
    // the system temporary directory, it is visible to VMs such as OrbStack's.
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = env::current_exe()?
        .parent()
        .context("current executable has no parent directory")?
        .join(format!("rv32-tests/{}-{id}", process::id()));
    fs::create_dir_all(&dir)?;

    // On failure the directory is left behind for debugging.
    let values = link_and_run(&dir, &asm, toolchain)
        .with_context(|| format!("files are in {}", dir.display()))?;
    fs::remove_dir_all(&dir)?;

    Ok(values
        .into_iter()
        .take(returns.len())
        .map(DataValue::I32)
        .collect())
}

/// Appends to the startup code `f`, the compiled `func`, and `set_args`, which
/// loads `args` into `a0`-`a7`.
fn assembly(
    func: &ir::Function,
    args: &[DataValue],
    isa: &dyn TargetIsa,
) -> anyhow::Result<String> {
    let mut context = Context::for_function(func.clone());
    let code = context
        .compile(isa, &mut Default::default())
        .map_err(|e| anyhow::anyhow!("{:?}", e.inner))?;
    if !code.buffer.relocs().is_empty() {
        bail!("relocations are not supported on riscv32 yet");
    }

    let mut asm = format!("{START}\n    .balign 4\nf:\n");
    for byte in code.code_buffer() {
        writeln!(asm, "    .byte {byte:#04x}")?;
    }

    if args.len() > 8 {
        bail!("only up to eight arguments are supported on riscv32 yet");
    }
    asm.push_str("    .balign 4\nset_args:\n");
    for (i, arg) in args.iter().enumerate() {
        let DataValue::I32(value) = arg else {
            bail!("only i32 arguments are supported on riscv32 yet");
        };
        writeln!(asm, "    li a{i}, {value}")?;
    }
    asm.push_str("    ret\n");
    Ok(asm)
}

/// Returns the values of `a0` and `a1` after calling `f`.
fn link_and_run(dir: &Path, asm: &str, toolchain: &Toolchain) -> anyhow::Result<[i32; 2]> {
    let source = dir.join("t.S");
    let exe = dir.join("t");
    fs::write(&source, asm)?;

    execute(
        command(&toolchain.cc)
            .args(["-march=rv32im", "-mabi=ilp32", "-nostdlib", "-static"])
            .arg(&source)
            .arg("-o")
            .arg(&exe),
    )?;
    let output = execute(command(&toolchain.qemu).arg(&exe))?;

    let bytes: [u8; 8] = output
        .stdout
        .as_slice()
        .try_into()
        .with_context(|| format!("expected 8 bytes of output, got {:?}", output.stdout))?;
    let (a0, a1) = bytes.split_at(4);
    Ok([
        i32::from_le_bytes(a0.try_into()?),
        i32::from_le_bytes(a1.try_into()?),
    ])
}

fn command(words: &[String]) -> Command {
    let mut command = Command::new(&words[0]);
    command.args(&words[1..]);
    command
}

fn execute(command: &mut Command) -> anyhow::Result<Output> {
    let output = command
        .output()
        .with_context(|| format!("failed to spawn {command:?}"))?;
    if !output.status.success() {
        bail!(
            "{command:?} failed with {}\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(output)
}
