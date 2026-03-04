# List Command

The `hoshi list` command lists all scenario names from spec files.

<!-- hoshi:spec -->

## Scenario: List scenarios from a spec file

- Given PATH includes `./target/debug`
- Given a temp directory `/tmp/hoshi_test_list`
- Given fixture `hoshi/fixtures/multi_scenario_spec.md` is copied to `/tmp/hoshi_test_list/hoshi/multi_scenario_spec.md`
- When we run command `hoshi list` in `/tmp/hoshi_test_list`
- Then exit code is `0`
- Then stdout contains `Alpha test`
- Then stdout contains `Beta test`

## Scenario: List scenarios from a single file

- Given PATH includes `./target/debug`
- Given a temp directory `/tmp/hoshi_test_list_single`
- Given fixture `hoshi/fixtures/passing_spec.md` is copied to `/tmp/hoshi_test_list_single/hoshi/passing_spec.md`
- Given fixture `hoshi/fixtures/multi_scenario_spec.md` is copied to `/tmp/hoshi_test_list_single/hoshi/multi_scenario_spec.md`
- When we run command `hoshi list hoshi/passing_spec.md` in `/tmp/hoshi_test_list_single`
- Then exit code is `0`
- Then stdout contains `Echo works`
- Then stdout does not contain `Alpha test`
