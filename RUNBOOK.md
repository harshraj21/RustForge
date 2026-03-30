# RustForge Runbook

Operational guide for building, running, testing, debugging, extending, and maintaining RustForge.

---

## 1. Setup & Environment

### Required Tools

| Tool | Minimum Version | Purpose |
|---|---|---|
| `rustc` | 1.65+ | Compiling the project and user exercise code |
| `cargo` | 1.65+ | Build system, dependency management, testing |
| `rustfmt` | (bundled) | Code formatting |
| `clippy` | (bundled) | Linting |

### Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup update stable
```

### Clone and Build

```bash
git clone https://github.com/your-username/rustforge.git
cd rustforge
cargo build --release
```

### Verify Installation

```bash
./target/release/rustforge --help
./target/release/rustforge topics
```

### Dependencies

All dependencies are listed in `Cargo.toml`:

| Crate | Purpose |
|---|---|
| `clap` (4.x, derive) | CLI argument parsing |
| `serde` + `serde_json` | Serialization for progress persistence |
| `colored` (2.x) | Terminal color output |
| `dialoguer` (0.11) | Interactive prompts (reset confirmation) |
| `tempfile` (3.x) | Sandboxed temp directories for code compilation |
| `dirs` (5.x) | Cross-platform home directory resolution |
| `chrono` (0.4, serde) | Timestamps and streak date arithmetic |
| `regex` (1.x) | Compiler error code parsing, output matching |

---

## 2. Running the Tool

### Command Reference

```bash
# Learning
rustforge learn                         # Next exercise in curriculum order
rustforge learn --topic ownership       # Specific topic
rustforge learn --difficulty advanced   # Specific difficulty
rustforge learn --exercise own_01_move  # Specific exercise by ID
rustforge learn --list                  # List all learn-mode exercises

# Other modes
rustforge challenge                     # Harder problems (adaptive difficulty)
rustforge debug                         # Fix broken code
rustforge build                         # Mini real-world projects
rustforge review                        # Critique and rewrite code

# Verification loop
rustforge verify                        # Check forge_exercise.rs
rustforge verify --file path/to/code.rs # Check a specific file
rustforge hint                          # Level 1 hint
rustforge hint --level 3                # Strongest hint
rustforge solution                      # Show idiomatic answer

# Progress
rustforge status                        # XP, level, streak, topics
rustforge topics                        # Topic list with progress bars
rustforge reset                         # Reset with confirmation
rustforge reset --force                 # Reset immediately
```

### Standard Workflow

```
1. rustforge learn            → Presents exercise, writes forge_exercise.rs
2. Edit forge_exercise.rs     → User writes solution in their editor
3. rustforge verify           → Compiles, runs tests, shows result
4. (on failure) rustforge hint → Progressive hints
5. (on pass) auto-advances    → Next `rustforge learn` picks next exercise
6. rustforge status           → Check progress anytime
```

### File-Based State

RustForge stores state in two locations:

| Location | Content |
|---|---|
| `./forge_exercise.rs` | Current exercise code template (working directory) |
| `~/.rustforge/progress.json` | XP, completed exercises, topic scores, streak |
| `~/.rustforge/current_exercise` | ID of the currently active exercise |

---

## 3. Debugging

### Common Errors

#### "No active exercise. Start one with `rustforge learn`."

The `~/.rustforge/current_exercise` file is missing or empty. Run any exercise command first.

#### "Cannot read 'forge_exercise.rs'"

The working directory doesn't contain the exercise file. Either:
- Run `rustforge learn` first to generate it
- Use `--file` to point to your solution file

#### "Failed to invoke rustc"

`rustc` is not on your PATH. Install Rust via rustup:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

#### "Error: program timed out (exceeded 10 second limit)"

User code contains an infinite loop. The runner kills processes after 10 seconds.

#### Progress data seems corrupted

Delete and start fresh:
```bash
rm ~/.rustforge/progress.json
rustforge reset --force
```

### Tracing Issues

#### See raw compiler output

When `rustforge verify` fails, the full `rustc` stderr is shown in the "Compiler output" section. For more detail, compile the exercise manually:

```bash
rustc --edition 2021 forge_exercise.rs -o /tmp/test_binary
```

#### Inspect saved progress

```bash
cat ~/.rustforge/progress.json | python3 -m json.tool
```

#### Inspect current exercise state

```bash
cat ~/.rustforge/current_exercise
```

### Logging Strategy

RustForge currently uses stderr for errors (`eprintln!`) and stdout for all user-facing output. There is no structured logging crate (intentionally — this is a CLI tool, not a daemon).

To add tracing for development:

```bash
# Build and run with RUST_BACKTRACE for panics
RUST_BACKTRACE=1 cargo run -- verify
```

---

## 4. Testing & Validation

### Running Tests

```bash
cargo test                     # All tests
cargo test -- --nocapture      # Show stdout during tests
cargo test test_progress       # Run specific test module
cargo test streak              # Run tests matching "streak"
```

### Test Structure

```
src/
├── engine/
│   ├── runner.rs              # Unit tests for compilation sandbox
│   ├── evaluator.rs           # Unit tests for evaluation pipeline
│   └── feedback.rs            # Unit tests for error explanation
├── progress/
│   └── tracker.rs             # Unit tests for XP, streaks, adaptive difficulty
├── content/
│   └── exercise.rs            # Unit tests for data model invariants
tests/
├── test_engine.rs             # Integration: compile + evaluate real code
├── test_progress.rs           # Integration: save/load roundtrips
├── test_content.rs            # Integration: catalog integrity checks
└── test_cli.rs                # Integration: CLI command smoke tests
```

### Test Categories

| Category | Location | What it tests |
|---|---|---|
| **Unit** | `#[cfg(test)] mod tests` in each `.rs` | Individual functions in isolation |
| **Integration** | `tests/*.rs` | Cross-module behavior, real compilation |
| **Edge cases** | Mixed into both | Empty inputs, corrupt data, boundary values |
| **Failure paths** | Mixed into both | Missing files, bad JSON, compilation failures |

