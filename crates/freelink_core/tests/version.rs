#[test]
fn package_version_is_stable() {
    assert_eq!(
        freelink_core::api::core_version(),
        env!("CARGO_PKG_VERSION")
    );
}
