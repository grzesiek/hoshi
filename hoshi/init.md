# Init Command

The `hoshi init` command creates a `hoshi/` directory with an `example.md` file
in the current project directory.

<!-- hoshi:spec -->

## Scenario: Init creates hoshi directory with example file

- Given a temp directory `project`
- When we run command `hoshi init` in `project`
- Then exit code is `0`
- Then directory `project/hoshi` exists
- Then file `project/hoshi/example.md` contains `Scenario`

## Scenario: Init succeeds silently

- Given a temp directory `project`
- When we run command `hoshi init` in `project`
- Then exit code is `0`
- Then stdout contains `hoshi`