### Adding a New Test

1. For unit tests: add to the `#[cfg(test)] mod tests` block in the relevant source file
2. For integration tests: add to the appropriate file in `tests/`
3. Run `cargo test` to verify
4. For tests that invoke `rustc`: mark them with a comment noting they require a working Rust toolchain

### Testing Interactive CLI Flows

RustForge's interactive elements (the `dialoguer` confirmation prompt in `reset`) are hard to test in an automated pipeline. Strategy:

- The `--force` flag bypasses the prompt for testing
- Non-interactive commands (`learn --list`, `status`, `topics`) can be tested by running the binary with `std::process::Command` and checking exit codes / stdout
- For exercise verification, write to a temp file and call `verify --file`

---

## 5. Extending the System

### Adding a New Exercise

1. Open `src/content/catalog.rs`
2. Add an `Exercise` struct to `all_exercises()`
3. Choose appropriate `Topic`, `Difficulty`, `Mode`
4. Write `code_template` with TODO markers
5. Write the idiomatic `solution`
6. Add 2-3 progressive hints
7. Add test cases:
   - Always include `TestType::MustCompile`
   - Add `OutputContains` or `OutputEquals` for runtime checks
   - Use `CustomTest` for exercises with `#[test]` functions
8. Run `cargo test` to validate

### Test Case Types

| Type | When to use |
|---|---|
| `MustCompile` | Every exercise should have this |
| `MustNotCompile` | For exercises where the goal is to make code that correctly fails |
| `OutputContains(s)` | Check stdout contains a substring |
| `OutputEquals(s)` | Check stdout matches exactly (trimmed) |
| `OutputMatches(regex)` | Check stdout matches a regex pattern |
| `CustomTest(code)` | Append `#[test]` functions, compile with `--test` |

### Adding a New Topic

1. Add the variant to `Topic` enum in `src/content/exercise.rs`
2. Add `display_name()` match arm
3. Add `order()` match arm (pick a number that reflects curriculum position)
4. Add the variant to `Topic::all()`
5. Add a parse alias in `src/cli.rs` → `parse_topic()`
6. Create exercises for the new topic in `catalog.rs`

### Adding a New Mode

1. Add the variant to `Mode` enum in `src/content/exercise.rs`
2. Add `display_name()` and `description()` match arms
3. Create a new module in `src/modes/` (e.g., `src/modes/quiz.rs`)
4. Add `pub mod quiz;` to `src/modes/mod.rs`
5. Add a CLI subcommand variant to `Commands` in `src/cli.rs`
6. Add the dispatch arm in `src/main.rs`
7. Add a `mode_badge()` color in `src/ui/display.rs`

### Future Plugin System

The current architecture is designed for extensibility:

- **Exercise catalog** can be extended to load from external TOML/YAML files
- **Evaluation engine** is decoupled from content — any `Exercise` struct works
- **UI layer** is separate from logic — could be swapped for a TUI or web frontend

---

## 6. Maintenance

### Code Quality Checks

```bash
# Format all code
cargo fmt

# Check formatting (CI-friendly, no changes)
cargo fmt -- --check

# Run clippy lints
cargo clippy -- -W clippy::all

# Run clippy with stricter warnings
cargo clippy -- -W clippy::pedantic

# Generate documentation
cargo doc --open

# Check for unused dependencies
cargo +nightly udeps  # requires cargo-udeps
```

### Updating Dependencies

```bash
# Check for outdated dependencies
cargo outdated        # requires cargo-outdated

# Update within semver constraints
cargo update

# Update a specific crate
cargo update -p clap
```

After updating:
1. Run `cargo test` to catch breakage
2. Run `cargo clippy` to catch new warnings
3. Test manually: `cargo run -- learn --list`

### Release Process

1. **Pre-release checks:**
   ```bash
   cargo fmt -- --check
   cargo clippy -- -W clippy::all
   cargo test
   cargo build --release
   ```

2. **Update version** in `Cargo.toml`

3. **Tag the release:**
   ```bash
   git tag -a v0.2.0 -m "Release v0.2.0"
   git push origin v0.2.0
   ```

4. **Publish (optional):**
   ```bash
   cargo publish
   ```

### Performance Notes

- The `Runner` creates a new `TempDir` per evaluation. This is intentional for isolation but means each `verify` command incurs filesystem overhead. For a learning tool, this is acceptable.
- `all_exercises()` rebuilds the full exercise list on every call. If the catalog grows past ~100 exercises, consider lazy static initialization.
- Compilation timeout is hardcoded at 10 seconds in `runner.rs`. Adjust if exercises involve longer compile times.

### Known Limitations

- **No watch mode yet** — users must manually run `rustforge verify`
- **Single-file exercises only** — no multi-file project support
- **No network required** — fully offline, but also no community features
- **Hardcoded catalog** — exercises are compiled into the binary (fast, but requires rebuild to add)
- **No Windows testing** — should work (uses `cfg!(windows)` for binary extension) but not CI-verified
