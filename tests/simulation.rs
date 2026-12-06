use synccrash::{Mode, Scenario, simulate, simulate_with_mode};

#[test]
fn baseline_reproduces_lost_ack_double_count() {
    let report = simulate_with_mode(42, Scenario::LostAck, Mode::Buggy, true);
    assert_eq!(report.effects, [2, 1]);
    assert_eq!(report.acknowledged, [true, true]);
    assert!(!report.passed());
    assert!(
        report
            .trace
            .iter()
            .any(|line| line.contains("loses scanner 1"))
    );
}

#[test]
fn baseline_clean_case_passes() {
    assert!(simulate(42, Scenario::Clean, false).passed());
}

#[test]
fn virtual_trace_is_repeatable_and_capture_does_not_change_outcome() {
    let traced = simulate(123, Scenario::Mixed, true);
    assert_eq!(traced, simulate(123, Scenario::Mixed, true));
    let quiet = simulate(123, Scenario::Mixed, false);
    assert!(quiet.trace.is_empty());
    assert_eq!(quiet.effects, traced.effects);
    assert_eq!(quiet.acknowledged, traced.acknowledged);
}

#[test]
fn late_first_request_can_arrive_after_its_retry() {
    let report = simulate_with_mode(42, Scenario::Delay, Mode::Buggy, true);
    let messages = report.trace.join("\n");
    let retry = messages.find("applies scanner 1 attempt 2").unwrap();
    let late_first = messages.find("applies scanner 1 attempt 1").unwrap();
    assert!(retry < late_first);
}

#[test]
fn same_seed_passes_with_idempotency() {
    let report = simulate(42, Scenario::LostAck, true);
    assert_eq!(report.effects, [1, 1]);
    assert!(report.passed());
    assert!(
        report
            .trace
            .iter()
            .any(|line| line.contains("deduplicates scanner 1"))
    );
}

#[test]
fn restart_rebuilds_deduplication_index_from_journal() {
    let report = simulate(42, Scenario::Restart, true);
    let trace = report.trace.join("\n");
    let crash = trace.find("crashes after commit").unwrap();
    let reboot = trace.find("restarts with journal intact").unwrap();
    let dedup = trace.find("deduplicates scanner 1").unwrap();
    assert!(crash < reboot && reboot < dedup);
    assert!(report.passed());
}

#[test]
fn fixed_mode_preserves_each_scan_across_all_scenarios() {
    for scenario in Scenario::ALL {
        for seed in 0..2_048 {
            let report = simulate(seed, scenario, false);
            assert!(
                report.passed(),
                "scenario {scenario:?}, seed {seed}: {report:?}"
            );
        }
    }
}
