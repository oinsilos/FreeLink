#[test]
fn core_version_matches_package_version() {
    assert_eq!(freelink_core::version(), env!("CARGO_PKG_VERSION"));
}
