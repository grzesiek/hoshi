# Hoshi help

When we run hoshi without a subcommand, it prints help message showing
available commands.

<!-- hoshi:spec -->

## Scenario: Running hoshi without a subcommand prints help

- When we try command `./target/debug/hoshi`
- Then stdout contains `init`
- And stdout contains `spec`
- And stdout contains `translate`
- And stdout contains `list`
- And stdout contains `verify`
