use typed_memory::memory::MEMORY;
use typed_memory::*;

#[test]
fn stored_memory_is_well_formed() {
    assert_eq!(MEMORY.len(), 4);
    for entry in MEMORY {
        assert!(!entry.claim().is_empty());
    }
}

#[test]
fn supersession_moves_ownership() {
    let old = Active::new(Preference::private(
        "long answers",
        Evidence::UserStatement,
        "chat",
    ));
    let (superseded, new) = supersede(
        old,
        Preference::private("concise answers", Evidence::UserStatement, "chat"),
    );
    assert_eq!(superseded.entry().entry().claim(), "long answers");
    assert_eq!(new.entry().entry().claim(), "concise answers");
}

#[test]
fn temporary_memory_expires() {
    let entry = Temporary::new(
        Inference::private("evaluating vendors", Confidence::new(0.6), "sales"),
        Date::new(2026, 12, 31),
    );
    assert!(!entry.is_expired(Date::new(2026, 12, 24)));
    assert!(entry.is_expired(Date::new(2027, 1, 1)));
}

#[test]
fn conflicting_active_claims_are_rejected() {
    let records = [
        ClaimRecord { key: "answer_style", claim: "concise", active: true },
        ClaimRecord { key: "answer_style", claim: "detailed", active: true },
    ];
    assert_eq!(check_conflicts(&records).len(), 1);
}

#[test]
fn group_memory_can_be_shared() {
    let procedure = Procedure::group(
        "Run the test suite before merging",
        "a pull request is ready to merge",
        "CI status check `tests` is green",
        "repo/ci",
    );
    share_to_group(&procedure);
}
