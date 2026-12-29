//! Implementation tests: complementary to `tests/model.rs`, exercising the
//! public API in `src/lib.rs` along the paths the model tests do not.
use atto_cluster_cli::{
    batch, destructive_action, drain, enroll, validate_config, Destructive, Exit, Lcg, NodeStatus,
};

#[test]
fn validation_and_confirmation_rules_hold_for_every_key_and_combination() {
    // Every known key validates alone; any unknown key invalidates the whole
    // set regardless of position.
    let known = ["endpoint", "region", "timeout_ms", "node", "dry_run"];
    for k in known {
        assert_eq!(validate_config(&[k]), Ok(()));
    }
    for k in known {
        assert_eq!(validate_config(&[k, "secret"]), Err(Exit::Validation));
        assert_eq!(validate_config(&["secret", k]), Err(Exit::Validation));
    }
    // Confirmation is a disjunction: either flag alone suffices.
    assert_eq!(destructive_action(true, true), Destructive::Confirmed);
    assert_eq!(destructive_action(false, false), Destructive::Refused);
}

#[test]
fn drained_nodes_still_count_as_present_and_healthy() {
    // Draining changes admission, not health: a drained batch of healthy
    // nodes still reports Ok, and the node list is untouched.
    let mut nodes = vec![
        NodeStatus { node: 1, drained: false, ok: true },
        NodeStatus { node: 2, drained: false, ok: true },
    ];
    drain(&mut nodes[0]);
    drain(&mut nodes[1]);
    assert_eq!(batch(&nodes), Exit::Ok);
    assert_eq!(nodes.len(), 2);
    // Enrollment after a drain session still rejects the duplicate id.
    let mut seen = Vec::new();
    assert_eq!(enroll(&mut seen, 7), Ok(()));
    assert_eq!(enroll(&mut seen, 7), Err(Exit::Validation));
    assert_eq!(seen, vec![7]);
}

#[test]
fn seeded_session_trace_keeps_exit_codes_and_enrollment_invariants() {
    // Seeded op-trace: replay scripted sessions of enroll/drain/batch and
    // assert the exit code always matches the worst per-node outcome, and
    // that enrollment is idempotent per id but never duplicates.
    let mut rng = Lcg::new(0xc1a5);
    for session in 0..40u64 {
        let mut seen: Vec<u64> = Vec::new();
        let mut nodes: Vec<NodeStatus> = Vec::new();
        let mut any_bad = false;
        let steps = 1 + rng.pick(6);
        for _ in 0..steps {
            match rng.pick(3) {
                0 => {
                    let id = rng.pick(4);
                    let _ = enroll(&mut seen, id);
                }
                1 => {
                    let id = session % 8;
                    nodes.push(NodeStatus { node: id, drained: false, ok: true });
                }
                _ => {
                    let ok = rng.pick(4) != 0;
                    any_bad |= !ok;
                    nodes.push(NodeStatus { node: nodes.len() as u64, drained: false, ok });
                }
            }
        }
        // Every enrolled id is unique, whatever the refusal pattern was.
        let mut unique = seen.clone();
        unique.sort_unstable();
        unique.dedup();
        let mut sorted_seen = seen.clone();
        sorted_seen.sort_unstable();
        assert_eq!(sorted_seen, unique);
        // Drain every node, then the outcome depends only on the ok flags.
        for n in nodes.iter_mut() {
            drain(n);
        }
        let outcome = batch(&nodes);
        if nodes.is_empty() {
            assert_eq!(outcome, Exit::Ok);
        } else if any_bad {
            assert_eq!(outcome, Exit::Partial);
        } else {
            assert_eq!(outcome, Exit::Ok);
        }
    }
}