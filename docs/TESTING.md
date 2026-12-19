# Testing

This repo is qualified by a Rust contract model plus an Atto fixture, per
the mandatory language policy in README.md: Rust and Atto are the only
implementation and testing languages, negative cases are required, skipped
cases never count as passing, and runs record exact revisions and outcomes.

## How to run

```bash
cargo test --all-targets
```

The CI contract workflow (`.github/workflows/contract.yml`) runs the same
command on every push and pull request.

## Rust contract model — `tests/model.rs`

A std-only model of the CLI contract: exit codes, configuration
validation, confirmation-gated destructive operations, partial failure,
drain marking, enrollment and batch semantics. Each rule carries a
positive and a negative case:

- `exit_codes_are_distinct_and_stable` — success is 0; failure classes
  have distinct, stable codes.
- `unknown_config_keys_fail_before_any_command_runs` — config is
  validated first; a bad config never reaches a command.
- `nothing_destructive_happens_without_confirmation` — destructive
  operations require explicit confirmation.
- `partial_failure_never_reports_ok` — a partially failed batch reports
  the failure.
- `drain_marks_without_removing` — drain marks members; it does not
  remove them.
- `enrollment_rejects_duplicates` — duplicate enrollment is rejected.
- `seeded_batches_keep_the_worst_outcome` — seeded batches keep the
  worst outcome in the batch.

Seeded tests use a deterministic LCG so a failure is replayable from the
same seed.

## Atto fixture — `atto/cluster_cli.atto`

The same rules expressed in Atto. Marked NOT_EXECUTED: the Atto backend
for this repo is not yet verified, so the fixture is a written contract,
not a passing test, until a backend runs it. Outcomes will be recorded
here with the exact revision.

## Qualification areas

README.md names: exit codes, permissions, partial failure and
configuration validation. All four are covered by the cases above.
