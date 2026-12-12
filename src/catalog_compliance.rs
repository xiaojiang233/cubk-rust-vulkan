use super::*;

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_ferris() {
    let snapshot = CRABS[0];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("ferris", 2, 0, 8.0, 102.0, 139.0)
    );
}
