# Hoshi Design Document

## Overview

Hoshi is a BDD framework where users write natural language behavior descriptions in markdown, translate them to executable Given/When/Then specs via LLM, then run those specs deterministically. The spec definition (step patterns and step definition mappings) is compiled into the binary — no config file to maintain.

## Project Structure

```
hoshi/
├── Cargo.toml                  # workspace root
├── crates/
│   ├── hoshi-core/             # library: parsing, matching, execution
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error.rs        # error types (thiserror)
│   │       ├── types.rs        # Scenario, Step, StepKind, StepResult
│   │       ├── spec.rs         # built-in spec definition (compiled into binary)
│   │       ├── markdown.rs     # markdown parse/inject (prompt/spec sections)
│   │       ├── matcher.rs      # compile patterns → regex, match sentences
│   │       └── runner.rs       # shell subprocess execution
│   ├── hoshi-llm/              # library: LLM integration (translate only)
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── client.rs       # LLM backends (Anthropic HTTP API + claude CLI fallback)
│   │       ├── prompt.rs       # prompt construction from markdown + spec
│   │       └── parse.rs        # validate LLM response against known patterns
│   └── hoshi-cli/              # binary: the `hoshi` command
│       └── src/
│           ├── main.rs
│           └── commands/
│               ├── mod.rs
│               ├── init.rs     # create hoshi/ dir with example.md
│               ├── list.rs     # list scenario names
│               ├── spec.rs     # print built-in spec definition
│               ├── translate.rs
│               └── verify.rs
└── hoshi/                      # self-test specs (hoshi tests itself)
    ├── init.md
    ├── list.md
    ├── spec.md
    ├── verify.md
    ├── translate.md
    └── fixtures/               # fixture files used by self-tests
        ├── passing_spec.md
        ├── failing_spec.md
        ├── multi_scenario_spec.md
        ├── no_spec.md
        └── prompt_only.md
```

**Why 3 crates**: `hoshi-llm` is only needed for `translate`, not `verify`. Separating it keeps `verify` lightweight and avoids pulling in `reqwest` when not needed.

## Markdown File Format

A `.md` file has two sections separated by an HTML comment delimiter:

```markdown
# Login Behavior

Users should be able to log in with valid credentials.

<!-- hoshi:spec -->

## Scenario: Successful login

- Given environment is loaded from `.env`
- Given database is seeded with `data/users.sql`
- When we send POST to `/api/login` with body from `data/valid_login.json`
- Then response status is `200`
```

- Everything above `<!-- hoshi:spec -->` = prompt section (human-written)
- Everything below = spec section (LLM-generated, human-reviewed, machine-executable)
- Scenarios are `## Scenario: <name>` headings
- Steps are list items: `- Given/When/Then <sentence>`
- Parameter values are wrapped in backticks
- Steps can have inline bodies using fenced code blocks (see below)

### Inline Body Syntax

Any step can carry a multi-line body using a markdown fenced code block immediately after the step line. The body is stored on `Step.body: Option<String>` and is available to runners.

```markdown
- When we send `POST` to `/api/login` with body:
  ```json
  {"username": "test", "password": "pass"}
  ```
- Then response status is `200`
```

The fenced code block's language hint (e.g. `json`) is optional and ignored by the parser — the content between the fences becomes `step.body`. The `http_request` runner checks `step.body` first and falls back to the `body_file` parameter.

## Built-in Spec Definition

Defined in `hoshi-core/src/spec.rs` as Rust structs. No external config.

### Data Structures

```rust
pub struct HoshiSpec {
    pub name: String,
    pub version: String,
    pub steps: Vec<StepDef>,
    pub runs: Vec<RunDef>,
}

pub struct StepDef {
    pub pattern: String,       // e.g. "exit code is {code}"
    pub kind: StepKind,        // Given | When | Then
    pub run: String,           // name of the RunDef to execute
    pub params: Vec<ParamDef>,
}

pub struct RunDef {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub env_from: Option<String>,
    pub allow_failure: bool,   // when true, non-zero exit doesn't fail the step
}
```

### Step Patterns (21)

