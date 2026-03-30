//! Compilation sandbox for RustForge.
//!
//! The [`Runner`] compiles and executes untrusted learner code inside an
//! isolated temporary directory. Each `Runner` instance gets its own
//! [`TempDir`], so concurrent evaluations never collide, and all artifacts
//! are automatically cleaned up when the `Runner` is dropped.

use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use tempfile::TempDir;

// ---------------------------------------------------------------------------
// RunResult -- structured output from a compile-and-run cycle
// ---------------------------------------------------------------------------

/// The full outcome of a compile-and-run cycle.
///
/// Separates compilation success from execution results so the evaluator can
/// distinguish "did not compile" from "compiled but produced wrong output".
pub struct RunResult {
    /// Whether `rustc` exited successfully.
    pub compiled: bool,
    /// Combined stdout + stderr from `rustc` -- carries error messages and warnings.
    pub compiler_output: String,
    /// Combined stdout + stderr from the executed binary, if compilation succeeded.
    pub run_output: Option<String>,
    /// Process exit code from the binary. `None` when compilation failed.
    /// A code of 124 conventionally signals a timeout.
    pub exit_code: Option<i32>,
}

// ---------------------------------------------------------------------------
// Runner -- manages a temp workspace for compiling and executing user code
// ---------------------------------------------------------------------------

/// Manages a temporary workspace for compiling and executing learner code.
///
/// Wrapping a [`TempDir`] guarantees filesystem isolation: each runner writes
/// `main.rs` and the compiled binary into its own directory, preventing
/// exercises from interfering with each other or the host filesystem.
pub struct Runner {
    work_dir: TempDir,
}

impl Runner {
    /// Create a new runner backed by a fresh temporary directory.
    pub fn new() -> std::io::Result<Self> {
        let work_dir = TempDir::new()?;
        Ok(Self { work_dir })
    }

    /// Compile (and optionally run) user code via a 3-step pipeline:
    ///
    /// 1. **Assemble** -- merge user code with optional test code and write
    ///    the result to a temp `.rs` file.
    /// 2. **Compile** -- invoke `rustc --edition 2021` (adding `--test` when
    ///    test code is present).
    /// 3. **Execute** -- run the resulting binary under a 10-second timeout.
    ///
    /// Each step short-circuits on failure, so you always get the earliest
    /// error in the pipeline.
    pub fn compile_and_run(&self, code: &str, test_code: Option<&str>) -> RunResult {
        // -----------------------------------------------------------------
        // 1. Assemble source and write it to the temp file
        // -----------------------------------------------------------------
        let full_source = match test_code {
            Some(tests) => format!("{}\n\n{}", code, tests),
            None => code.to_string(),
        };

        if let Err(e) = fs::write(self.source_path(), &full_source) {
            return RunResult {
                compiled: false,
                compiler_output: format!("Failed to write source file: {}", e),
                run_output: None,
                exit_code: None,
            };
        }

        // -----------------------------------------------------------------
        // 2. Compile with rustc
        // -----------------------------------------------------------------
        let mut compile_cmd = Command::new("rustc");
        compile_cmd
            .arg("--edition")
            .arg("2021")
            .arg("-o")
            .arg(self.binary_path());

        if test_code.is_some() {
            compile_cmd.arg("--test");
        }

        compile_cmd.arg(self.source_path());

        let compile_output = match compile_cmd.output() {
            Ok(output) => output,
            Err(e) => {
                return RunResult {
                    compiled: false,
                    compiler_output: format!("Failed to invoke rustc: {}", e),
                    run_output: None,
                    exit_code: None,
                };
            }
        };

        let compiler_output = combine_output(
            &compile_output.stdout,
            &compile_output.stderr,
        );

        if !compile_output.status.success() {
            return RunResult {
                compiled: false,
                compiler_output,
                run_output: None,
                exit_code: None,
            };
        }

        // -----------------------------------------------------------------
        // 3. Run the resulting binary (with a 10-second timeout)
        // -----------------------------------------------------------------
        match self.run_binary() {
            Ok((output, code)) => RunResult {
                compiled: true,
                compiler_output,
                run_output: Some(output),
                exit_code: Some(code),
            },
            Err(msg) => RunResult {
                compiled: true,
                compiler_output,
                run_output: Some(msg),
                exit_code: Some(124), // conventional "timeout" exit code
            },
        }
    }

