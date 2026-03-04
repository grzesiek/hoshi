# Hoshi — Behavior Driven Development for the AI Era

Hoshi is a BDD framework that uses LLMs to translate natural language behavior
descriptions into structured, executable specs. Once translated and
human-reviewed, specs run deterministically with no LLM needed.

Unlike traditional BDD frameworks (Cucumber, etc.) that require manually
writing Gherkin specs AND step definitions, Hoshi eliminates the spec-writing
step entirely.

## How It Works

1. **Write** behavior descriptions in plain English in a markdown file
2. **Translate** them into executable and human-readable Given/When/Then specs
   using `hoshi translate` - using LLM support.
3. **Review** the generated specs and commit them
4. **Verify** deterministically with `hoshi verify` - no LLM needed at runtime

## Install

`git clone` the project to /tmp/hoshi

```bash
cargo install --path /tmp/hoshi/crates/hoshi-cli
```

For the `hoshi translate` command, you need either `ANTHROPIC_API_KEY`
environment variable set, or `claude` CLI installed.

## Quick Start

```bash
# Initialize hoshi in your project
hoshi init

# Write your specs in a/ markdown files
vim hoshi/my_spec.md

# Translate the spec into human-readable and executable format
hoshi translate

# Run the specs
hoshi verify
```

## Markdown File Format

First write the spec in natural language:

```markdown
# Login Behavior

Users should be able to log in with valid credentials.
hen a user provides a wrong password, they should see an error message.

1. Seed db using existing fixtures.
2. Sign in with valid credentials.
3. User should successfully sign in.
```

Run `hoshi translate` to get this translated spec into human readable format
which can be deterministally executed.

Everything below `<!-- hoshi:spec -->` is added by `hoshi translate`.

````markdown
# Login Behavior

Users should be able to log in with valid credentials.
When a user provides a wrong password, they should see an error message.

1. Seed db using existing fixtures.
2. Sign in with valid credentials.
3. User should successfully sign in.

<!-- hoshi:spec -->

## Scenario: Successful login

- Given environment is loaded from `.env`
- Given database is seeded with `fixtures/users.sql`
- When we send `POST` to `/api/login` with body:
  ```json
  {"username": "test_user", "password": "test_password"}
  ```
- Then response status is `200`
````

## Project Context

You can provide project-specific context to improve LLM translations by creating
`AGENTS.md` in the project root or `hoshi/CONTEXT.md` alongside your specs.
Their content is included in the LLM prompt during `hoshi translate`, so the LLM
knows things like where your binary lives, what fixtures are available, or which
conventions to follow. `hoshi/CONTEXT.md` is never treated as a spec file.

## Commands

| Command | Description |
|---------|-------------|
| `hoshi init` | Create `hoshi/` directory with example.md |
| `hoshi spec` | Print available step patterns and step definitions |
| `hoshi translate [file]` | Translate prompts to specs using LLM |
| `hoshi list [file]` | List all scenario names from spec files |
| `hoshi verify [file]` | Execute specs deterministically |

## License

MIT
