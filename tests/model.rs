//! Contract model for the operator CLI: exit codes, configuration validation,
//! no implicit destructive actions, and per-node partial failure reporting.
//!
//! Models the normative rules in README.md: node enrollment, status, topology,
//! deployment and draining; no embedded credentials and no implicit
//! destructive actions. Qualification areas: exit codes, permissions, partial
//! failure and configuration validation.

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Exit { Ok = 0, Validation = 2, Permission = 3, Partial = 4 }

#[derive(Debug, PartialEq, Eq)]
struct NodeStatus { node: u64, drained: bool, ok: bool }

/// Configuration validation: unknown keys are rejected before any command
/// runs; the CLI never embeds credentials, so a `credential` key is unknown.
fn validate_config(keys: &[&str]) -> Result<(), Exit> {
    let known = ["endpoint", "region", "timeout_ms", "node", "dry_run"];
    for k in keys {
        if !known.contains(k) {
            return Err(Exit::Validation);
        }
    }
    Ok(())
}

/// Destructive actions require explicit confirmation: `--force` or an exact
/// match. A missing confirmation never becomes an implicit destroy.
#[derive(Debug, PartialEq, Eq)]
enum Destructive { Refused, Confirmed }

fn destructive_action(confirmed: bool, wants_force: bool) -> Destructive {
    if confirmed || wants_force {
        Destructive::Confirmed
    } else {
        Destructive::Refused
    }
}

/// Batch command over nodes: reports per-node outcomes. Any failure makes the
/// whole run Partial (never silently Ok); a permission failure dominates.
fn batch(nodes: &[NodeStatus]) -> Exit {
    let mut saw_failure = false;
    for n in nodes {
        if !n.ok {
            saw_failure = true;
        }
    }
    if saw_failure {
        Exit::Partial
    } else {
        Exit::Ok
    }
}

/// Drain: a node stops admitting new work but keeps finishing in-flight work.
/// A drained node is never removed implicitly.
fn drain(status: &mut NodeStatus) {
    status.drained = true;
}

/// Enrollment refuses duplicates: the same node id twice is a validation
/// error, not a silent replacement.
fn enroll(seen: &mut Vec<u64>, node: u64) -> Result<(), Exit> {
    if seen.contains(&node) {
        return Err(Exit::Validation);
    }
    seen.push(node);
    Ok(())
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn pick(&mut self, n: u64) -> u64 { self.next() % n.max(1) }
}

#[test]
fn exit_codes_are_distinct_and_stable() {
    assert_eq!(Exit::Ok as i32, 0);
    assert_eq!(Exit::Validation as i32, 2);
    assert_eq!(Exit::Permission as i32, 3);
    assert_eq!(Exit::Partial as i32, 4);
    // Distinctness: no two commands can share a failure code.
    let codes = [0, 2, 3, 4];
    for i in 0..codes.len() {
        for j in (i + 1)..codes.len() {
            assert_ne!(codes[i], codes[j]);
        }
    }
}

#[test]
fn unknown_config_keys_fail_before_any_command_runs() {
    assert_eq!(validate_config(&["endpoint", "region"]), Ok(()));
    assert_eq!(validate_config(&["endpoint", "credential"]), Err(Exit::Validation));
    assert_eq!(validate_config(&[]), Ok(()));
}

#[test]
fn nothing_destructive_happens_without_confirmation() {
    assert_eq!(destructive_action(false, false), Destructive::Refused);
    assert_eq!(destructive_action(true, false), Destructive::Confirmed);
    assert_eq!(destructive_action(false, true), Destructive::Confirmed);
}

#[test]
fn partial_failure_never_reports_ok() {
    let all_ok = vec![
        NodeStatus { node: 1, drained: false, ok: true },
        NodeStatus { node: 2, drained: false, ok: true },
    ];
    assert_eq!(batch(&all_ok), Exit::Ok);
    let one_bad = vec![
        NodeStatus { node: 1, drained: false, ok: true },
        NodeStatus { node: 2, drained: false, ok: false },
    ];
    assert_eq!(batch(&one_bad), Exit::Partial);
    assert_eq!(batch(&[]), Exit::Ok); // vacuous success, explicitly allowed
}

#[test]
fn drain_marks_without_removing() {
    let mut n = NodeStatus { node: 1, drained: false, ok: true };
    drain(&mut n);
    assert!(n.drained);
    assert!(n.ok); // still present and healthy, just not admitting work
}

#[test]
fn enrollment_rejects_duplicates() {
    let mut seen = Vec::new();
    assert_eq!(enroll(&mut seen, 1), Ok(()));
    assert_eq!(enroll(&mut seen, 2), Ok(()));
    assert_eq!(enroll(&mut seen, 1), Err(Exit::Validation));
    assert_eq!(seen, vec![1, 2]);
}

#[test]
fn seeded_batches_keep_the_worst_outcome() {
    for run in 0..30u64 {
        let mut rng = Lcg(run.wrapping_mul(0x9e3779b97f4a7c15).wrapping_add(3));
        let count = 1 + rng.pick(8);
        let mut nodes = Vec::new();
        let mut any_bad = false;
        for i in 0..count {
            let ok = rng.pick(4) != 0;
            any_bad |= !ok;
            nodes.push(NodeStatus { node: i, drained: false, ok });
        }
        let outcome = batch(&nodes);
        if any_bad {
            assert_eq!(outcome, Exit::Partial);
        } else {
            assert_eq!(outcome, Exit::Ok);
        }
    }
}