    // ---------------------------------------------------------------------
    // Helpers
    // ---------------------------------------------------------------------

    /// Path to the temporary `.rs` source file inside the work directory.
    fn source_path(&self) -> PathBuf {
        self.work_dir.path().join("main.rs")
    }

    /// Path to the compiled binary, accounting for platform extensions.
    fn binary_path(&self) -> PathBuf {
        if cfg!(windows) {
            self.work_dir.path().join("main.exe")
        } else {
            self.work_dir.path().join("main")
        }
    }

    /// Execute the compiled binary, capturing stdout+stderr.
    ///
    /// Returns `Ok((combined_output, exit_code))` on normal completion, or
    /// `Err(message)` if the process exceeds the 10-second timeout.
    fn run_binary(&self) -> Result<(String, i32), String> {
        let mut child = Command::new(self.binary_path())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to run binary: {}", e))?;

        // -----------------------------------------------------------------
        // Deadlock-prevention design:
        //
        // OS pipe buffers are finite (~64 KB on most systems). If the child
        // writes enough to fill both stdout and stderr, it will block until
        // someone reads from the pipes. Meanwhile, if *we* call child.wait()
        // first, we block until the child exits -- classic deadlock.
        //
        // Solution: drain stdout and stderr on separate threads so the pipes
        // never fill up, then wait for the child on a *third* thread. A
        // bounded channel (mpsc + recv_timeout) ties everything together and
        // gives us the 10-second timeout for free.
        // -----------------------------------------------------------------

        let (tx, rx) = mpsc::channel();

        // Take ownership of the pipe handles so each thread can read
        // independently -- `take()` replaces them with `None` inside `child`.
        let mut child_stdout = child.stdout.take();
        let mut child_stderr = child.stderr.take();

        // Thread 1: drain stdout to a String.
        let stdout_handle = thread::spawn(move || {
            let mut buf = String::new();
            if let Some(ref mut out) = child_stdout {
                let _ = out.read_to_string(&mut buf);
            }
            buf
        });

        // Thread 2: drain stderr to a String.
        let stderr_handle = thread::spawn(move || {
            let mut buf = String::new();
            if let Some(ref mut err) = child_stderr {
                let _ = err.read_to_string(&mut buf);
            }
            buf
        });

        // Thread 3: wait for the child, join the pipe threads, then send the
        // combined result through the channel. This thread owns `child`, so
        // even on timeout the process will eventually be reaped when the
        // thread finishes.
        thread::spawn(move || {
            let status = child.wait();

            let stdout_buf = stdout_handle.join().unwrap_or_default();
            let stderr_buf = stderr_handle.join().unwrap_or_default();

            let exit_code = status
                .ok()
                .and_then(|s| s.code())
                .unwrap_or(1);

            let combined = combine_output(stdout_buf.as_bytes(), stderr_buf.as_bytes());
            // If the receiver has already timed out, send() fails silently
            // -- that is fine, we just discard the result.
            let _ = tx.send((combined, exit_code));
        });

        // Block the calling thread for at most 10 seconds. If the channel
        // delivers a result in time we return it; otherwise we report a timeout.
        match rx.recv_timeout(Duration::from_secs(10)) {
            Ok((output, code)) => Ok((output, code)),
            Err(_) => {
                // The child is still running -- the background thread owns it
                // and will eventually reap it, but we report a timeout.
                Err(
                    "Error: program timed out (exceeded 10 second limit). \
                     Check for infinite loops."
                        .to_string(),
                )
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Utility
// ---------------------------------------------------------------------------

/// Combine stdout and stderr byte slices into one String.
fn combine_output(stdout: &[u8], stderr: &[u8]) -> String {
    let out = String::from_utf8_lossy(stdout);
    let err = String::from_utf8_lossy(stderr);
    let mut combined = String::new();
    if !out.is_empty() {
        combined.push_str(&out);
    }
    if !err.is_empty() {
        if !combined.is_empty() {
            combined.push('\n');
        }
        combined.push_str(&err);
    }
    combined
}