| Kind  | Pattern | Run |
|-------|---------|-----|
| Given | `database is seeded with {file}` | `psql_seed` |
| Given | `file {path} exists` | `assert_file_exists` |
| Given | `environment is loaded from {env_file}` | `load_env` |
| Given | `a temp directory {dir}` | `create_temp_dir` |
| Given | `fixture {src} is copied to {dst}` | `copy_fixture` |
| When  | `we test gRPC endpoint using proto from {proto_file}` | `grpc_test` |
| When  | `we send {method} to {url} with body from {body_file}` | `http_request` |
| When  | `we send {method} to {url} with body:` | `http_request` (uses inline body) |
| When  | `we run command {command}` | `shell_exec` |
| When  | `we run hoshi {args} in {dir}` | `run_hoshi_in_dir` |
| When  | `we try hoshi {args} in {dir}` | `run_hoshi_in_dir_may_fail` |
| When  | `we try command {command}` | `shell_exec_allow_fail` |
| Then  | `response status is {status}` | `assert_status` |
| Then  | `response body matches {expected_file}` | `assert_body` |
| Then  | `it returns {expected_file}` | `assert_output` |
| Then  | `exit code is {code}` | `assert_exit_code` |
| Then  | `stdout contains {expected}` | `assert_stdout_contains` |
| Then  | `stderr contains {expected}` | `assert_stderr_contains` |
| Then  | `directory {path} exists` | `assert_dir_exists` |
| Then  | `file {path} contains {expected}` | `assert_file_contains` |
| Then  | `stdout does not contain {expected}` | `assert_stdout_not_contains` |

### Step Definitions (20)

Steps fall into three categories:

**Subprocess steps** — spawn a child process, capture stdout/stderr/exit_code into `StepContext`:

| Name | Command | allow_failure |
|------|---------|---------------|
| `psql_seed` | `psql -f {file}` (uses `context.env_vars` from prior `load_env`) | false |
| `grpc_test` | `grpcurl -proto {proto_file} -plaintext localhost:50051 list` | false |
| `shell_exec` | `sh -c {command}` | false |
| `run_command_in_dir` | `cd "{dir}" && {command}` — runner prepends `context.extra_paths` to PATH | false |
| `run_command_in_dir_may_fail` | same + `2>&1` | **true** |
| `shell_exec_allow_fail` | `sh -c {command} 2>&1` | **true** |

**Built-in steps** — evaluated natively in Rust, no subprocess:

| Name | Rust logic |
|------|-----------|
| `extend_path` | `canonicalize(working_dir.join(path))`, push to `context.extra_paths` |
| `load_env` | load env file into `context.env_vars`, merged into subsequent subprocess envs |
| `create_temp_dir` | `remove_dir_all(dir)` + `create_dir_all(dir)` |
| `copy_fixture` | `create_dir_all(dst.parent())` + `fs::copy(src, dst)` |
| `http_request` | `reqwest` request, captures status/body into `context.last_http_status`/`last_http_body` |

**Assertion steps** — evaluated in-memory against `StepContext`:

| Name | Rust logic |
|------|-----------|
| `assert_exit_code` | `context.last_exit_code == {code}` |
| `assert_stdout_contains` | `context.last_stdout.contains({expected})` |
| `assert_stdout_not_contains` | `!context.last_stdout.contains({expected})` |
| `assert_stderr_contains` | `context.last_stderr.contains({expected})` |
| `assert_status` | `context.last_http_status == {status}` |
| `assert_output` | `context.last_stdout == read({expected_file})` |
| `assert_body` | `context.last_http_body == read({expected_file})` |
| `assert_file_exists` | `working_dir.join({path}).is_file()` |
| `assert_dir_exists` | `working_dir.join({path}).is_dir()` |
| `assert_file_contains` | `read(working_dir.join({path})).contains({expected})` |

## Core Algorithms

### Pattern Matching (matcher.rs)

1. At startup, compile each step pattern into a regex: `{param}` placeholders become capture groups matching backtick-delimited values
2. When verifying, strip the step keyword, match against compiled regexes
3. Extract captured parameter values into a `HashMap<String, String>`

### Step Execution (runner.rs)

Each scenario gets a `StepContext` that carries state between steps:

```rust
pub struct StepContext {
    pub last_stdout: String,
    pub last_stderr: String,
    pub last_exit_code: i32,
    pub last_http_status: Option<String>,
    pub last_http_body: Option<String>,
    pub extra_paths: Vec<String>,
    pub env_vars: HashMap<String, String>,  // accumulated from load_env steps
}
```

Execution flow:

1. Look up `RunDef` by name from the matched step
2. If assertion (`assert_*`) → evaluate in-memory against `StepContext`, no subprocess
3. If built-in (`extend_path`, `load_env`, `create_temp_dir`, `copy_fixture`, `http_request`) → execute natively in Rust, no subprocess
4. Otherwise → substitute `{param}` placeholders, spawn subprocess:
   a. If `env_from` specified, load env file and set vars
   b. Merge `context.env_vars` (from `load_env` steps) into subprocess env
   c. For `run_command_in_dir*`, prepend `context.extra_paths` to subprocess PATH
   d. Spawn via `tokio::process::Command` with working dir = project root
   e. Capture stdout/stderr/exit_code into `StepContext`
