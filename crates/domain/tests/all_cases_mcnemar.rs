//! @verify=S18COV.1 — the all-cases pairing counts a withheld case as unresolved, excludes a
//! grader infra fault, and leaves the graded vectors unchanged.

use std::collections::BTreeMap;

use conveyor_domain::benchmark::arm::Arm;
use conveyor_domain::benchmark::mcnemar::compare_all_cases;

fn arm() -> Arm {
    Arm::derive("conveyor-oracle-files")
}

#[test]
fn a_withheld_case_counts_and_an_infra_case_is_excluded() {
    let mut a = BTreeMap::new();
    let mut b = BTreeMap::new();
    for i in 0..31 {
        a.insert(format!("both-{i}"), Some(true));
        b.insert(format!("both-{i}"), Some(true));
    }
    // `a` withheld 19 cases the baseline resolved: unresolved in all-cases, never a graded pair.
    for i in 0..19 {
        a.insert(format!("withheld-{i}"), Some(false));
        b.insert(format!("withheld-{i}"), Some(true));
    }
    let m = compare_all_cases(arm(), arm(), &a, &b).expect("comparable");
    assert_eq!(m.counts.both, 31);
    assert_eq!(m.counts.a_only, 0);
    assert_eq!(m.counts.b_only, 19);
    assert_eq!(m.counts.paired, 50);
    assert_eq!(m.counts.excluded, 0);
    assert!(
        (m.p_value - 2.0 / 2f64.powi(19)).abs() < 1e-12,
        "p = {}",
        m.p_value
    );

    // A grader infra fault on one side removes the pair rather than scoring it.
    b.insert("both-0".to_owned(), None);
    let m = compare_all_cases(arm(), arm(), &a, &b).expect("comparable");
    assert_eq!(m.counts.excluded, 1);
    assert_eq!(m.counts.paired, 49);
}
