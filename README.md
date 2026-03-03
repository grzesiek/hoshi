# Hoshi — Behavior Driven Development for the AI Era

Hoshi is a BDD framework that uses LLMs to translate natural language behavior descriptions into structured, executable specs. Once translated and human-reviewed, specs run deterministically with no LLM needed.

Unlike traditional BDD frameworks (Cucumber, etc.) that require manually writing Gherkin specs AND step definitions, Hoshi eliminates the spec-writing step entirely.

## How It Works

1. **Write** behavior descriptions in plain English in a markdown file
2. **Translate** them into executable Given/When/Then specs using `hoshi translate` (LLM-powered, one-time)
3. **Review** the generated specs and commit them
4. **Verify** deterministically with `hoshi verify` — no LLM needed at runtime

## Quick Start

```bash
# Initialize hoshi in your project
hoshi init

# See available step patterns
hoshi spec

# Translate descriptions to executable specs (requires ANTHROPIC_API_KEY)
export ANTHROPIC_API_KEY=your-key-here
hoshi translate

# Run the specs
hoshi verify
```

## Markdown File Format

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

Everything above `<!-- hoshi:spec -->` is your natural language description (the prompt). Everything below is the executable spec.

## Commands

| Command | Description |
|---------|-------------|
| `hoshi init` | Create `hoshi/` directory with example.md |
| `hoshi spec` | Print available step patterns and runs |
| `hoshi translate [file]` | Translate prompts to specs using LLM |
| `hoshi verify [file]` | Execute specs deterministically |

## Built-in Step Patterns

**Given** (preconditions):
- `database is seeded with {file} using credentials in {env_file}`
- `file {path} exists`
- `environment is loaded from {env_file}`

**When** (actions):
- `we send {method} to {url} with body from {body_file}`
- `we test gRPC endpoint using proto from {proto_file}`
- `we run command {command}`

**Then** (assertions):
- `response status is {status}`
- `response body matches {expected_file}`
- `it returns {expected_file}`
- `exit code is {code}`
- `stdout contains {expected}`
- `stderr contains {expected}`

Parameters are wrapped in backticks in the spec (e.g., `` `data/users.sql` ``).

## License

MIT
