# RustForge

**Learn Rust by building.** An interactive CLI tool that teaches Rust through hands-on exercises, debugging challenges, code reviews, and real mini-projects — not lectures.

Built for experienced programmers who are new to Rust and want to reach proficiency fast.

---

## Why RustForge?

Most Rust learning resources are passive: read a chapter, watch a video, copy-paste an example. RustForge flips that. Every concept is taught through **guided friction** — you write code, hit compiler errors, fix them, and build intuition for how Rust actually works.

- **No long explanations.** Concepts are introduced through code, not paragraphs.
- **Immediate feedback.** Your code is compiled and tested in seconds with plain-English error explanations.
- **Real-world focus.** Exercises progress from ownership basics to building a grep clone.
- **Adaptive difficulty.** The tool tracks your performance and adjusts what it serves you.

---

## Features

| Feature | Description |
|---|---|
| **5 Learning Modes** | `learn`, `challenge`, `debug`, `build`, `review` |
| **22+ Exercises** | Covering ownership, borrowing, lifetimes, traits, generics, async, macros, and more |
| **Compiler Feedback Engine** | Translates `rustc` error codes into plain-English explanations with fix suggestions |
| **Progress Tracking** | XP, levels, streaks, topic completion, weak area detection |
| **Adaptive Difficulty** | Automatically adjusts based on your score and attempt history |
| **Hint System** | 3-level progressive hints (nudge → stronger → near-answer) |
| **Solution Comparison** | See how your code compares to the idiomatic Rust solution |
| **Syntax Highlighting** | Lightweight terminal syntax coloring for code display |

---

## Quick Start

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) 1.65+ (edition 2021)
- `rustc` available on your `PATH` (used to compile exercise solutions)

### Install

```bash
git clone https://github.com/your-username/rustforge.git
cd rustforge
cargo build --release
```

Optionally add to your PATH:

```bash
cp target/release/rustforge ~/.local/bin/
```

### First Exercise

```bash
# Start your first lesson
rustforge learn

# Edit the exercise file in your editor
vim forge_exercise.rs    # or code, nano, whatever you prefer

# Check your solution
rustforge verify

# Stuck? Get a hint
rustforge hint
rustforge hint --level 2

# See the idiomatic solution
rustforge solution
```

---

## Usage

### Commands

```
rustforge learn                       Start the next guided exercise
rustforge learn --topic ownership     Focus on a specific topic
rustforge learn --difficulty advanced  Target a difficulty level
rustforge learn --list                List all available learn exercises
rustforge learn --exercise own_01     Jump to a specific exercise by ID

rustforge challenge                   Take on a harder problem (auto-scales difficulty)
rustforge challenge --topic traits    Challenge on a specific topic

rustforge debug                       Fix broken code (learn from compiler errors)
rustforge debug --topic borrowing     Debug exercises on a specific topic

rustforge build                       Start a real mini-project
rustforge build --list                List available projects

rustforge review                      Critique non-idiomatic code and rewrite it

rustforge verify                      Check your current solution
rustforge verify --file my_code.rs    Check a specific file

rustforge hint                        Get a gentle nudge (level 1)
rustforge hint --level 3              Get a near-answer hint

rustforge solution                    Show the idiomatic solution

rustforge status                      View XP, level, streak, and topic progress
rustforge topics                      List all topics with completion bars

rustforge reset                       Start fresh (with confirmation)
rustforge reset --force               Reset without confirmation
```

### Typical Workflow

```
1.  rustforge learn --topic ownership   # Pick a topic
2.  (edit forge_exercise.rs)            # Write your solution
3.  rustforge verify                    # Check it
4.  (if stuck) rustforge hint           # Get help
5.  (if passed) rustforge learn         # Next exercise auto-advances
6.  rustforge status                    # Check your progress
```

### Learning Modes

| Mode | Purpose | Best For |
|---|---|---|
| **learn** | Guided, step-by-step exercises with context | Learning new concepts |
| **challenge** | Harder problems, minimal hand-holding | Testing understanding |
| **debug** | Broken code you must fix | Building compiler-error intuition |
| **build** | Real mini-projects (grep clone, etc.) | Applying skills end-to-end |
| **review** | Non-idiomatic code to critique and rewrite | Developing Rust taste |

---

## Topic Coverage

### Foundations
- Ownership and moves
- Borrowing and references (shared + mutable)
- Lifetime annotations
- Structs and methods
- Enums with data
- Pattern matching
- Error handling (Result, Option, `?` operator)

### Intermediate
- Traits and trait implementation
- Generics with trait bounds
- Iterator chains and functional patterns
- Closures and capture semantics
- Smart pointers (Box, Rc, Arc, RefCell)
- Unit testing

