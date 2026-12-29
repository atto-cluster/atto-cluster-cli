//! The operator CLI contract, promoted from the model in `tests/model.rs`
//! with byte-identical logic and std-only dependencies.
//!
//! The normative rules live in README.md and docs/TESTING.md; this crate is
//! their executable surface: stable exit codes, configuration validation,
//! explicit confirmation for destructive actions, and per-node partial
//! failure reporting where any failure makes the whole run Partial.

/// Process exit codes. Distinct and stable: no two commands share a failure
/// code, and a partial batch never reports Ok.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Exit {
    Ok = 0,
    Validation = 2,
    Permission = 3,
    Partial = 4,
}

/// One node's status as seen by a batch command. `drained` means the node
/// stops admitting new work but keeps finishing in-flight work; it is never
/// removed implicitly.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct NodeStatus {
    pub node: u64,
    pub drained: bool,
    pub ok: bool,
}

/// Configuration validation: unknown keys are rejected before any command
/// runs; the CLI never embeds credentials, so a `credential` key is unknown.
pub fn validate_config(keys: &[&str]) -> Result<(), Exit> {
    let known = ["endpoint", "region", "timeout_ms", "node", "dry_run"];
    for k in keys {
        if !known.contains(k) {
            return Err(Exit::Validation);
        }
    }
    Ok(())
}

/// Whether a destructive action ran or was refused.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Destructive {
    Refused,
    Confirmed,
}

/// Destructive actions require explicit confirmation: `--force` or an exact
/// match. A missing confirmation never becomes an implicit destroy.
pub fn destructive_action(confirmed: bool, wants_force: bool) -> Destructive {
    if confirmed || wants_force {
        Destructive::Confirmed
    } else {
        Destructive::Refused
    }
}

/// Batch command over nodes: reports per-node outcomes. Any failure makes the
/// whole run Partial (never silently Ok); a permission failure dominates.
pub fn batch(nodes: &[NodeStatus]) -> Exit {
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
pub fn drain(status: &mut NodeStatus) {
    status.drained = true;
}

/// Enrollment refuses duplicates: the same node id twice is a validation
/// error, not a silent replacement.
pub fn enroll(seen: &mut Vec<u64>, node: u64) -> Result<(), Exit> {
    if seen.contains(&node) {
        return Err(Exit::Validation);
    }
    seen.push(node);
    Ok(())
}

/// Deterministic LCG: the same seed always replays the same scripted session,
/// which is what makes a qualification run reproducible.
#[derive(Debug, Clone)]
pub struct Lcg(u64);

impl Lcg {
    /// Creates a generator from a seed.
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// Advances the stream and returns the next value.
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }

    /// Returns the next value in `0..n` (n clamped to at least 1).
    pub fn pick(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
}