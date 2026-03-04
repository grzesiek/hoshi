# Spec Command

The `hoshi spec` command prints all available step patterns and step
definitions that can be used in hoshi spec files.

<!-- hoshi:spec -->

## Scenario: Spec prints step definitions

- When we run command `./target/debug/hoshi spec`
- Then stdout contains `Hoshi Spec Definition`
- Then stdout contains `we run command`
- Then stdout contains `exit code is`

## Scenario: Spec prints step definitions

- When we run command `./target/debug/hoshi spec`
- Then stdout contains `shell_exec`
- Then stdout contains `assert_exit_code`
- Then stdout contains `run_command_in_dir`
