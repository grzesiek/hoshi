# Init Command

The `hoshi init` command creates a `hoshi/` directory with an `example.md` file
in the current project directory.

<!-- hoshi:spec -->

## Scenario: Init creates directory structure

- Given PATH includes `./target/debug`
- Given a temp directory `/tmp/hoshi_test_init`
- When we run command `hoshi init` in `/tmp/hoshi_test_init`
- Then directory `/tmp/hoshi_test_init/hoshi` exists
- Then file `/tmp/hoshi_test_init/hoshi/example.md` contains `hoshi:spec`

## Scenario: Init warns when directory exists

- Given PATH includes `./target/debug`
- Given a temp directory `/tmp/hoshi_test_init2`
- When we run command `hoshi init` in `/tmp/hoshi_test_init2`
- When we try command `hoshi init` in `/tmp/hoshi_test_init2`
- Then stdout contains `already exists`