5. Exit 0 = pass, non-zero = fail (unless `allow_failure` is true)
6. Default 30s timeout per step

### LLM Translation (hoshi-llm)

1. Read prompt section from markdown + get built-in spec definition
2. Load project context from `AGENTS.md` (project root) and `hoshi/CONTEXT.md` if they exist
3. Construct system prompt listing available step patterns, with project context injected as a `PROJECT CONTEXT` section when available
4. Resolve LLM backend: if `ANTHROPIC_API_KEY` is set, use Anthropic Messages API (default model: `claude-sonnet-4-20250514`); otherwise if `claude` CLI is on PATH, shell out to it; otherwise error
5. Validate each generated step matches a known pattern
6. Append/replace spec section in markdown file

### Project Context Files

Two optional files provide project-specific context to the LLM during translation:

- **`AGENTS.md`** (project root) — General project context for AI agents (binary locations, conventions, architecture notes). Follows the common `AGENTS.md` convention.
- **`hoshi/CONTEXT.md`** — Hoshi-specific context that lives alongside the spec files. Useful for testing conventions, fixture paths, environment details.

Both files are read at translation time and their content is included in the LLM system prompt as a `PROJECT CONTEXT` section, between the rules and the available step patterns. This lets users write natural descriptions like "running hoshi without a subcommand prints help" and have the LLM know to use `./target/debug/hoshi` as the binary path.

`hoshi/CONTEXT.md` is excluded from file collection by `verify`, `list`, and `translate` commands — it is never treated as a spec file.

## Key Design Decision: `allow_failure`

To test error paths (e.g., `hoshi verify` on a failing spec should exit 1), we need steps where non-zero exit codes don't fail the step itself.

`RunDef.allow_failure: bool` controls this. When true:
- The runner still captures the real exit code into `context.last_exit_code`
- The step returns `StepResult::Passed` regardless of exit code
- Subsequent `Then exit code is {code}` assertions can check the actual exit code

The runner logic is a single condition:

```rust
if output.status.success() || run_def.allow_failure {
    Ok(StepResult::Passed { duration_ms })
}
```

The "may fail" runs also redirect stderr to stdout (`2>&1`) so that error messages (written to stderr by hoshi) appear in `context.last_stdout` and can be checked with `stdout contains` assertions.

Naming convention: `we run` = must succeed, `we try` = may fail.

## Self-Testing

Hoshi tests itself using its own `hoshi verify` against specs in `hoshi/`. Test isolation is achieved via temp directories and fixture copying:

| File | Scenarios | What it tests |
|------|-----------|---------------|
| `hoshi/init.md` | 2 | Directory creation, duplicate warning |
| `hoshi/spec.md` | 2 | Step pattern/step definition listing in output |
| `hoshi/list.md` | 2 | List all scenarios, list single file |
| `hoshi/verify.md` | 7 | Pass/fail/single-file/filter/no-dir/no-spec/unknown-step |
| `hoshi/translate.md` | 3 | Missing API key/CLI, skip already translated, nonexistent file |

**Total: 16 scenarios, 87 steps**

Fixture files in `hoshi/fixtures/` provide controlled inputs (a passing spec, a failing spec, a multi-scenario spec, etc.) that are copied into temp directories before each test.

## CLI Commands

| Command | Description |
|---------|-------------|
| `hoshi init` | Create `hoshi/` directory with `example.md` |
| `hoshi spec` | Print built-in spec definition (step patterns + step definitions) |
| `hoshi translate [file]` | Translate prompts to specs using LLM |
| `hoshi list [file]` | List all scenario names from spec files |
| `hoshi verify [file]` | Execute specs deterministically |

Options: `--model <name>` (override LLM model for translate), `--force` (re-translate even if spec exists), `--filter <pattern>` (run specific scenarios by name)

Exit code: 0 = all pass, 1 = any failure.

## Dependencies

- `clap` 4 (derive) — CLI argument parsing
- `serde` + `serde_json` — serialization
- `regex` — pattern matching
- `tokio` — async runtime (subprocess execution, HTTP)
- `reqwest` (in hoshi-llm only) — Anthropic API calls
- `thiserror` + `anyhow` — error handling
- `colored` — terminal output
