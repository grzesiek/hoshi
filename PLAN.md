# Hoshi — Behavior Driven Development for the AI Era

## Original Prompt

> I want to build a new open source project for behavior driven development in AI era. It is going to be written in Rust, and it will work in a way that people will write markdown specs for the intended behavior and will save in in a prompt section of the markdown. Then they will run hoshi translate file.md and hoshi CLI will append a spec to the markdown file which will be directly executable by hoshi verify. The translation from the prompt to the spec will be using LLM, but then once the file is translated, validated by a human and commited, it will run deterministically. Unlike other BDD frameworks users will not have to write specs. hoshi translate will take a hoshi spec (specification) saying which sentences to use and how those sentences translate into "runs". runs are simple tasks supporting preconditions and all sententences within "given", "when" and "then". For example: Given database is seeded with data/preconditions.sql using credentials in .env When we test gRPC endpoint using proto from data/retrieve.proto Then it returns data/data.proto.

---

## Context

Current BDD frameworks (Cucumber, etc.) require users to manually write structured Gherkin specs AND step definitions. Hoshi eliminates the spec-writing step by using LLMs to translate natural language behavior descriptions into structured, executable Given/When/Then scenarios. Once translated and human-reviewed, specs run deterministically with no LLM needed.

The spec definition (sentence patterns and run mappings) is built into the hoshi binary — no config file to maintain in the repo. Users can inspect it with `hoshi spec`.

---

## Project Structure

```
hoshi/                          # project root (the tool itself)
├── Cargo.toml                  # workspace root
├── LICENSE                     # MIT
├── README.md
├── PLAN.md
├── crates/
│   ├── hoshi-core/             # library: parsing, matching, execution
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error.rs        # error types (thiserror)
│   │       ├── types.rs        # Scenario, Step, StepKind, RunResult
│   │       ├── spec.rs         # built-in spec definition (compiled into binary)
│   │       ├── markdown.rs     # markdown parse/inject (prompt/spec sections)
│   │       ├── matcher.rs      # compile patterns → regex, match sentences
│   │       └── runner.rs       # shell subprocess execution
│   ├── hoshi-llm/              # library: LLM integration (only for translate)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── client.rs       # HTTP client (reqwest, Anthropic Messages API)
│   │       ├── prompt.rs       # prompt construction from markdown + spec
│   │       └── parse.rs        # validate LLM response against known patterns
│   └── hoshi-cli/              # binary: the `hoshi` command
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs
│           └── commands/
│               ├── mod.rs
│               ├── init.rs     # create hoshi/ dir with example.md
│               ├── spec.rs     # print built-in spec definition
│               ├── translate.rs
│               └── verify.rs

```

**Why 3 crates**: `hoshi-llm` is only needed for `translate`, not `verify`. Separating it keeps `verify` lightweight and avoids pulling in `reqwest` when not needed.

### User's Project Layout (after `hoshi init`)

```
their-project/
├── hoshi/
│   └── example.md              # example behavior file
├── src/
│   └── ...
```

### Key Dependencies

- `clap` 4 (derive) — CLI argument parsing
- `serde` + `toml` — serialization (for spec printing)
- `regex` — pattern matching
- `tokio` — async runtime (subprocess execution, HTTP)
- `reqwest` (in hoshi-llm only) — Anthropic API calls
- `thiserror` + `anyhow` — error handling
- `colored` — terminal output colors

---

## Markdown File Format

A `.md` file has two sections separated by an HTML comment delimiter:

```markdown
# Login Behavior

Users should be able to log in with valid credentials.
When a user provides a wrong password, they should see an error message.

<!-- hoshi:spec -->

## Scenario: Successful login

- Given database is seeded with `data/users.sql` using credentials in `.env`
- When we send POST to `/api/login` with body from `data/valid_login.json`
- Then response status is `200`
- Then response body matches `data/login_success.json`
```

**Rules:**
- Everything above `<!-- hoshi:spec -->` = prompt section (human-written)
- Everything below = spec section (LLM-generated, human-reviewed, machine-executable)
- Scenarios are `## Scenario: <name>` headings
- Steps are list items: `- Given/When/Then/And <sentence>`
- Parameter values are wrapped in backticks for unambiguous parsing

---

## Built-in Spec Definition

The spec is compiled into the binary (defined in `hoshi-core/src/spec.rs` as Rust structs). No external config file needed. `hoshi spec` prints it in a readable format.

### Structure

Each step definition has:
- **pattern**: sentence template with `{param}` placeholders (e.g., `"database is seeded with {file} using credentials in {env_file}"`)
- **kind**: `given`, `when`, or `then`
- **run**: reference to a named run definition

Each run definition has:
- **name**: identifier referenced by steps
- **command**: shell command to execute
- **args**: command arguments with `{param}` placeholders
- **env_from** (optional): load env vars from a file before execution

### Example `hoshi spec` output

```
Hoshi Spec Definition v0.1.0

Steps:
  [given] database is seeded with {file} using credentials in {env_file}
          → run: psql_seed

  [when]  we test gRPC endpoint using proto from {proto_file}
          → run: grpc_test

  [then]  it returns {expected_file}
          → run: assert_output

Runs:
  psql_seed    : psql -f {file}  (env from {env_file})
  grpc_test    : grpcurl -proto {proto_file} -plaintext localhost:50051 ...
  assert_output: diff {expected_file} /tmp/hoshi_last_output
```

