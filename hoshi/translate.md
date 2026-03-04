# Translate Command

The `hoshi translate` command uses an LLM to translate plain-English behavior
descriptions into executable hoshi specs.

<!-- hoshi:spec -->

## Scenario: Translate without API key or claude CLI

- When we try command `unset ANTHROPIC_API_KEY && PATH= ./target/debug/hoshi translate hoshi/fixtures/no_spec.md`
- Then stdout contains `ANTHROPIC_API_KEY`
- Then stdout contains `claude`

## Scenario: Skip already translated file

- Given PATH includes `./target/debug`
- Given a temp directory `/tmp/hoshi_test_translate_skip`
- Given fixture `hoshi/fixtures/passing_spec.md` is copied to `/tmp/hoshi_test_translate_skip/hoshi/spec.md`
- When we run command `hoshi translate` in `/tmp/hoshi_test_translate_skip`
- Then exit code is `0`
- Then stdout contains `already translated`

## Scenario: Translate nonexistent file

- Given PATH includes `./target/debug`
- Given a temp directory `/tmp/hoshi_test_translate`
- When we try command `hoshi translate nonexistent.md` in `/tmp/hoshi_test_translate`
- Then exit code is `1`
- Then stdout contains `not found`
