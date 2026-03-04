This project is hoshi itself — a BDD framework that tests itself using its own
`hoshi verify` command.

## Binary under test

The compiled binary is at `./target/debug/hoshi`. To make it available by name
in commands that run inside other directories, add a PATH step at the start of
each scenario:

    - Given PATH includes `./target/debug`

Then use the bare name in `run command … in <dir>` / `try command … in <dir>`:

    - When we run command `hoshi verify` in `/tmp/my_test`

For one-off commands that run in the project root you can also use the path
directly:

    - When we run command `./target/debug/hoshi spec`

## Test isolation

Every scenario that creates files must use its own temp directory so scenarios
never interfere with each other:

    - Given a temp directory `/tmp/hoshi_test_<descriptive_name>`

Use a descriptive suffix (e.g. `/tmp/hoshi_test_verify_pass`,
`/tmp/hoshi_test_list_single`).

## Fixtures

Pre-made spec files live in `hoshi/fixtures/`. Copy the ones you need into the
temp directory's `hoshi/` subdirectory before running the command:

    - Given fixture `hoshi/fixtures/passing_spec.md` is copied to `/tmp/hoshi_test_foo/hoshi/passing_spec.md`

Available fixtures:
- `passing_spec.md` — single passing scenario (echo + assert exit code 0)
- `failing_spec.md` — single failing scenario (runs `false`, asserts exit code 0)
- `multi_scenario_spec.md` — two scenarios named "Alpha test" and "Beta test"
- `no_spec.md` — markdown without a `<!-- hoshi:spec -->` delimiter
- `prompt_only.md` — has the delimiter but no scenarios below it
- `unknown_step_spec.md` — contains an invalid step pattern

## "run" vs "try"

- `we run command` / `we run command … in <dir>` — step fails if the command
  exits non-zero. Use when the command is expected to succeed.
- `we try command` / `we try command … in <dir>` — step always passes
  regardless of exit code (stderr is merged into stdout). Use when testing
  error paths, then assert the exit code and output separately.

## CLI commands and options

| Command | Description |
|---------|-------------|
| `hoshi init` | Create `hoshi/` directory with `example.md` |
| `hoshi spec` | Print built-in spec definition |
| `hoshi translate [file]` | Translate prompts to specs via LLM |
| `hoshi list [file]` | List scenario names |
| `hoshi verify [file]` | Run specs and report results |

Useful flags: `--filter <pattern>` (run matching scenarios only),
`--force` (re-translate already translated files),
`--model <name>` (override LLM model for translate).

Exit codes: 0 = success / all pass, 1 = failure.