### Rust Representation (spec.rs)

```rust
pub struct HoshiSpec {
    pub name: String,
    pub version: String,
    pub steps: Vec<StepDef>,
    pub runs: Vec<RunDef>,
}

pub struct StepDef {
    pub pattern: String,
    pub kind: StepKind,
    pub run: String,
    pub params: Vec<ParamDef>,
}

pub struct RunDef {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub env_from: Option<String>,
}

/// Returns the built-in spec definition
pub fn builtin_spec() -> HoshiSpec { ... }
```

---

## Core Algorithms

### Pattern Matching (matcher.rs)
1. At startup, compile each step pattern into a regex: `"database is seeded with {file} using credentials in {env_file}"` becomes a regex matching content between backticks at the placeholder positions
2. When verifying, strip the step keyword, match against compiled regexes
3. Extract captured parameter values into a `HashMap<String, String>`

### Run Execution (runner.rs)
1. Look up the `RunDef` by name from the matched step
2. Substitute `{param}` placeholders in command + args with captured values
3. If `env_from` specified, load env file and set vars
4. Spawn subprocess via `tokio::process::Command` with working dir = markdown file's directory
5. Capture stdout/stderr/exit code. Exit 0 = pass, non-zero = fail
6. Default 30s timeout per step

### LLM Translation (hoshi-llm)
1. Read prompt section from markdown + get built-in spec definition
2. Construct system prompt: "You are a BDD spec generator. Only use these step patterns: [list]. Wrap params in backticks. Output markdown scenarios."
3. Call Anthropic Messages API (`api.anthropic.com/v1/messages`) with `x-api-key` header. Configured via `ANTHROPIC_API_KEY` env var. Default model: `claude-sonnet-4-20250514`.
4. Validate each generated step matches a known pattern
5. Append/replace spec section in markdown file

---

## CLI Commands

| Command | Description |
|---------|-------------|
| `hoshi init` | Create `hoshi/` directory with `example.md` in current project |
| `hoshi spec` | Print the built-in spec definition (available sentences + runs) |
| `hoshi translate` | Translate all `.md` files in `hoshi/` directory (LLM-powered) |
| `hoshi translate <file.md>` | Translate a single file |
| `hoshi verify` | Verify all `.md` files in `hoshi/` directory (deterministic) |
| `hoshi verify <file.md>` | Verify a single file |

Options: `--model <name>` (override LLM model for translate), `--filter <pattern>` (run specific scenarios)

---

## Test Output Format

```
hoshi verify

login.md
  Scenario: Successful login
    Given database is seeded with `data/users.sql` using credentials in `.env`  ... OK (0.3s)
    When we send POST to `/api/login` with body from `data/valid_login.json`    ... OK (0.1s)
    Then response status is `200`                                                ... OK (0.0s)

  Scenario: Failed login
    Given database is seeded with `data/users.sql` using credentials in `.env`  ... OK (0.2s)
    When we send POST to `/api/login` with body from `data/bad.json`            ... OK (0.1s)
    Then response status is `401`                                                ... FAIL
      stderr: expected 401, got 200

Results: 1 passed, 1 failed (2 scenarios, 6 steps)
```

Exit code 0 = all pass, 1 = any fail.

---

## Implementation Order

### Phase 0: Project setup
0. `git init`, `.gitignore`, MIT `LICENSE`, update `README.md`

### Phase 1: Core verify pipeline
1. Workspace `Cargo.toml` + crate scaffolding
2. `hoshi-core`: `types.rs`, `error.rs` — foundational types
3. `hoshi-core`: `spec.rs` — built-in spec definition
4. `hoshi-core`: `markdown.rs` — parse/inject prompt and spec sections
5. `hoshi-core`: `matcher.rs` — compile patterns to regex, match steps
6. `hoshi-core`: `runner.rs` — execute shell commands with param substitution
7. `hoshi-cli`: `main.rs` + `commands/verify.rs` — wire up the verify command
8. `hoshi-cli`: `commands/init.rs` — create `hoshi/` dir with example
9. `hoshi-cli`: `commands/spec.rs` — print built-in spec

### Phase 2: LLM translation
10. `hoshi-llm`: `client.rs` — Anthropic Messages API client
11. `hoshi-llm`: `prompt.rs` — prompt construction
12. `hoshi-llm`: `parse.rs` — validate LLM output
13. `hoshi-cli`: `commands/translate.rs` — wire up translate command (single file + directory iteration)

### Phase 3: Polish (post-MVP)
- JSON/JUnit XML output for CI
- `hoshi check` (dry-run validation without execution)
- Built-in runners (HTTP, gRPC, SQL) to reduce shell boilerplate
- `hoshi watch` for file change re-runs

---

## Verification

1. `cargo build` — compiles all crates
2. `cargo test` — unit tests for markdown parsing, pattern matching, param substitution
3. `hoshi init` in a temp dir — creates `hoshi/example.md`
4. `hoshi spec` — prints readable spec definition
5. Manually write a spec section in the example markdown with echo-based runs
6. `hoshi verify` — runs end-to-end
7. Set `ANTHROPIC_API_KEY` and run `hoshi translate` — verify spec section is appended to all `.md` files in `hoshi/`
