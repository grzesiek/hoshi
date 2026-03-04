# Translate Command

The `hoshi translate` command uses an LLM to translate plain-English behavior
descriptions into executable hoshi specs.

<!-- hoshi:spec -->

## Scenario: Translate without API key or claude CLI

- When we try command `unset ANTHROPIC_API_KEY && PATH= ./target/debug/hoshi translate`
- Then stdout contains `ANTHROPIC_API_KEY`
- Then stdout contains `claude`

## Scenario: Translate nonexistent file

- Given PATH includes `./target/debug`
- Given a temp directory `/tmp/hoshi_test_translate`
- When we try command `hoshi translate nonexistent.md` in `/tmp/hoshi_test_translate`
- Then exit code is `1`
- Then stdout contains `not found`
