# Contract — atto-cluster-cli

The operator CLI contract. Normative rules live in README.md; qualification
areas are exit codes, permissions, partial failure and configuration
validation. `src/lib.rs` promotes the contract model in `tests/model.rs`
into a public API with byte-identical logic; `tests/impl.rs` adds
complementary coverage; both are std-only.

## Public API (`src/lib.rs`)

| Item | Contract |
| --- | --- |
| `Exit` | Process exit codes: `Ok = 0`, `Validation = 2`, `Permission = 3`, `Partial = 4`. Distinct and stable; no two commands share a failure code. |
| `NodeStatus` | Per-node status: `node` id, `drained`, `ok`. |
| `validate_config(&[&str]) -> Result<(), Exit>` | Unknown keys are rejected before any command runs. Known keys: `endpoint`, `region`, `timeout_ms`, `node`, `dry_run`. The CLI never embeds credentials, so `credential` is unknown. |
| `Destructive` / `destructive_action(confirmed, wants_force)` | Destructive actions require explicit confirmation (`--force` or an exact match); a missing confirmation is never an implicit destroy. |
| `batch(&[NodeStatus]) -> Exit` | Any per-node failure makes the whole run `Partial`, never silently `Ok`; an empty batch is vacuously `Ok`. |
| `drain(&mut NodeStatus)` | A node stops admitting new work but keeps finishing in-flight work; a drained node is never removed implicitly. |
| `enroll(&mut Vec<u64>, u64)` | Enrollment refuses duplicates: the same node id twice is `Validation`, not a silent replacement. |
| `Lcg` | Deterministic LCG (`new`/`next`/`pick`) so seeded sessions replay exactly. |

## Test split

- `tests/model.rs` — the original contract model: exit-code stability,
  validation, confirmation, partial failure, drain semantics, enrollment
  duplicates, and a seeded batch trace.
- `tests/impl.rs` — complementary: key-position validation, confirmation
  disjunction, drained nodes still counting as present and healthy, and a
  seeded session trace asserting exit-code and enrollment invariants.

Verified with `cargo test --all-targets`: green, zero warnings.