# Verify Command

The `hoshi verify` command executes scenarios from spec files and reports
pass/fail results.

<!-- hoshi:spec -->

## Scenario: Verify passing spec

- Given PATH includes `./target/debug`
- Given a temp directory `/tmp/hoshi_test_verify_pass`
- Given fixture `hoshi/fixtures/passing_spec.md` is copied to `/tmp/hoshi_test_verify_pass/hoshi/passing_spec.md`
- When we run command `hoshi verify` in `/tmp/hoshi_test_verify_pass`
- Then exit code is `0`
- Then stdout contains `passed`

## Scenario: Verify failing spec

- Given PATH includes `./target/debug`
- Given a temp directory `/tmp/hoshi_test_verify_fail`
- Given fixture `hoshi/fixtures/failing_spec.md` is copied to `/tmp/hoshi_test_verify_fail/hoshi/failing_spec.md`
- When we try command `hoshi verify` in `/tmp/hoshi_test_verify_fail`
- Then exit code is `1`
- Then stdout contains `FAIL`

## Scenario: Verify single file

- Given PATH includes `./target/debug`
- Given a temp directory `/tmp/hoshi_test_verify_single`
- Given fixture `hoshi/fixtures/passing_spec.md` is copied to `/tmp/hoshi_test_verify_single/hoshi/passing_spec.md`
- Given fixture `hoshi/fixtures/failing_spec.md` is copied to `/tmp/hoshi_test_verify_single/hoshi/failing_spec.md`
- When we run command `hoshi verify hoshi/passing_spec.md` in `/tmp/hoshi_test_verify_single`
- Then exit code is `0`
- Then stdout contains `passed`

## Scenario: Verify with filter

- Given PATH includes `./target/debug`
- Given a temp directory `/tmp/hoshi_test_verify_filter`
- Given fixture `hoshi/fixtures/multi_scenario_spec.md` is copied to `/tmp/hoshi_test_verify_filter/hoshi/multi_scenario_spec.md`
- When we run command `hoshi verify --filter Alpha` in `/tmp/hoshi_test_verify_filter`
- Then stdout contains `Alpha`
- Then stdout does not contain `Beta`

## Scenario: Verify with no hoshi directory

- Given PATH includes `./target/debug`
- Given a temp directory `/tmp/hoshi_test_verify_nodir`
- When we try command `hoshi verify` in `/tmp/hoshi_test_verify_nodir`
- Then exit code is `0`
- Then stdout contains `No .md files found`

## Scenario: Verify rejects unknown step patterns

- Given PATH includes `./target/debug`
- Given a temp directory `/tmp/hoshi_test_verify_unknown`
- Given fixture `hoshi/fixtures/unknown_step_spec.md` is copied to `/tmp/hoshi_test_verify_unknown/hoshi/unknown_step_spec.md`
- When we try command `hoshi verify` in `/tmp/hoshi_test_verify_unknown`
- Then exit code is `1`
- Then stdout contains `No matching step pattern`

## Scenario: Verify file without spec section

- Given PATH includes `./target/debug`
- Given a temp directory `/tmp/hoshi_test_verify_nospec`
- Given fixture `hoshi/fixtures/no_spec.md` is copied to `/tmp/hoshi_test_verify_nospec/hoshi/no_spec.md`
- When we try command `hoshi verify` in `/tmp/hoshi_test_verify_nospec`
- Then stdout contains `no scenarios found`
