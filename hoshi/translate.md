# Translate Command

The `hoshi translate` command uses an LLM to translate plain-English behavior
descriptions into executable hoshi specs.

<!-- hoshi:spec -->

## Scenario: Translate without API key

- When we try command `unset ANTHROPIC_API_KEY && ./target/debug/hoshi translate`
- Then stdout contains `ANTHROPIC_API_KEY`

## Scenario: Translate nonexistent file

- Given a temp directory `/tmp/hoshi_test_translate`
- When we try hoshi `translate nonexistent.md` in `/tmp/hoshi_test_translate`
- Then exit code is `1`
- Then stdout contains `not found`
