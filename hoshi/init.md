# Init Command

The `hoshi init` command creates a `hoshi/` directory with an `example.md` file
in the current project directory.

<!-- hoshi:spec -->

## Scenario: Init creates hoshi directory with example file

- Given a temp directory `/tmp/hoshi_test_init`
- When we run command `hoshi init` in `/tmp/hoshi_test_init`
- Then exit code is `0`
- Then directory `/tmp/hoshi_test_init/hoshi` exists
- Then file `/tmp/hoshi_test_init/hoshi/example.md` contains `Scenario`

## Scenario: Init succeeds silently

- Given a temp directory `/tmp/hoshi_test_init_silent`
- When we run command `hoshi init` in `/tmp/hoshi_test_init_silent`
- Then exit code is `0`
- Then stdout contains `hoshi`