### Advanced
- Concurrency (threads, Arc, Mutex)
- Declarative macros
- Async programming (planned)
- Unsafe Rust (planned)
- FFI basics (planned)

---

## Project Structure

```
rustforge/
├── Cargo.toml
├── README.md
├── RUNBOOK.md
├── src/
│   ├── main.rs                  # Entry point and CLI dispatch
│   ├── cli.rs                   # clap-based CLI definition (11 subcommands)
│   ├── content/
│   │   ├── mod.rs
│   │   ├── exercise.rs          # Core data models (Exercise, Topic, Difficulty, Mode, TestCase)
│   │   └── catalog.rs           # Exercise registry (22+ exercises)
│   ├── engine/
│   │   ├── mod.rs
│   │   ├── runner.rs            # Sandboxed code compilation and execution
│   │   ├── evaluator.rs         # Solution evaluation against test cases
│   │   └── feedback.rs          # Compiler error → plain-English translation
│   ├── progress/
│   │   ├── mod.rs
│   │   └── tracker.rs           # XP, levels, streaks, adaptive difficulty
│   ├── ui/
│   │   ├── mod.rs
│   │   └── display.rs           # Terminal rendering with colored output
│   └── modes/
│       ├── mod.rs
│       ├── learn.rs             # Learn mode + verify/hint/solution commands
│       ├── challenge.rs         # Challenge mode with auto-scaling
│       ├── debug_mode.rs        # Debug mode
│       ├── build.rs             # Build mode (mini-projects)
│       └── review.rs            # Review mode (code critique)
└── tests/
    ├── test_engine.rs           # Engine unit + integration tests
    ├── test_progress.rs         # Progress tracker tests
    ├── test_content.rs          # Content/catalog tests
    └── test_cli.rs              # CLI integration tests
```

### Architecture

```
┌─────────────────────────────────────────────────┐
│                    CLI (clap)                    │
│  learn | challenge | debug | build | review     │
├─────────────────┬───────────────────────────────┤
│   Modes Layer   │     Content Layer             │
│  (orchestration)│  (exercises + catalog)        │
├─────────────────┼───────────────────────────────┤
│   Engine Layer  │     Progress Layer            │
│  runner         │  tracker                      │
│  evaluator      │  (XP, streaks, adaptive)      │
│  feedback       │                               │
├─────────────────┴───────────────────────────────┤
│                 UI Layer                         │
│  colored terminal output, syntax highlighting   │
└─────────────────────────────────────────────────┘
```

---

## Contributing

### Adding a New Exercise

1. Open `src/content/catalog.rs`
2. Add a new `Exercise` struct entry to `all_exercises()`:

```rust
exercises.push(Exercise {
    id: "your_topic_01_name".into(),
    title: "Your Exercise Title".into(),
    topic: Topic::YourTopic,
    difficulty: Difficulty::Intermediate,
    mode: Mode::Learn,  // or Challenge, Debug, Build, Review
    description: "What the user should do.".into(),
    why: "Why this concept matters in real Rust.".into(),
    code_template: r#"// Code with TODO markers
fn main() {
    // TODO: Fix this
}
"#.into(),
    solution: r#"fn main() {
    // Correct solution
}
"#.into(),
    hints: vec![
        "Gentle nudge".into(),
        "Stronger hint".into(),
        "Near-answer".into(),
    ],
    tests: vec![
        TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
        TestCase { name: "output".into(), test_type: TestType::OutputContains("expected".into()) },
    ],
    tags: vec!["topic".into()],
    xp_reward: 30,
});
```

3. Run `cargo test` to verify the catalog integrity.

### Code Quality

```bash
cargo fmt          # Format code
cargo clippy       # Lint
cargo test         # Run all tests
cargo doc --open   # Generate and view documentation
```

### Pull Request Guidelines

- One exercise per PR (unless they form a coherent sequence)
- Every exercise must have at least one `MustCompile` test and one output test
- Include hints (at least 2 levels)
- Write a `why` field that explains real-world relevance, not just syntax

---

## Roadmap

- [ ] **Watch mode** — auto-verify on file save (`rustforge watch`)
- [ ] **TOML exercise loader** — load exercises from external `.toml` files (plugin system)
- [ ] **Async/Tokio exercises** — async programming module
- [ ] **Unsafe Rust exercises** — when and why to use unsafe
- [ ] **FFI exercises** — calling C from Rust
- [ ] **Performance profiling exercises** — benchmarking and optimization
- [ ] **Multi-file projects** — exercises that span multiple source files
- [ ] **Web dashboard** — optional browser-based progress viewer
- [ ] **Community exercise packs** — shareable exercise collections

---

## License

MIT

---

Built with Rust, for Rust learners who'd rather write code than read about it.
