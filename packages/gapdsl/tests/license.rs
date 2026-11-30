// crate: gapdsl license tests
// Public GAP package license files must be Apache-2.0.

#[test]
fn this_package_license_is_apache_2_0() {
    let toml = include_str!("../Cargo.toml");
    assert!(toml.contains("license = \"Apache-2.0\""));
    assert!(!toml.contains("UNLICENSED"));
    let license = include_str!("../../../LICENSE");
    assert!(license.contains("Apache License"));
    assert!(license.contains("Version 2.0"));
    assert!(!license.contains("UNLICENSED"));
}
